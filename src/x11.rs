//! Linux'ta ekran bağlantısı: saydam pencereler, olay kuyrukları ve pano.
//! X11 konuşulur; Wayland oturumunda XWayland üzerinden çalışır.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::Event;
use x11rb::protocol::screensaver::ConnectionExt as _;
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::xproto::*;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;
use x11rb::{COPY_DEPTH_FROM_PARENT, CURRENT_TIME, NONE};

x11rb::atom_manager! {
    pub(crate) Atoms: AtomsCookie {
        CLIPBOARD,
        UTF8_STRING,
        _GTK_FRAME_EXTENTS,
        _MOTIF_WM_HINTS,
        _NET_ACTIVE_WINDOW,
        _NET_CLIENT_LIST_STACKING,
        _NET_CURRENT_DESKTOP,
        _NET_FRAME_EXTENTS,
        _NET_WM_CM_S0,
        _NET_WM_DESKTOP,
        _NET_WM_NAME,
        _NET_WM_STATE,
        _NET_WM_STATE_ABOVE,
        _NET_WM_STATE_FULLSCREEN,
        _NET_WM_STATE_HIDDEN,
        _NET_WM_STATE_MAXIMIZED_HORZ,
        _NET_WM_STATE_MAXIMIZED_VERT,
        _NET_WM_STATE_SKIP_PAGER,
        _NET_WM_STATE_SKIP_TASKBAR,
        _NET_WM_WINDOW_TYPE,
        _NET_WM_WINDOW_TYPE_DESKTOP,
        _NET_WM_WINDOW_TYPE_DOCK,
        _NET_WM_WINDOW_TYPE_UTILITY,
        _NET_WORKAREA,
        _MASAUSTU_KARAKTER_KOMUT,
        _MASAUSTU_KARAKTER_PANO,
        _MASAUSTU_KARAKTER_TEK,
    }
}

pub(crate) struct X {
    pub(crate) conn: RustConnection,
    pub(crate) root: Window,
    pub(crate) atoms: Atoms,
    /// Yazı ve ekran ölçeği; 96 dpi = 1.0.
    pub(crate) scale: f32,
    depth: u8,
    visual: Visualid,
    colormap: Colormap,
    gc: Gcontext,
    /// Başka programların komut gönderdiği görünmez pencere.
    pub(crate) listener: Window,
    /// Pencere başına, sahibinin henüz almadığı olaylar.
    queues: Mutex<HashMap<Window, Vec<Event>>>,
    keys: Mutex<Option<GetKeyboardMappingReply>>,
    /// Saydamlığı bir birleştirici mi sağlıyor; en son ne zaman bakıldı.
    composited: Mutex<Option<(Instant, bool)>>,
    last_time: Mutex<Timestamp>,
}

fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Program boyunca tek bağlantı; ekran yoksa boş.
pub(crate) fn get() -> Option<&'static X> {
    static X11: OnceLock<Option<X>> = OnceLock::new();
    X11.get_or_init(X::open).as_ref()
}

pub(crate) fn need() -> Result<&'static X, String> {
    get().ok_or_else(|| "Ekrana bağlanılamadı. X11 veya XWayland gerekiyor.".into())
}

pub(crate) fn idle_seconds() -> u32 {
    // Wayland'de X yalnız kendi pencerelerine gelen tuşları sayar; süre yanıltır.
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        return 0;
    }
    get()
        .and_then(|x| x.conn.screensaver_query_info(x.root).ok()?.reply().ok())
        .map_or(0, |r| r.ms_since_user_input / 1000)
}

