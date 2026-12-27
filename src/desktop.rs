//! Masaüstü simgelerinin yeri ve açık klasör pencereleri (Windows'un kendi kabuk arayüzü).
//! Yalnız simgenin ekrandaki yeri değişir; hiçbir dosya taşınmaz, açılmaz veya silinmez.
//! Gezgin takılırsa karakter donmasın diye ayrı iş parçacığında çalışır.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, ClientToScreen, CreateCompatibleDC,
    CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GdiFlush, GetDIBits, GetObjectW, SelectObject,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    IServiceProvider,
};
use windows::Win32::System::SystemServices::{SFGAO_FILESYSTEM, SFGAO_FOLDER, SFGAO_STREAM};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{
    IFolderView, ILGetSize, IPersistFolder2, IShellBrowser, IShellItem, IShellItemImageFactory, IShellView, IShellWindows,
    SHCreateItemFromIDList, SIIGBF_RESIZETOFIT, SID_STopLevelBrowser, SIGDN, SIGDN_DESKTOPABSOLUTEPARSING,
    SIGDN_FILESYSPATH, SIGDN_NORMALDISPLAY, SVGIO_ALLVIEW, SVSI_POSITIONITEM, SWC_DESKTOP,
    SWFO_NEEDDISPATCH, ShellWindows,
};
use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, FindWindowW, GetWindowRect, IsWindowVisible};
use windows::core::{Interface, Result, w};

use crate::types::Rect;

const SAVED: &str = "simge-yerleri.json";
const REFRESH: Duration = Duration::from_millis(1000);
/// Her turda yeri sorulan simge sayısı. Her soru Gezgin'i de meşgul ettiği için hepsi birden sorulmaz.
const PEEK: usize = 8;
/// Hepsinin baştan okunma aralığı; okuma uzun sürüyorsa seyrekleşir (yükü yüzde birde tutar).
const FULL_MIN: Duration = Duration::from_secs(5);
const FULL_MAX: Duration = Duration::from_secs(30);
/// Bellekte tutulan en çok simge resmi; ötesinin yalnız durulacak yüksekliği bilinir.
const MAX_IMAGES: usize = 32;
/// Resim yüklenmeden önce varsayılan üst saydam pay oranı.
const DEFAULT_TOP: f32 = 0.08;

/// Simge resminin istenen kenarı; büyütülünce bulanıklaşmasın diye ekrandakinden iri.
const IMAGE: i32 = 192;

/// Simgenin resmi: önceden çarpılmış BGRA.
#[derive(Debug, PartialEq)]
pub struct Image {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u8>,
    /// Üstteki saydam payın boya oranı.
    pub top: f32,
}