impl X {
    fn open() -> Option<X> {
        let (conn, at) = RustConnection::connect(None).ok()?;
        let screen = conn.setup().roots.get(at)?.clone();
        let atoms = Atoms::new(&conn).ok()?.reply().ok()?;
        // Alfa kanallı görsel; yoksa ekranınki kullanılır.
        let (depth, visual) = screen
            .allowed_depths
            .iter()
            .filter(|d| d.depth == 32)
            .flat_map(|d| d.visuals.iter().map(|v| (32, v)))
            .find(|(_, v)| v.class == VisualClass::TRUE_COLOR && v.red_mask == 0xFF_0000)
            .map_or((screen.root_depth, screen.root_visual), |(d, v)| (d, v.visual_id));
        let colormap = conn.generate_id().ok()?;
        conn.create_colormap(ColormapAlloc::NONE, colormap, screen.root, visual).ok()?;
        let listener = conn.generate_id().ok()?;
        conn.create_window(
            COPY_DEPTH_FROM_PARENT,
            listener,
            screen.root,
            -10,
            -10,
            1,
            1,
            0,
            WindowClass::INPUT_ONLY,
            0,
            &CreateWindowAux::new().override_redirect(1),
        )
        .ok()?;
        // Çizim bağlamı aynı derinlikte bir yüzey ister.
        let (pixmap, gc) = (conn.generate_id().ok()?, conn.generate_id().ok()?);
        conn.create_pixmap(depth, pixmap, screen.root, 1, 1).ok()?;
        conn.create_gc(gc, pixmap, &CreateGCAux::new().graphics_exposures(0)).ok()?;
        conn.free_pixmap(pixmap).ok()?;
        let dpi = x11rb::resource_manager::new_from_default(&conn)
            .ok()
            .and_then(|db| db.get_value::<f32>("Xft.dpi", "").ok().flatten());
        conn.flush().ok()?;
        Some(X {
            root: screen.root,
            atoms,
            scale: dpi.filter(|d| d.is_finite()).map_or(1.0, |d| (d / 96.0).clamp(1.0, 4.0)),
            depth,
            visual,
            colormap,
            gc,
            listener,
            queues: Mutex::new(HashMap::from([(listener, Vec::new())])),
            keys: Mutex::new(None),
            composited: Mutex::new(None),
            last_time: Mutex::new(CURRENT_TIME),
            conn,
        })
    }

    /// Gelen olayları pencerelerin kuyruklarına dağıtır; `true`: en az biri bizi ilgilendiriyor.
    pub(crate) fn pump(&self) -> bool {
        let mut any = false;
        while let Ok(Some(event)) = self.conn.poll_for_event() {
            let window = match &event {
                Event::ButtonPress(e) | Event::ButtonRelease(e) => {
                    *locked(&self.last_time) = e.time;
                    e.event
                }
                Event::MotionNotify(e) => e.event,
                Event::LeaveNotify(e) => e.event,
                Event::KeyPress(e) => {
                    *locked(&self.last_time) = e.time;
                    e.event
                }
                Event::FocusOut(e) => e.event,
                Event::ClientMessage(e) => e.window,
                Event::SelectionNotify(e) => e.requestor,
                Event::MappingNotify(_) => {
                    *locked(&self.keys) = None;
                    continue;
                }
                // Hatalar da buraya düşer: kapanmış bir pencereye sorulmuştur.
                _ => continue,
            };
            if let Some(list) = locked(&self.queues).get_mut(&window)
                && list.len() < 4096
            {
                list.push(event);
                any = true;
            }
        }
        any
    }

    /// Bir pencerenin bekleyen olayları.
    pub(crate) fn take(&self, window: Window) -> Vec<Event> {
        self.pump();
        locked(&self.queues).get_mut(&window).map(std::mem::take).unwrap_or_default()
    }

    /// `limit` dolana veya bir olay gelene kadar bekler.
    pub(crate) fn wait(&self, limit: Duration) {
        let _ = self.conn.flush();
        let end = Instant::now() + limit;
        while !self.pump() {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return;
            }
            let stream = self.conn.stream();
            let mut fds = [rustix::event::PollFd::new(stream, rustix::event::PollFlags::IN)];
            let time = rustix::event::Timespec {
                tv_sec: left.as_secs() as _,
                tv_nsec: left.subsec_nanos() as _,
            };
            match rustix::event::poll(&mut fds, Some(&time)) {
                Ok(0) => return,
                // Bağlantı koptuysa döngü işlemciyi yakmasın.
                Ok(_) if !fds[0].revents().contains(rustix::event::PollFlags::IN) => {
                    std::thread::sleep(left);
                    return;
                }
                Ok(_) => {}
                Err(_) => return,
            }
        }
    }

    /// Ekran sunucusu kapandı mı (oturum bitti).
    pub(crate) fn lost(&self) -> bool {
        let mut fds = [rustix::event::PollFd::new(self.conn.stream(), rustix::event::PollFlags::empty())];
        let now = rustix::event::Timespec { tv_sec: 0, tv_nsec: 0 };
        let gone = rustix::event::PollFlags::HUP | rustix::event::PollFlags::ERR;
        rustix::event::poll(&mut fds, Some(&now)).is_ok() && fds[0].revents().intersects(gone)
    }

    pub(crate) fn composited(&self) -> bool {
        let mut known = locked(&self.composited);
        if let Some((at, yes)) = *known
            && at.elapsed() < Duration::from_secs(2)
        {
            return yes;
        }
        let owner = self.conn.get_selection_owner(self.atoms._NET_WM_CM_S0).ok().and_then(|c| c.reply().ok());
        let yes = self.depth == 32 && owner.is_some_and(|o| o.owner != NONE);
        *known = Some((Instant::now(), yes));
        yes
    }

    /// 32 bitlik sayı dizisi özelliği.
    pub(crate) fn numbers(&self, window: Window, name: Atom, kind: impl Into<Atom>) -> Vec<u32> {
        self.conn
            .get_property(false, window, name, kind, 0, 4096)
            .ok()
            .and_then(|c| c.reply().ok())
            .and_then(|r| r.value32().map(Iterator::collect))
            .unwrap_or_default()
    }

    /// Komutu `to` penceresini açan programa iletir.
    pub(crate) fn command(&self, to: Window, id: u32) {
        let data = [id, 0, 0, 0, 0];
        let event = ClientMessageEvent::new(32, to, self.atoms._MASAUSTU_KARAKTER_KOMUT, data);
        let _ = self.conn.send_event(false, to, EventMask::NO_EVENT, event);
        let _ = self.conn.flush();
    }

    /// İmlecin yeri, basılı tuşlar ve altındaki en üst pencere.
    pub(crate) fn pointer(&self) -> Option<QueryPointerReply> {
        self.conn.query_pointer(self.root).ok()?.reply().ok()
    }

    /// Tuşun verdiği işaret; düzen, Shift, AltGr ve Caps Lock hesaba katılır.
    pub(crate) fn keysym(&self, code: Keycode, state: KeyButMask) -> u32 {
        let setup = self.conn.setup();
        let (low, high) = (setup.min_keycode, setup.max_keycode);
        let mut keys = locked(&self.keys);
        if keys.is_none() {
            *keys = self.conn.get_keyboard_mapping(low, high - low + 1).ok().and_then(|c| c.reply().ok());
        }
        let Some(map) = keys.as_ref() else { return 0 };
        let per = usize::from(map.keysyms_per_keycode);
        let from = usize::from(code.saturating_sub(low)) * per;
        map.keysyms.get(from..from + per).map_or(0, |row| pick_keysym(row, u16::from(state)))
    }

    /// Panodaki yazı. Sahibi cevap vermezse kısa sürede vazgeçilir.
    pub(crate) fn paste(&self, window: Window) -> Option<String> {
        let slot = self.atoms._MASAUSTU_KARAKTER_PANO;
        let time = *locked(&self.last_time);
        self.conn.convert_selection(window, self.atoms.CLIPBOARD, self.atoms.UTF8_STRING, slot, time).ok()?;
        self.conn.flush().ok()?;
        let end = Instant::now() + Duration::from_millis(300);
        let answer = loop {
            self.pump();
            let mut queues = locked(&self.queues);
            let list = queues.get_mut(&window)?;
            if let Some(i) = list.iter().position(|e| matches!(e, Event::SelectionNotify(_))) {
                let Event::SelectionNotify(e) = list.remove(i) else { return None };
                break e;
            }
            drop(queues);
            if Instant::now() > end {
                return None;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        if answer.property == NONE {
            return None;
        }
        let text = self.conn.get_property(true, window, slot, AtomEnum::ANY, 0, 4096).ok()?.reply().ok()?;
        (text.type_ == self.atoms.UTF8_STRING).then(|| String::from_utf8_lossy(&text.value).into_owned())
    }

    pub(crate) fn last_time(&self) -> Timestamp {
        *locked(&self.last_time)
    }
}

/// Tablo sırası: 1. düzen (2), 2. düzen (2), 1. düzenin AltGr'si (2), 2. düzenin AltGr'si (2).
fn pick_keysym(row: &[u32], state: u16) -> u32 {
    let at = |i: usize| row.get(i).copied().unwrap_or(0);
    let mut group = usize::from(state >> 13 & 3).min(1) * 2;
    if at(group) == 0 {
        group = 0;
    }
    if state & u16::from(KeyButMask::MOD5) != 0 && at(4 + group) != 0 {
        group += 4;
    }
    let letter = to_char(at(group)).is_some_and(char::is_alphabetic);
    let shift = state & u16::from(KeyButMask::SHIFT) != 0;
    let caps = letter && state & u16::from(KeyButMask::LOCK) != 0;
    let upper = at(group + 1);
    if shift != caps && upper != 0 { upper } else { at(group) }
}

/// Tuş işaretinin harfi.
pub(crate) fn to_char(sym: u32) -> Option<char> {
    match sym {
        0x20..=0x7E | 0xA0..=0xFF => char::from_u32(sym),
        0x0100_0000..=0x0110_FFFF => char::from_u32(sym - 0x0100_0000),
        0x1AA => Some('Ş'),
        0x1BA => Some('ş'),
        0x2A9 => Some('İ'),
        0x2AB => Some('Ğ'),
        0x2B9 => Some('ı'),
        0x2BB => Some('ğ'),
        0x20AC => Some('€'),
        0xFFAA..=0xFFB9 => char::from_u32(sym - 0xFF80),
        _ => None,
    }
}

/// Dolu piksellerin dikdörtgenleri: satır parçaları, alt alta aynı olanlar birleşik.
fn solid(px: &[u8], w: i32, h: i32, least: u8) -> Vec<Rectangle> {
    let mut out: Vec<Rectangle> = Vec::new();
    // Bir önceki satırın parçaları `out` içinde buradan başlar.
    let mut last = 0;
    let mut runs: Vec<(i16, u16)> = Vec::new();
    for (y, row) in px.chunks_exact(w as usize * 4).take(h as usize).enumerate() {
        runs.clear();
        let mut from = None;
        for x in 0..=w as usize {
            let full = x < w as usize && row[x * 4 + 3] >= least;
            match (full, from) {
                (true, None) => from = Some(x),
                (false, Some(f)) => {
                    runs.push((f as i16, (x - f) as u16));
                    from = None;
                }
                _ => {}
            }
        }
        let above = &mut out[last..];
        let same = above.len() == runs.len()
            && above.iter().zip(&runs).all(|(r, run)| (r.x, r.width) == *run && r.y as usize + usize::from(r.height) == y);
        if same {
            above.iter_mut().for_each(|r| r.height += 1);
        } else {
            last = out.len();
            out.extend(runs.iter().map(|&(x, width)| Rectangle { x, y: y as i16, width, height: 1 }));
        }
    }
    out
}

/// Fareyi nasıl karşıladığı.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Touch {
    /// Tıklama altındaki pencereye geçer.
    Through,
    /// Yalnız dolu pikselleri tıklanır.
    Solid,
}