/// Bir hücrenin duvar kâğıdı; altına konan simgeyi karakter bırakana kadar gizler.
pub struct Cover {
    pub id: String,
    pub left: i32,
    pub top: i32,
    pub image: Image,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Icon {
    /// Kabuktaki tam adı; yalnız simgeyi yeniden bulmak için.
    pub id: String,
    /// `icon_id(&id)`; her aramada yeniden hesaplanmasın.
    pub key: isize,
    pub name: String,
    /// Gerçek bir klasörse yolu.
    pub folder: Option<String>,
    /// Hücrenin ekrandaki sol üst köşesi.
    pub x: f32,
    pub y: f32,
    /// Resmin üstündeki saydam payın boya oranı.
    pub top: f32,
    pub image: Option<Arc<Image>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OpenFolder {
    pub path: String,
    /// Dosya listesinin penceresi ve ekrandaki yeri.
    pub view: isize,
    pub rect: Rect,
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub icons: Vec<Icon>,
    /// Izgara aralığı.
    pub cell: (f32, f32),
    /// Windows simgeleri kendisi diziyorsa taşınan simge yerinde kalmaz.
    pub auto_arrange: bool,
    pub open: Vec<OpenFolder>,
    /// Simge resminin ekrandaki kenarı.
    pub side: f32,
}

impl Snapshot {
    pub fn find(&self, id: isize) -> Option<&Icon> {
        self.icons.iter().find(|i| i.key == id)
    }

    /// Simge resminin ekrandaki ortası; `x`, `y` hücre konumudur.
    pub fn center(&self, x: f32, y: f32) -> (f32, f32) {
        (x + self.side * 0.5, y + self.inset() + self.side * 0.5)
    }

    fn inset(&self) -> f32 {
        (self.side * 0.09).round()
    }

    /// Resmin görünen üst kenarı; karakter burada durur.
    pub fn rim(&self, i: &Icon) -> f32 {
        i.y + self.inset() + self.side * i.top
    }
}

enum Cmd {
    Move { id: String, x: f32, y: f32 },
    Restore,
    /// Tek bir simgenin resmini kabuktan yükle.
    FetchImage(isize),
    /// Hücrenin duvar kâğıdını hazırla.
    Cover { id: String, area: Rect },
    Stop(Sender<()>),
}

/// İki iş parçacığının ortak bilgisi.
#[derive(Default)]
struct Shared {
    snap: Mutex<Arc<Snapshot>>,
    /// Üstünde durulan simge; yeri her turda sorulur.
    watch: AtomicIsize,
    /// Açık klasör pencereleri de okunsun.
    folders: AtomicBool,
    /// Karakter ekranda yok: masaüstü okunmaz.
    rest: AtomicBool,
}

pub struct Desktop {
    tx: Sender<Cmd>,
    shared: Arc<Shared>,
    covers: Receiver<Cover>,
}

impl Desktop {
    pub fn start(dir: &Path) -> Self {
        let (tx, rx) = channel();
        let shared = Arc::new(Shared::default());
        let out = shared.clone();
        let file = dir.join(SAVED);
        let (made, covers) = channel();
        std::thread::spawn(move || worker(&rx, &out, &made, &file));
        Desktop { tx, shared, covers }
    }

    /// Son görüntü. Kopyalanmaz, paylaşılır; değişmediyse aynı `Arc` döner.
    pub fn snapshot(&self) -> Arc<Snapshot> {
        self.shared.snap.lock().map(|s| s.clone()).unwrap_or_default()
    }

    /// Okumanın neye dikkat edeceği: üstünde durulan simge, açık klasörler, dinlenme.
    pub fn attend(&self, watch: isize, folders: bool, rest: bool) {
        self.shared.watch.store(watch, Relaxed);
        self.shared.folders.store(folders, Relaxed);
        self.shared.rest.store(rest, Relaxed);
    }

    /// Simgeyi ekran konumuna koyar; ilk yeri dosyaya yazılmadan hiçbir simge oynatılmaz.
    pub fn move_icon(&self, id: &str, x: f32, y: f32) {
        let _ = self.tx.send(Cmd::Move { id: id.into(), x, y });
    }

    /// `area` parçasının duvar kâğıdını ister; hazır olunca `take_cover` verir.
    pub fn ask_cover(&self, id: &str, area: Rect) {
        let _ = self.tx.send(Cmd::Cover { id: id.into(), area });
    }

    pub fn take_cover(&self) -> Option<Cover> {
        self.covers.try_recv().ok()
    }

    /// Bekleyen taşımalar bitene kadar kısa süre bekler; çıkışta çağrılır.
    pub fn finish(&self) {
        let (tx, rx) = channel();
        if self.tx.send(Cmd::Stop(tx)).is_ok() {
            let _ = rx.recv_timeout(Duration::from_secs(2));
        }
    }

    /// Verilen simgenin resmini isteğe bağlı yükletir.
    pub fn request_image(&self, key: isize) {
        let _ = self.tx.send(Cmd::FetchImage(key));
    }

    /// Oynatılan bütün simgeleri ilk yerlerine koyar.
    pub fn restore(&self) {
        let _ = self.tx.send(Cmd::Restore);
    }
}

fn worker(rx: &Receiver<Cmd>, out: &Shared, made: &Sender<Cover>, file: &Path) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let mut last: Option<Instant> = None;
    let mut memory = Memory::default();
    let mut view: Option<View> = None;
    loop {
        let wait = last.map_or(Duration::ZERO, |t| REFRESH.saturating_sub(t.elapsed()));
        let mut moves: BTreeMap<String, (f32, f32)> = BTreeMap::new();
        let mut fetches: Vec<isize> = Vec::new();
        let mut restore = false;
        let mut stop = None;
        let mut next = match rx.recv_timeout(wait) {
            Ok(c) => Some(c),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        // Yürürken biriken konumların yalnız sonuncusu uygulanır.
        while let Some(cmd) = next {
            match cmd {
                Cmd::Move { id, x, y } => {
                    moves.insert(id, (x, y));
                }
                Cmd::Restore => {
                    moves.clear();
                    restore = true;
                }
                Cmd::FetchImage(key) => {
                    if !fetches.contains(&key) {
                        fetches.push(key);
                    }
                }
                Cmd::Cover { id, area } => {
                    // Resim alınamazsa boş gelir; simge örtüsüz taşınır.
                    let (left, top) = (area.left as i32, area.top as i32);
                    let image = wallpaper(area).unwrap_or(Image { w: 0, h: 0, px: Vec::new(), top: 0.0 });
                    let _ = made.send(Cover { id, left, top, image });
                }
                Cmd::Stop(tx) => stop = Some(tx),
            }
            next = rx.try_recv().ok();
        }
        let busy = restore || !moves.is_empty();
        if !busy && !fetches.is_empty() && !memory.last.icons.is_empty() && !memory.due() {
            let mut fetched = false;
            for key in fetches.drain(..) {
                fetched |= memory.load_image(key);
            }
            if fetched {
                let mut s = (*memory.last).clone();
                memory.dress(&mut s.icons);
                let arc = Arc::new(s);
                memory.last = arc.clone();
                if let Ok(mut out_s) = out.snap.lock() {
                    *out_s = arc;
                }
            }
            if let Some(tx) = stop {
                let _ = tx.send(());
                return;
            }
            continue;
        }
        if busy || out.rest.load(Relaxed) {
            memory.next = None;
        }
        if busy || !fetches.is_empty() || !out.rest.load(Relaxed) {
            // Gezgin yeniden başlamış olabilir; bağlantı her tam okumada tazelenir.
            let ready = match view.take() {
                Some(v) if !memory.due() => Ok(v),
                _ => View::desktop(),
            };
            view = ready
                .and_then(|v| {
                    if restore {
                        v.restore(file);
                    }
                    if !moves.is_empty() {
                        v.apply(&moves, file);
                    }
                    let mut snap = v.refresh(&mut memory, out.watch.load(Relaxed), out.folders.load(Relaxed))?;
                    let mut fetched = false;
                    for key in fetches {
                        fetched |= memory.load_image(key);
                    }
                    if fetched {
                        let mut s = snap.map_or_else(|| (*memory.last).clone(), |a| (*a).clone());
                        memory.dress(&mut s.icons);
                        let arc = Arc::new(s);
                        memory.last = arc.clone();
                        snap = Some(arc);
                    }
                    if let (Some(snap), Ok(mut s)) = (snap, out.snap.lock()) {
                        *s = snap;
                    }
                    Ok(v)
                })
                .ok();
            if view.is_none() {
                memory.next = None;
            }
        }
        last = Some(Instant::now());
        if let Some(tx) = stop {
            let _ = tx.send(());
            return;
        }
    }
}

/// Bir simgenin kabuktan sorulan, yeri değişince değişmeyen bilgileri.
struct Facts {
    id: String,
    name: String,
    folder: Option<String>,
}

/// Turlar arasında hatırlananlar.
#[derive(Default)]
struct Memory {
    /// Kabuk kimliğine göre; dosya yeniden adlandırılınca kimliği de değişir.
    facts: HashMap<Vec<u8>, Facts>,
    /// Tam ada göre resmin üst payı ve kendisi.
    looks: HashMap<String, (f32, Option<Arc<Image>>)>,
    /// Önbelleğe alınan resimlerin eklenme sırası (en eski başta).
    look_order: VecDeque<String>,
    /// `last.icons` ile aynı sırada kabuk kimliği ve ham yer.
    order: Vec<(Vec<u8>, POINT)>,
    count: i32,
    last: Arc<Snapshot>,
    turn: usize,
    /// Sıradaki tam okuma; yoksa hemen.
    next: Option<Instant>,
}

impl Memory {
    fn due(&self) -> bool {
        self.next.is_none_or(|t| Instant::now() >= t)
    }

    fn insert_look(&mut self, id: String, top: f32, img: Option<Arc<Image>>) {
        if self.looks.contains_key(&id) {
            self.look_order.retain(|k| k != &id);
        }
        if img.is_some() {
            while self.looks.values().filter(|l| l.1.is_some()).count() >= MAX_IMAGES {
                let Some(oldest) = self.look_order.pop_front() else { break };
                if let Some(entry) = self.looks.get_mut(&oldest) {
                    entry.1 = None;
                }
            }
            self.look_order.push_back(id.clone());
        }
        self.looks.insert(id, (top, img));
    }

    /// Yalnız istenen simgenin resmini yükler; yeni yüklendiyse `true`.
    fn load_image(&mut self, key: isize) -> bool {
        let Some(pos) = self.last.icons.iter().position(|i| i.key == key) else {
            return false;
        };
        let id = self.last.icons[pos].id.clone();
        if self.looks.get(&id).is_some_and(|l| l.1.is_some()) {
            return false;
        }
        let Some((raw, _)) = self.order.get(pos) else {
            return false;
        };
        let picture = shell_item(raw).as_ref().and_then(image);
        let top = picture.as_ref().map_or(DEFAULT_TOP, |p| p.top);
        self.insert_look(id, top, picture.map(Arc::new));
        true
    }

    /// Eksik resimlerden birkaçını yükler (yalnız testlerde); yüklediyse `true`.
    #[cfg(test)]
    fn load_images(&mut self) -> bool {
        if self.looks.len() >= self.last.icons.len() {
            return false;
        }
        let start = Instant::now();
        let mut loaded = 0;
        let todo: Vec<(String, Vec<u8>)> = self
            .last
            .icons
            .iter()
            .zip(&self.order)
            .filter(|(i, _)| !self.looks.contains_key(&i.id))
            .map(|(i, (raw, _))| (i.id.clone(), raw.clone()))
            .collect();
        for (id, raw) in todo {
            let picture = shell_item(&raw).as_ref().and_then(image);
            let top = picture.as_ref().map_or(DEFAULT_TOP, |p| p.top);
            self.insert_look(id, top, picture.map(Arc::new));
            loaded += 1;
            if loaded >= 4 || start.elapsed() > Duration::from_millis(40) {
                break;
            }
        }
        loaded > 0
    }

    fn dress(&self, icons: &mut [Icon]) {
        for i in icons {
            if let Some((top, image)) = self.looks.get(&i.id) {
                (i.top, i.image) = (*top, image.clone());
            } else {
                (i.top, i.image) = (DEFAULT_TOP, None);
            }
        }
    }
}

/// Bir Gezgin görünümü ve içindeki koordinatların ekrandaki başlangıcı.
struct View {
    shell: IShellWindows,
    view: IFolderView,
    list: HWND,
    origin: POINT,
}

impl View {
    fn desktop() -> Result<View> {
        unsafe {
            let shell: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)?;
            let mut hwnd = 0;
            let found = shell.FindWindowSW(
                &VARIANT::from(0i32),
                &VARIANT::default(),
                SWC_DESKTOP,
                &mut hwnd,
                SWFO_NEEDDISPATCH,
            )?;
            let active = active_view(&found.cast()?)?;
            let host = active.GetWindow()?;
            let list = FindWindowExW(Some(host), None, w!("SysListView32"), None).unwrap_or(host);
            Ok(View { shell, view: active.cast()?, list, origin: origin_of(list) })
        }
    }

    /// Değişen bir şey varsa yeni görüntüyü verir. Çoğu turda yalnız birkaç simgeye bakılır.
    fn refresh(&self, m: &mut Memory, watch: isize, folders: bool) -> Result<Option<Arc<Snapshot>>> {
        let open = if folders { self.open_folders() } else { Vec::new() };
        let mut snap = if m.due() || !self.unchanged(m, watch)? {
            self.read(m)?
        } else {
            None
        };
        if snap.is_none() && open != m.last.open {
            snap = Some((*m.last).clone());
        }
        Ok(snap.map(|mut s| {
            s.open = open;
            m.last = Arc::new(s);
            m.last.clone()
        }))
    }

    /// Sayı, ızgara ayarı ve sıradaki birkaç simgenin yeri son okumadaki gibi mi.
    fn unchanged(&self, m: &mut Memory, watch: isize) -> Result<bool> {
        let n = m.order.len();
        if unsafe { self.view.ItemCount(SVGIO_ALLVIEW)? } != m.count
            || origin_of(self.list) != self.origin
            || self.auto_arrange() != m.last.auto_arrange
        {
            return Ok(false);
        }
        let watched = m.last.icons.iter().position(|i| i.key == watch);
        let turn = m.turn;
        m.turn = (turn + PEEK) % n.max(1);
        let same = |i: usize| {
            let (raw, at) = &m.order[i];
            unsafe { self.view.GetItemPosition(raw.as_ptr().cast()) }.is_ok_and(|p| p == *at)
        };
        Ok(watched.into_iter().chain((0..PEEK.min(n)).map(|k| (turn + k) % n)).all(same))
    }

    fn auto_arrange(&self) -> bool {
        // S_OK: açık, S_FALSE: kapalı; sarmalayıcı ikisini ayırmıyor.
        unsafe { (self.view.vtable().GetAutoArrange)(self.view.as_raw()) }.0 == 0
    }

    /// (kabuk adı, öğe kimliği) ile her simgeyi dolaşır.
    fn each(&self, mut f: impl FnMut(&IShellItem, POINT, *const windows::Win32::UI::Shell::Common::ITEMIDLIST)) -> Result<()> {
        unsafe {
            for i in 0..self.view.ItemCount(SVGIO_ALLVIEW)? {
                let Ok(pidl) = self.view.Item(i) else { continue };
                if let (Ok(at), Ok(item)) = (self.view.GetItemPosition(pidl), SHCreateItemFromIDList::<IShellItem>(pidl)) {
                    f(&item, at, pidl);
                }
                CoTaskMemFree(Some(pidl as _));
            }
        }
        Ok(())
    }

    /// Bütün simgeleri okur. Bir simge o an okunamadıysa eski görüntü kalır (`None`), birazdan yine denenir.
    fn read(&self, m: &mut Memory) -> Result<Option<Snapshot>> {
        let start = Instant::now();
        let count = unsafe { self.view.ItemCount(SVGIO_ALLVIEW)? };
        let (mut icons, mut order, mut facts) = (Vec::new(), Vec::new(), HashMap::new());
        for i in 0..count {
            let (raw, at) = unsafe {
                let Ok(pidl) = self.view.Item(i) else { continue };
                let at = self.view.GetItemPosition(pidl);
                let raw = std::slice::from_raw_parts(pidl.cast::<u8>(), ILGetSize(Some(pidl)) as usize).to_vec();
                CoTaskMemFree(Some(pidl as _));
                let Ok(at) = at else { continue };
                (raw, at)
            };
            let Some(f) = m.facts.remove(&raw).or_else(|| facts_of(&raw)) else { continue };
            icons.push(Icon {
                key: icon_id(&f.id),
                id: f.id.clone(),
                name: f.name.clone(),
                folder: f.folder.clone(),
                x: (at.x + self.origin.x) as f32,
                y: (at.y + self.origin.y) as f32,
                top: DEFAULT_TOP,
                image: None,
            });
            order.push((raw.clone(), at));
            facts.insert(raw, f);
        }
        let partial = (icons.len() as i32) < count;
        if partial && m.last.icons.len() as i32 == count {
            // Alınan bilgiler boşa gitmesin.
            m.facts.extend(facts);
            m.next = None;
            return Ok(None);
        }
        let mut cell = POINT::default();
        unsafe { self.view.GetSpacing(&mut cell) }?;
        // Simgeler hücrede ortalıdır: kenar payı geçerli boşlukların ortancasından bulunur.
        let cw = cell.x.max(16) as f32;
        let side = calc_side(icons.iter().map(|i| i.x), self.origin.x as f32, cw);
        (m.facts, m.order, m.count) = (facts, order, count);
        m.looks.retain(|id, _| icons.iter().any(|i| i.id == *id));
        m.look_order.retain(|id| m.looks.contains_key(id));
        m.dress(&mut icons);
        m.next = Some(Instant::now() + (start.elapsed() * 100).clamp(FULL_MIN, FULL_MAX));
        let cell = (cell.x.max(16) as f32, cell.y.max(16) as f32);
        let snap = Snapshot { icons, cell, auto_arrange: self.auto_arrange(), open: Vec::new(), side };
        // Resim yüklemesi ve sonraki karşılaştırma bu listeyle yapılır.
        m.last = Arc::new(snap.clone());
        Ok(Some(snap))
    }

    fn open_folders(&self) -> Vec<OpenFolder> {
        let count = unsafe { self.shell.Count() }.unwrap_or(0);
        (0..count.min(64))
            .filter_map(|i| unsafe {
                let item = self.shell.Item(&VARIANT::from(i)).ok()?;
                let active = active_view(&item.cast().ok()?).ok()?;
                let view = active.GetWindow().ok()?;
                // Arka plandaki sekmelerin görünümü gizlidir.
                if !IsWindowVisible(view).as_bool() {
                    return None;
                }
                let folder: IPersistFolder2 = active.cast::<IFolderView>().ok()?.GetFolder().ok()?;
                let pidl = folder.GetCurFolder().ok()?;
                let item: Result<IShellItem> = SHCreateItemFromIDList(pidl);
                CoTaskMemFree(Some(pidl as _));
                let path = text(&item.ok()?, SIGDN_FILESYSPATH)?;
                let mut r = RECT::default();
                GetWindowRect(view, &mut r).ok()?;
                Some(OpenFolder {
                    path,
                    view: view.0 as isize,
                    rect: Rect {
                        left: r.left as f32,
                        top: r.top as f32,
                        right: r.right as f32,
                        bottom: r.bottom as f32,
                    },
                })
            })
            .collect()
    }

    fn apply(&self, moves: &BTreeMap<String, (f32, f32)>, file: &Path) {
        let mut saved = load(file);
        let mut fresh = false;
        let mut todo = Vec::new();
        let _ = self.each(|item, at, pidl| {
            let Some(id) = text(item, SIGDN_DESKTOPABSOLUTEPARSING) else { return };
            if let Some(&(x, y)) = moves.get(&id) {
                fresh |= !saved.contains_key(&id);
                saved.entry(id).or_insert((at.x, at.y));
                todo.push((unsafe { windows::Win32::UI::Shell::ILClone(pidl) }, (x, y)));
            }
        });
        let safe = !fresh || save(file, &saved);
        for (pidl, (x, y)) in todo {
            if safe {
                self.place(pidl, x as i32 - self.origin.x, y as i32 - self.origin.y);
            }
            unsafe { CoTaskMemFree(Some(pidl as _)) };
        }
    }

    fn restore(&self, file: &Path) {
        let mut saved = load(file);
        if saved.is_empty() {
            return;
        }
        let mut done = Vec::new();
        let _ = self.each(|item, _, pidl| {
            if let Some(id) = text(item, SIGDN_DESKTOPABSOLUTEPARSING)
                && let Some(&(x, y)) = saved.get(&id)
                && self.place(pidl, x, y)
            {
                done.push(id);
            }
        });
        for id in done {
            saved.remove(&id);
        }
        save(file, &saved);
    }

    fn place(&self, pidl: *const windows::Win32::UI::Shell::Common::ITEMIDLIST, x: i32, y: i32) -> bool {
        let at = POINT { x, y };
        unsafe {
            self.view
                .SelectAndPositionItems(1, &pidl, Some(&at), SVSI_POSITIONITEM.0 as u32)
                .is_ok()
        }
    }
}

fn calc_side(xs: impl Iterator<Item = f32>, origin_x: f32, cw: f32) -> f32 {
    let mut gaps: Vec<f32> = xs
        .map(|x| (x - origin_x).rem_euclid(cw))
        .filter(|g| *g > cw * 0.02 && *g < cw * 0.45)
        .collect();
    if gaps.is_empty() {
        return cw * 0.58;
    }
    gaps.sort_by(f32::total_cmp);
    let gap = gaps[gaps.len() / 2];
    (cw - 2.0 * gap - 1.0).clamp(cw * 0.45, cw * 0.82)
}

fn origin_of(list: HWND) -> POINT {
    let mut origin = POINT::default();
    let _ = unsafe { ClientToScreen(list, &mut origin) };
    origin
}

fn shell_item(raw: &[u8]) -> Option<IShellItem> {
    // SAFETY: raw, kabuktan alınmış bir kimliğin tam kopyasıdır.
    unsafe { SHCreateItemFromIDList(raw.as_ptr().cast()) }.ok()
}

fn facts_of(raw: &[u8]) -> Option<Facts> {
    let item = shell_item(raw)?;
    let kind = SFGAO_FOLDER | SFGAO_FILESYSTEM | SFGAO_STREAM;
    let has = unsafe { item.GetAttributes(kind) }.unwrap_or_default();
    // Zip dosyaları da "klasör" sayılır; akış özniteliğiyle ayrılır.
    let folder = has.0 & kind.0 == (SFGAO_FOLDER | SFGAO_FILESYSTEM).0;
    Some(Facts {
        id: text(&item, SIGDN_DESKTOPABSOLUTEPARSING)?,
        name: text(&item, SIGDN_NORMALDISPLAY).unwrap_or_default(),
        folder: if folder { text(&item, SIGDN_FILESYSPATH) } else { None },
    })
}

fn active_view(p: &IServiceProvider) -> Result<IShellView> {
    unsafe {
        let browser: IShellBrowser = p.QueryService(&SID_STopLevelBrowser)?;
        browser.QueryActiveShellView()
    }
}

fn text(item: &IShellItem, kind: SIGDN) -> Option<String> {
    unsafe {
        let p = item.GetDisplayName(kind).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        s
    }
}

fn image(item: &IShellItem) -> Option<Image> {
    unsafe {
        let factory: IShellItemImageFactory = item.cast().ok()?;
        let bmp = factory.GetImage(SIZE { cx: IMAGE, cy: IMAGE }, SIIGBF_RESIZETOFIT).ok()?;
        let mut info = BITMAP::default();
        GetObjectW(bmp.into(), size_of::<BITMAP>() as i32, Some((&raw mut info).cast()));
        let (w, h) = (info.bmWidth, info.bmHeight.abs());
        let mut out = None;
        if (1..=1024).contains(&w) && (1..=1024).contains(&h) && info.bmBitsPixel == 32 {
            let mut px = vec![0u8; (w * h * 4) as usize];
            let mut head = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let dc = CreateCompatibleDC(None);
            let n = GetDIBits(dc, bmp, 0, h as u32, Some(px.as_mut_ptr().cast()), &mut head, DIB_RGB_COLORS);
            let _ = DeleteDC(dc);
            if n == h {
                // Çarpılmamış gelirse renk alfayı aşar; çizimde taşmasın.
                for p in px.as_chunks_mut::<4>().0 {
                    let a = p[3];
                    p[..3].iter_mut().for_each(|c| *c = (*c).min(a));
                }
                let clear = px
                    .chunks_exact(w as usize * 4)
                    .take_while(|row| row.as_chunks::<4>().0.iter().all(|p| p[3] < 40))
                    .count();
                out = Some(Image { w, h, px, top: (clear as f32 / h as f32).min(0.6) });
            }
        }
        let _ = DeleteObject(bmp.into());
        out
    }
}

/// Masaüstünün (başka pencereler olmadan) istenen parçası. Yalnız bellekte kalır, kaydedilmez.
fn wallpaper(area: Rect) -> Option<Image> {
    let (w, h) = ((area.right - area.left) as i32, (area.bottom - area.top) as i32);
    if !(1..=1024).contains(&w) || !(1..=1024).contains(&h) {
        return None;
    }
    unsafe {
        let host = FindWindowW(w!("Progman"), None).ok()?;
        let mut r = RECT::default();
        GetWindowRect(host, &mut r).ok()?;
        let (fw, fh) = (r.right - r.left, r.bottom - r.top);
        if !(1..=16384).contains(&fw) || !(1..=16384).contains(&fh) {
            return None;
        }
        let info = |w: i32, h: i32| BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let dc = CreateCompatibleDC(None);
        let mut bits = std::ptr::null_mut();
        let bmp = CreateDIBSection(Some(dc), &info(fw, fh), DIB_RGB_COLORS, &mut bits, None, 0);
        let mut out = None;
        if let Ok(bmp) = bmp {
            let old = SelectObject(dc, bmp.into());
            // 2: PW_RENDERFULLCONTENT.
            let drawn = PrintWindow(host, dc, PRINT_WINDOW_FLAGS(2)).as_bool();
            let _ = GdiFlush();
            let (x0, y0) = (area.left as i32 - r.left, area.top as i32 - r.top);
            if drawn && x0 >= 0 && y0 >= 0 && x0 + w <= fw && y0 + h <= fh {
                let all = std::slice::from_raw_parts(bits.cast::<u8>(), (fw * fh * 4) as usize);
                let mut px = Vec::with_capacity((w * h * 4) as usize);
                for y in y0..y0 + h {
                    let i = ((y * fw + x0) * 4) as usize;
                    px.extend_from_slice(&all[i..i + (w * 4) as usize]);
                }
                if px.iter().any(|b| *b != 0) {
                    px.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p[3] = 255);
                    out = Some(Image { w, h, px, top: 0.0 });
                }
            }
            SelectObject(dc, old);
            let _ = DeleteObject(bmp.into());
        }
        let _ = DeleteDC(dc);
        out
    }
}

type Saved = BTreeMap<String, (i32, i32)>;

fn load(file: &Path) -> Saved {
    std::fs::read(file)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn save(file: &Path, saved: &Saved) -> bool {
    let tmp: PathBuf = file.with_extension("tmp");
    serde_json::to_vec_pretty(saved).is_ok_and(|b| std::fs::write(&tmp, b).is_ok())
        && std::fs::rename(&tmp, file).is_ok()
}

/// `path`, `folder` ile aynı klasör mü.
pub fn same_path(a: &str, b: &str) -> bool {
    a.trim_end_matches('\\').to_lowercase() == b.trim_end_matches('\\').to_lowercase()
}

/// `want` konumuna en yakın boş ve görünen (`seen`) ızgara hücresi. `skip`: taşınan simge.
pub fn free_cell(
    s: &Snapshot,
    area: Rect,
    want: (f32, f32),
    skip: &str,
    seen: impl Fn(f32, f32) -> bool,
) -> Option<(f32, f32)> {
    let near = |c: &(f32, f32)| (c.0 - want.0).hypot(c.1 - want.1);
    free_cells(s, area, skip, seen).into_iter().min_by(|a, b| near(a).total_cmp(&near(b)))
}

/// Taşınan simge için uzakça bir hücre; `pick`: 0..1 rastgele sayı.
pub fn far_cell(s: &Snapshot, area: Rect, from: (f32, f32), skip: &str, pick: f32, seen: impl Fn(f32, f32) -> bool) -> Option<(f32, f32)> {
    let cells = free_cells(s, area, skip, seen);
    let (cw, _) = s.cell;
    let good: Vec<_> = cells
        .iter()
        .copied()
        .filter(|c| (cw * 3.0..=cw * 11.0).contains(&(c.0 - from.0).abs()))
        .collect();
    let list = if good.is_empty() { cells } else { good };
    list.get(((list.len() as f32 * pick) as usize).min(list.len().saturating_sub(1))).copied()
}

fn free_cells(s: &Snapshot, area: Rect, skip: &str, seen: impl Fn(f32, f32) -> bool) -> Vec<(f32, f32)> {
    let (cw, ch) = s.cell;
    let mut out = Vec::new();
    // Izgaranın başlangıcı duran bir simgeden bulunur.
    let Some(base) = s.icons.iter().find(|i| i.id != skip).or(s.icons.first()) else { return out };
    let first = |v: f32, step: f32, lo: f32| v - ((v - lo) / step).floor() * step;
    let (x0, y0) = (first(base.x, cw, area.left), first(base.y, ch, area.top));
    let mut y = y0;
    while y + ch <= area.bottom + 1.0 {
        let mut x = x0;
        while x + cw <= area.right + 1.0 {
            let busy = s.icons.iter().any(|i| {
                i.id != skip && (i.x - x).abs() < cw * 0.8 && (i.y - y).abs() < ch * 0.8
            });
            if !busy && seen(x + cw * 0.3, y + ch * 0.4) {
                out.push((x, y));
            }
            x += cw;
        }
        y += ch;
    }
    out
}

/// Simgenin sayısal kimliği: ada bağlı, eksi ve oturum boyunca sabit.
pub fn icon_id(id: &str) -> isize {
    let hash = id.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    -((hash >> 2) as isize) - 1
}

/// Deneme kipi: `KARAKTER_DENEME` bir dosya yolu ise simgeler hep görünür sayılır, olanlar oraya yazılır.
pub fn trial() -> Option<&'static Path> {
    static PATH: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    PATH.get_or_init(|| std::env::var_os("KARAKTER_DENEME").map(PathBuf::from)).as_deref()
}