/// Pencere yöneticisinin karışmadığı veya (menüde) yönettiği saydam pencere.
pub(crate) struct Sheet {
    x: &'static X,
    pub(crate) id: Window,
    touch: Touch,
    managed: bool,
    pixmap: Option<Pixmap>,
    at: (i32, i32),
    size: (i32, i32),
    /// Son basılan pikseller; aynısı yeniden gönderilmez.
    px: Vec<u8>,
    /// Kenarlar pencere biçimiyle mi kesildi (birleştirici yokken).
    cut: bool,
}

impl Sheet {
    /// `managed`: klavye odağı alabilen menü penceresi.
    pub(crate) fn new(touch: Touch, managed: bool, events: EventMask) -> Result<Self, String> {
        let x = need()?;
        let make = || -> Result<Window, Box<dyn std::error::Error>> {
            let id = x.conn.generate_id()?;
            let aux = CreateWindowAux::new()
                .background_pixel(0)
                .border_pixel(0)
                .colormap(x.colormap)
                .override_redirect(u32::from(!managed))
                .event_mask(events);
            x.conn
                .create_window(x.depth, id, x.root, 0, 0, 1, 1, 0, WindowClass::INPUT_OUTPUT, x.visual, &aux)?
                .check()?;
            x.conn.change_property8(PropMode::REPLACE, id, AtomEnum::WM_CLASS, AtomEnum::STRING, b"masaustu-karakter\0masaustu-karakter\0")?;
            x.conn.change_property8(PropMode::REPLACE, id, x.atoms._NET_WM_NAME, x.atoms.UTF8_STRING, "Masaüstü Karakter".as_bytes())?;
            if touch == Touch::Through {
                x.conn.shape_rectangles(shape::SO::SET, shape::SK::INPUT, ClipOrdering::UNSORTED, id, 0, 0, &[])?;
            }
            Ok(id)
        };
        let id = make().map_err(|e| format!("Pencere oluşturulamadı: {e}"))?;
        locked(&x.queues).insert(id, Vec::new());
        Ok(Sheet {
            x,
            id,
            touch,
            managed,
            pixmap: None,
            at: (0, 0),
            size: (1, 1),
            px: Vec::new(),
            cut: false,
        })
    }