/// Noktada masaüstü mü görünüyor (üstünde başka pencere yok). Kendi pencerelerimiz sayılmaz.
pub fn is_open_desktop(x: f32, y: f32) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{GA_ROOT, GetAncestor, GetClassNameW, GetWindowThreadProcessId, WindowFromPoint};
    if trial().is_some() {
        return true;
    }
    unsafe {
        let h = WindowFromPoint(POINT { x: x as i32, y: y as i32 });
        if h.is_invalid() {
            return false;
        }
        let root: HWND = GetAncestor(h, GA_ROOT);
        let mut pid = 0;
        GetWindowThreadProcessId(root, Some(&mut pid));
        if pid == std::process::id() {
            return true;
        }
        let mut buf = [0u16; 32];
        let n = GetClassNameW(root, &mut buf).max(0) as usize;
        matches!(String::from_utf16_lossy(&buf[..n]).as_str(), "Progman" | "WorkerW")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn icon(id: &str, x: f32, y: f32) -> Icon {
        Icon { id: id.into(), key: icon_id(id), name: id.into(), folder: None, x, y, top: DEFAULT_TOP, image: None }
    }

    #[test]
    fn calc_side_ignores_single_off_grid_icon() {
        let cw = 100.0;
        // Bir tane ızgara dışı (gap=4) simge tüm simgelerin boyutunu bozmamalı.
        let xs = [4.0, 20.0, 120.0, 220.0, 320.0];
        let side = calc_side(xs.into_iter(), 0.0, cw);
        assert!((side - 59.0).abs() < 0.01, "{side}");
        // Hiç geçerli boşluk yoksa varsayılan cw * 0.58.
        assert!((calc_side([0.0, 100.0, 50.0].into_iter(), 0.0, cw) - 58.0).abs() < 0.01);
        // Sınırlar [cw * 0.45, cw * 0.82].
        assert!((calc_side([44.0].into_iter(), 0.0, cw) - 45.0).abs() < 0.01);
        assert!((calc_side([3.0].into_iter(), 0.0, cw) - 82.0).abs() < 0.01);
    }

    #[test]
    fn memory_caps_cached_images_and_evicts_oldest() {
        let mut m = Memory::default();
        let make = || Arc::new(Image { w: 1, h: 1, px: vec![0, 0, 0, 255], top: 0.12 });
        for i in 0..(MAX_IMAGES + 5) {
            m.insert_look(format!("id{i}"), 0.12, Some(make()));
        }
        let kept = m.looks.values().filter(|l| l.1.is_some()).count();
        assert_eq!(kept, MAX_IMAGES);
        assert_eq!(m.look_order.len(), MAX_IMAGES);
        for i in 0..5 {
            assert!(m.looks[&format!("id{i}")].1.is_none());
        }
        for i in 5..(MAX_IMAGES + 5) {
            assert!(m.looks[&format!("id{i}")].1.is_some());
        }
    }

    const AREA: Rect = Rect { left: 0.0, top: 0.0, right: 400.0, bottom: 300.0 };

    #[test]
    fn free_cell_skips_busy_and_stays_inside() {
        let s = Snapshot {
            icons: vec![icon("a", 10.0, 5.0), icon("b", 110.0, 5.0)],
            cell: (100.0, 100.0),
            ..Default::default()
        };
        assert_eq!(free_cell(&s, AREA, (100.0, 0.0), "", |_, _| true), Some((110.0, 105.0)));
        // Taşınan simgenin kendi hücresi boş sayılır.
        assert_eq!(free_cell(&s, AREA, (100.0, 0.0), "b", |_, _| true), Some((110.0, 5.0)));
        let far = free_cell(&s, AREA, (9000.0, 9000.0), "", |_, _| true).unwrap();
        assert!(far.0 + 100.0 <= 401.0 && far.1 + 100.0 <= 301.0, "{far:?}");
        assert_eq!(free_cell(&Snapshot::default(), AREA, (0.0, 0.0), "", |_, _| true), None);
        assert_eq!(free_cell(&s, AREA, (0.0, 0.0), "", |_, _| false), None);
    }

    #[test]
    fn saved_places_round_trip() {
        let f = std::env::temp_dir().join(format!("karakter-simge-{}.json", std::process::id()));
        assert!(load(&f).is_empty());
        let s = Saved::from([("Ödev".to_string(), (21, -3))]);
        assert!(save(&f, &s));
        assert_eq!(load(&f), s);
        let _ = std::fs::remove_file(f);
    }

    #[test]
    fn paths_compare_like_windows() {
        assert!(same_path(r"C:\Bir\İki\", r"c:\bir\İki"));
        assert!(!same_path(r"C:\Bir", r"C:\Biri"));
    }

    /// Gerçek masaüstünde bir simgeyi taşır, doğrular ve aynı yerine koyar.
    #[test]
    #[ignore]
    fn tasi_ve_geri_koy() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let f = std::env::temp_dir().join("karakter-simge-deneme.json");
        let v = View::desktop().unwrap();
        let read = || v.read(&mut Memory::default()).unwrap().unwrap();
        let first = read();
        let icon = first.icons.last().unwrap().clone();
        let area = Rect { left: 0.0, top: 0.0, right: 1900.0, bottom: 1000.0 };
        let to = free_cell(&first, area, (icon.x + 600.0, icon.y), &icon.id, |_, _| true).unwrap();
        v.apply(&BTreeMap::from([(icon.id.clone(), to)]), &f);
        std::thread::sleep(Duration::from_millis(300));
        let moved = read();
        v.restore(&f);
        std::thread::sleep(Duration::from_millis(300));
        let last = read();
        let at = |s: &Snapshot| s.icons.iter().find(|i| i.id == icon.id).map(|i| (i.x, i.y));
        println!("ilk {:?} istenen {to:?} olan {:?} son {:?}", at(&first), at(&moved), at(&last));
        assert_eq!(at(&moved), Some(to));
        let places = |s: &Snapshot| s.icons.iter().map(|i| (i.id.clone(), i.x as i32, i.y as i32)).collect::<std::collections::BTreeSet<_>>();
        assert_eq!(places(&first), places(&last));
        assert!(load(&f).is_empty());
        let _ = std::fs::remove_file(f);
    }

    /// Bu makinede salt okunur bakış.
    #[test]
    #[ignore]
    fn oku() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let v = View::desktop().unwrap();
        let t = Instant::now();
        let mut memory = Memory::default();
        let _ = v.refresh(&mut memory, 0, true).unwrap();
        println!("ilk okuma {:?}", t.elapsed());
        let t = Instant::now();
        while memory.load_images() {}
        memory.next = None;
        let s = v.refresh(&mut memory, 0, true).unwrap().unwrap();
        println!("kenar {} duvar {:?}", s.side, wallpaper(Rect { left: 400.0, top: 300.0, right: 495.0, bottom: 422.0 }).map(|i| (i.w, i.h, i.px[0..4].to_vec())));
        println!("{:?} hücre {:?} otomatik {} köken {:?}", t.elapsed(), s.cell, s.auto_arrange, v.origin);
        for i in &s.icons {
            println!("  {} ({}, {}) klasör {} açık {}", i.name, i.x, i.y, i.folder.is_some(), is_open_desktop(i.x + 40.0, i.y + 30.0));
        }
        if let Ok(dir) = std::env::var("ORNEK_KLASOR") {
            for (n, i) in s.icons.iter().enumerate() {
                let Some(img) = &i.image else { continue };
                let rgba = img.px.as_chunks::<4>().0.iter().flat_map(|p| [p[2], p[1], p[0], p[3]]).collect();
                let out = image::RgbaImage::from_raw(img.w as u32, img.h as u32, rgba).unwrap();
                out.save(format!("{dir}/simge{n}.png")).unwrap();
            }
        }
        for o in &s.open {
            println!("  açık klasör {:?}", o.rect);
        }
    }

    /// Kalabalık masaüstünün yükü: aynı simgeler defalarca okunarak benzetilir.
    #[test]
    #[ignore]
    fn olcum_simge() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let v = View::desktop().unwrap();
        let mut memory = Memory::default();
        let _ = v.read(&mut memory);
        while memory.load_images() {}
        let n = unsafe { v.view.ItemCount(SVGIO_ALLVIEW) }.unwrap().max(1);
        let time = |name: &str, rounds: i32, per: i32, f: &mut dyn FnMut()| {
            let t = Instant::now();
            (0..rounds).for_each(|_| f());
            let one = t.elapsed().as_secs_f64() * 1000.0 / f64::from(rounds * per);
            println!("{name}: {one:.4} ms");
        };
        println!("{n} simge");
        time("bağlanma (tur başına)", 30, 1, &mut || drop(View::desktop()));
        time("açık klasörler (tur başına)", 30, 1, &mut || drop(v.open_folders()));
        time("yalnız öğe + konum (simge başına)", 100, n, &mut || unsafe {
            for i in 0..n {
                let pidl = v.view.Item(i).unwrap();
                let _ = v.view.GetItemPosition(pidl);
                CoTaskMemFree(Some(pidl as _));
            }
        });
        time("tam okuma (simge başına)", 100, n, &mut || {
            let _ = v.read(&mut memory);
        });
        let peek = n + 3;
        time("hızlı tur (soru başına)", 100, peek, &mut || {
            assert!(v.unchanged(&mut memory, 0).unwrap());
        });
    }
}