    /// Önceden çarpılmış BGRA tuvali pencereye basar.
    pub(crate) fn present(&mut self, left: i32, top: i32, w: i32, h: i32, px: &[u8]) -> bool {
        if w <= 0 || h <= 0 || w > 8192 || h > 8192 {
            return false;
        }
        let Some(px) = px.get(..w as usize * h as usize * 4) else { return false };
        self.paint(left, top, w, h, px).is_ok() && self.x.conn.flush().is_ok()
    }

    fn paint(&mut self, left: i32, top: i32, w: i32, h: i32, px: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
        let conn = &self.x.conn;
        let cut = !self.x.composited();
        let fresh = self.size != (w, h) || self.pixmap.is_none();
        let changed = fresh || cut != self.cut || self.px != px;
        if changed {
            if fresh {
                if let Some(old) = self.pixmap.take() {
                    conn.free_pixmap(old)?;
                }
                let id = conn.generate_id()?;
                conn.create_pixmap(self.x.depth, id, self.id, w as u16, h as u16)?;
                self.pixmap = Some(id);
            }
            let Some(pixmap) = self.pixmap else { return Ok(()) };
            // Büyük resim tek istekte sığmayabilir.
            let stride = w as usize * 4;
            let rows = ((conn.maximum_request_bytes() - 64) / stride).max(1);
            for (i, part) in px.chunks(rows * stride).enumerate() {
                let height = (part.len() / stride) as u16;
                let y = (i * rows) as i16;
                conn.put_image(ImageFormat::Z_PIXMAP, pixmap, self.x.gc, w as u16, height, 0, y, 0, self.x.depth, part)?;
            }
            // Sunucu pencereyi bu yüzeyden kendisi yeniler; üstü açılınca boş kalmaz.
            conn.change_window_attributes(self.id, &ChangeWindowAttributesAux::new().background_pixmap(pixmap))?;
        }
        if self.at != (left, top) || self.size != (w, h) {
            let aux = ConfigureWindowAux::new().x(left).y(top).width(w as u32).height(h as u32);
            conn.configure_window(self.id, &aux)?;
        }
        if changed {
            if cut {
                let area = solid(px, w, h, 128);
                conn.shape_rectangles(shape::SO::SET, shape::SK::BOUNDING, ClipOrdering::YX_BANDED, self.id, 0, 0, &area)?;
            } else if self.cut {
                conn.shape_mask(shape::SO::SET, shape::SK::BOUNDING, self.id, 0, 0, NONE)?;
            }
            if self.touch == Touch::Solid {
                let area = solid(px, w, h, 1);
                conn.shape_rectangles(shape::SO::SET, shape::SK::INPUT, ClipOrdering::YX_BANDED, self.id, 0, 0, &area)?;
            }
            conn.clear_area(false, self.id, 0, 0, 0, 0)?;
            self.px.clear();
            self.px.extend_from_slice(px);
            self.cut = cut;
        }
        (self.at, self.size) = ((left, top), (w, h));
        Ok(())
    }

    pub(crate) fn shift(&mut self, left: i32, top: i32) {
        if self.at != (left, top) {
            self.at = (left, top);
            let _ = self.x.conn.configure_window(self.id, &ConfigureWindowAux::new().x(left).y(top));
            let _ = self.x.conn.flush();
        }
    }

    pub(crate) fn show(&self) {
        let _ = self.x.conn.map_window(self.id);
        // Pencere yöneticisi yeni açılan pencereyi başka yere koyabilir.
        if self.managed {
            let _ = self.x.conn.configure_window(self.id, &ConfigureWindowAux::new().x(self.at.0).y(self.at.1));
        }
        let _ = self.x.conn.flush();
    }

    pub(crate) fn hide(&self) {
        let _ = self.x.conn.unmap_window(self.id);
        let _ = self.x.conn.flush();
    }

    pub(crate) fn stack(&self, mode: StackMode) {
        let _ = self.x.conn.configure_window(self.id, &ConfigureWindowAux::new().stack_mode(mode));
        let _ = self.x.conn.flush();
    }

    pub(crate) fn drawn(&self) -> bool {
        self.pixmap.is_some()
    }

    pub(crate) fn take(&self) -> Vec<Event> {
        self.x.take(self.id)
    }

    pub(crate) fn x(&self) -> &'static X {
        self.x
    }
}

impl Drop for Sheet {
    fn drop(&mut self) {
        locked(&self.x.queues).remove(&self.id);
        if let Some(p) = self.pixmap {
            let _ = self.x.conn.free_pixmap(p);
        }
        let _ = self.x.conn.destroy_window(self.id);
        let _ = self.x.conn.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solid_covers_exactly_the_full_pixels() {
        let shape = ["..##..", "..##..", "#....#", "......", "######"];
        let (w, h) = (6, shape.len() as i32);
        let px: Vec<u8> = shape.concat().chars().flat_map(|c| [0, 0, 0, if c == '#' { 200 } else { 0 }]).collect();
        let rects = solid(&px, w, h, 128);
        assert_eq!(rects.len(), 4);
        assert_eq!((rects[0].x, rects[0].y, rects[0].width, rects[0].height), (2, 0, 2, 2));
        let mut back = vec![false; (w * h) as usize];
        for r in &rects {
            for y in r.y..r.y + r.height as i16 {
                for x in r.x..r.x + r.width as i16 {
                    let i = (i32::from(y) * w + i32::from(x)) as usize;
                    assert!(!back[i], "çakışan dikdörtgen");
                    back[i] = true;
                }
            }
        }
        let want: Vec<bool> = shape.concat().chars().map(|c| c == '#').collect();
        assert_eq!(back, want);
        assert!(solid(&px, w, h, 201).is_empty());
    }

    #[test]
    fn turkish_keys_become_letters() {
        // Türkçe düzende i, ı, ş ve e (AltGr ile €) tuşları.
        let i = [0x69, 0x2A9, 0x69, 0x2A9];
        let e = [0x65, 0x45, 0x65, 0x45, 0x20AC, 0];
        let (shift, lock, altgr) = (1, 2, 0x80);
        let read = |row: &[u32], state| to_char(pick_keysym(row, state));
        assert_eq!(read(&i, 0), Some('i'));
        assert_eq!(read(&i, shift), Some('İ'));
        assert_eq!(read(&i, lock), Some('İ'));
        assert_eq!(read(&i, lock | shift), Some('i'));
        assert_eq!(read(&[0x2B9, 0x49], shift), Some('I'));
        assert_eq!(read(&[0x1BA, 0x1AA], 0), Some('ş'));
        assert_eq!(read(&e, altgr), Some('€'));
        assert_eq!(read(&e, altgr | shift), Some('€'));
        // Caps Lock rakamı değiştirmez; ikinci düzen kendi sütunundan okunur.
        assert_eq!(read(&[0x31, 0x21], lock), Some('1'));
        assert_eq!(read(&[0x61, 0x41, 0x0100_0444, 0x0100_0424], 1 << 13), Some('ф'));
        assert_eq!(to_char(0xFFB7), Some('7'));
        assert_eq!(to_char(0xFF0D), None);
    }
}
