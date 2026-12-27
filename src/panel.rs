//! Karakterin çekmecesi: sohbet satırı, oyuncaklar, masaüstü işleri ve ayarlar.
//! Arkasından karakterin kendisi bakar. Windows menüsü yerine açılır.

use std::cell::RefCell;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HGLOBAL, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows::Win32::UI::Input::KeyboardAndMouse::{SetFocus, VK_ESCAPE, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_TAB, GetKeyState};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use crate::types::Nature;
use crate::bubble::wrap;
use crate::chat::MAX_ASK;
use crate::stage::{Affine, Canvas, Picture};
use crate::text::Pen;
use crate::types::Rect;
use crate::window::{self, MenuState, Surface};

const CLASS: PCWSTR = w!("MasaustuKarakterV2Panel");

// Ölçüler mantıksal piksel (96 dpi).
const W: f32 = 336.0;
/// Karakterin çekmecenin üstünde kalan kısmı.
const PEEK: f32 = 76.0;
const PAD: f32 = 18.0;
const LINE: f32 = 19.0;
/// İsim çarkının boyu.
const DRUM: f32 = 42.0;
/// Açıldıktan sonra odak kaybının sayılmadığı süre.
const SETTLE: Duration = Duration::from_millis(400);

// Renkler: petrol zemin, tereyağı vurgu, mercan yalnız kapatmada ve hatada.
const EDGE: [u8; 3] = [8, 30, 38];
const GROUND: [u8; 3] = [18, 56, 68];
const WELL: [u8; 3] = [12, 42, 52];
const LIFT: [u8; 3] = [32, 80, 92];
const BUTTER: [u8; 3] = [255, 209, 102];
const CORAL: [u8; 3] = [255, 128, 108];
const LIGHT: [u8; 3] = [236, 246, 243];
const SOFT: [u8; 3] = [160, 200, 200];

/// 12x12 oyuncak resimleri. y sarı, c mercan, w açık, d koyu, t yumuşak.
type Icon = [&'static str; 12];

const COME: Icon = [
    "....cccc....", "...cccccc...", "..cccwwccc..", "..ccwwwwcc..", "..ccwwwwcc..", "..cccwwccc..",
    "...cccccc...", "...cccccc...", "....cccc....", ".....cc.....", "..tttcctt...", "....tttt....",
];
const CHASE: Icon = [
    "....w.......", "....ww......", "tt..www.....", "....wwww....", "ttt.wwwww...", "....wwwwww..",
    "tt..wwwwwww.", "....wwwww...", "....ww.ww...", ".ttt.w..ww..", "........ww..", "............",
];
const BALL: Icon = [
    "....cccc....", "..ccccwwcc..", ".cccccwwwcc.", ".wccccwwwww.", "wwwcccwwwwww", "wwwwwyywwwww",
    "cccccyyccccc", "ccccwwwccccc", ".cccwwwcccc.", ".ccwwwwwccc.", "..cwwwwwcc..", "....wwww....",
];
const SEEK: Icon = [
    "............", "............", "...yyyyyy...", "..yyyyyyyy..", ".yyyyyyyyyy.", ".yywdyywdyy.",
    ".yywdyywdyy.", ".yyyyyyyyyy.", "tttttttttttt", "tttttttttttt", ".tt.tttt.tt.", "............",
];
const COOKIE: Icon = [
    "....yyyy....", "..yyyyyy....", ".yydyyyyy...", ".yyyyyydyy..", "yyyyyyyyyyyy", "yydyyyyyyyyy",
    "yyyyydyyyydy", "yyyyyyyyyyyy", ".yyyyyyydyy.", ".yydyyyyyyy.", "..yyyyydyy..", "....yyyy....",
];
const MOON: Icon = [
    "....yyy...w.", "..yyyy......", ".yyyy.....w.", ".yyy........", "yyyy...w....", "yyyy........",
    "yyyyy.......", "yyyyyy...yy.", ".yyyyyyyyyy.", ".yyyyyyyyy..", "..yyyyyyy...", "....yyy.....",
];
const GLASS: Icon = [
    "..wwwwwwww..", "...t....t...", "...tyyyyt...", "...tyyyyt...", "....tyyt....", ".....ty.....",
    ".....yt.....", "....t.yt....", "...t..y.t...", "...tyyyyt...", "..wwwwwwww..", "............",
];
const STAR: Icon = [
    ".....yy.....", ".....yy.....", "....yyyy....", "yyyyywwyyyyy", ".yyywwwwyyy.", "..yyywwyyy..",
    "...yyyyyy...", "..yyyyyyyy..", "..yyyy.yyy..", ".yyy....yyy.", ".yy......yy.", "............",
];
const CHART: Icon = [
    "wwwwwwwwwwww", "wttttttttttw", "wtyttttttttw", "wttdttttyttw", "wtttdttdtttw", "wttttyttdttw",
    "wttttttttytw", "wttyttttdttw", "wtttddydtttw", "wttttttttttw", "wwwwwwwwwwww", "............",
];
const TEA: Icon = [
    "...t...t....", "....t...t...", "...t...t....", "............", ".wwwwwwwww..", ".wyyyyyyywww",
    ".wwwwwwwww.w", ".wwwwwwwwwww", ".wwwwwwwww..", "..wwwwwww...", "tttttttttttt", ".tttttttttt.",
];
const NOTE: Icon = [
    "....yyyyyyy.", "....yyyyyyy.", "....y.....y.", "....y.....y.", "....y.....y.", "....y.....y.",
    "....y.....y.", "..yyy...yyy.", ".yyyy..yyyy.", ".yyyy..yyyy.", "..yy....yy..", "............",
];
const SCROLL: Icon = [
    "tttttttttttt", "twwwwwwwwwwt", "..wwwwwwww..", "..wdddddww..", "..wwwwwwww..", "..wddddddw..",
    "..wwwwwwww..", "..wdddwccw..", "..wwwwwccw..", "..wwwwwwww..", "twwwwwwwwwwt", "tttttttttttt",
];
const SCISSORS: Icon = [
    "ww........ww", ".ww......ww.", "..ww....ww..", "...ww..ww...", "....wwww....", ".....ww.....",
    "....cccc....", "..cccccccc..", ".cc.cccc.cc.", ".c...cc...c.", ".cc.cccc.cc.", "..ccc..ccc..",
];
const PLUSH: Icon = [
    ".yy......yy.", ".yyyyyyyyyy.", "..yyyyyyyy..", "..ydyyyydy..", "..yyyccyyy..", "...yyyyyy...",
    ".yyyyyyyyyy.", ".yyywwwwyyy.", "..yywwwwyy..", "..yyyyyyyy..", "..yyy..yyy..", "............",
];
const TARGET: Icon = [
    "....cccc....", "..cccccccc..", ".ccwwwwwwcc.", ".cwwwwwwwwc.", "ccwwccccwwcc", "ccwwcyycwwcc",
    "ccwwcyycwwcc", "ccwwccccwwcc", ".cwwwwwwwwc.", ".ccwwwwwwcc.", "..cccccccc..", "....cccc....",
];
const BUBBLE: Icon = [
    "............", "..wwwwwwww..", ".wwwwwwwwww.", "wwwwwwwwwwww", "wwddwddwddww", "wwddwddwddww",
    "wwwwwwwwwwww", ".wwwwwwwwww.", "..wwwwwwww..", "..www.......", ".ww.........", "............",
];
const FOLDER: Icon = [
    "............", ".yyyyy......", ".yyyyyy.....", ".yyyyyyyyyy.", ".yyyyyyyyyy.", ".wwwwwwwwww.",
    ".yyyyyyyyyy.", ".yyyyyyyyyy.", ".yyyyyyyyyy.", ".yyyyyyyyyy.", "............", "............",
];
const CARRY: Icon = [
    ".....ww.....", "....wwww....", "...wwwwww...", ".....ww.....", ".....ww.....", "............",
    "..yyyyyyyy..", "..yyyyyyyy..", "..yywwwwyy..", "..yyyyyyyy..", "..yyyyyyyy..", "............",
];
const RESTORE: Icon = [
    "............", "...w........", "..ww........", ".wwwwwwww...", "..ww....ww..", "...w.....ww.",
    ".........ww.", ".........ww.", "........ww..", "...wwwwww...", "............", "............",
];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Toy(&'static Icon),
    Row(&'static Icon),
    Switch(bool),
    Size(u8, bool),
    Text,
    Field,
    /// İsim çarkının bir yanı: kaç isim döndüreceği.
    Wheel(i32),
}

#[derive(Clone)]
struct Item {
    id: usize,
    kind: Kind,
    label: String,
    /// sol, üst, en, boy
    r: [f32; 4],
}

const FIELD: usize = 1000;
const WHEEL: usize = 1001;
const WHEEL_BACK: usize = 1002;
const WHEEL_NEXT: usize = 1003;
/// Çark durunca karakterin değişmesi için beklenen süre.
const CHOOSE: Duration = Duration::from_millis(420);
/// Çarktaki iki isim arasındaki açı (radyan).
const STEP: f32 = 0.72;

pub enum Action {
    /// Menü komut numarası.
    Command(usize),
    Say(String),
}

enum Raw {
    Move(i32, i32),
    Down(i32, i32),
    Leave,
    Char(u16),
    Key(u16, bool),
    Wheel(i32),
    Blur,
}

struct Shared {
    raw: RefCell<Vec<Raw>>,
}

pub struct Panel {
    hwnd: HWND,
    shared: *mut Shared,
    surface: Option<Surface>,
    pen: Pen,
    canvas: Canvas,
    pub state: MenuState,
    open: bool,
    dpi: f32,
    at: (i32, i32),
    area: Rect,
    /// Panelin alt kenarı sabit kalır, cevap uzadıkça yukarı büyür.
    bottom: i32,
    /// Karakterin göz kırpan kareleri.
    portrait: Vec<(i32, i32, Vec<u8>)>,
    name: String,
    mood: String,
    reply: String,
    failed: bool,
    pub thinking: bool,
    input: String,
    high: Option<u16>,
    hover: Option<usize>,
    /// Sekme tuşuyla gelinen düğme.
    focus: Option<usize>,
    dirty: bool,
    tick: u32,
    before: HWND,
    opened: Instant,
    /// Çarkın hedefi ve o anki yeri (isim sayısı olarak, sarılmadan).
    aim: i32,
    roll: f32,
    rolled: Instant,
    /// Kullanıcı çevirdi, seçim henüz bildirilmedi.
    turned: Option<Instant>,
    /// Dokunmatik yüzeyin yarım kalan tekerlek adımı.
    notch: i32,
}

impl Panel {
    pub fn new(state: MenuState) -> Result<Self, String> {
        unsafe {
            let module = GetModuleHandleW(None).map_err(|e| format!("Modül alınamadı: {e}"))?;
            let instance = HINSTANCE(module.0);
            let class = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(wndproc),
                hInstance: instance,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: CLASS,
                ..Default::default()
            };
            RegisterClassExW(&class);
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                CLASS,
                w!("Karakter menüsü"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                Some(instance),
                None,
            )
            .map_err(|e| format!("Menü penceresi açılamadı: {e}"))?;
            let aim = state.character as i32;
            let shared = Box::into_raw(Box::new(Shared { raw: RefCell::new(Vec::new()) }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, shared as isize);
            Ok(Panel {
                hwnd,
                shared,
                surface: None,
                pen: Pen::new().ok_or("Yazı çizilemiyor.")?,
                canvas: Canvas::default(),
                state,
                open: false,
                dpi: 1.0,
                at: (0, 0),
                area: Rect { left: 0.0, top: 0.0, right: 1280.0, bottom: 720.0 },
                bottom: 0,
                portrait: Vec::new(),
                name: String::new(),
                mood: "".into(),
                reply: String::new(),
                failed: false,
                thinking: false,
                input: String::new(),
                high: None,
                hover: None,
                focus: None,
                dirty: false,
                tick: 0,
                before: HWND::default(),
                opened: Instant::now(),
                aim,
                roll: aim as f32,
                rolled: Instant::now(),
                turned: None,
                notch: 0,
            })
        }
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Karakterin kare ölçeği: bir pikseli ekranda tam sayı piksel olsun.
    pub fn portrait_scale(dpi: f32) -> f32 {
        (3.6 * dpi).round() / 6.0
    }

    pub fn set_character(&mut self, name: &str, portrait: Vec<(i32, i32, Vec<u8>)>) {
        self.name = name.into();
        self.portrait = portrait;
        self.dirty = true;
    }

    pub fn set_mood(&mut self, mood: &str) {
        if self.mood != mood {
            self.mood = mood.into();
            self.dirty = true;
        }
    }

    pub fn set_focusing(&mut self, on: bool) {
        self.dirty |= self.state.focusing != on;
        self.state.focusing = on;
    }

    pub fn set_state(&mut self, s: MenuState) {
        let focusing = self.state.focusing && s.nature == self.state.nature;
        self.state = MenuState { focusing, ..s };
        if self.turned.is_none() {
            self.aim += self.way_to(self.state.character);
        }
        self.dirty = true;
    }

    /// Çarkta `i` numaralı isme en kısa yol.
    fn way_to(&self, i: usize) -> i32 {
        let n = self.state.characters.len().max(1) as i32;
        let d = (i as i32 - self.aim).rem_euclid(n);
        if d > n / 2 { d - n } else { d }
    }

    fn turn(&mut self, by: i32) {
        if self.state.characters.len() < 2 || by == 0 {
            return;
        }
        self.aim += by;
        self.turned = Some(Instant::now());
        self.dirty = true;
    }

    pub fn rolling(&self) -> bool {
        self.open && self.roll != self.aim as f32
    }

    /// Çarkı ilerletir; durduysa seçilen karakteri bildirir.
    fn spin(&mut self, out: &mut Vec<Action>) {
        let dt = self.rolled.elapsed().as_secs_f32().min(0.05);
        self.rolled = Instant::now();
        let left = self.aim as f32 - self.roll;
        if left != 0.0 {
            self.roll = if left.abs() < 0.01 { self.aim as f32 } else { self.roll + left * (1.0 - (-dt * 13.0).exp()) };
            self.dirty = true;
        } else if self.turned.is_some_and(|t| t.elapsed() >= CHOOSE) {
            self.turned = None;
            let i = self.aim.rem_euclid(self.state.characters.len().max(1) as i32) as usize;
            if i != self.state.character {
                out.push(Action::Command(window::CMD_CHARACTER + i));
            }
        }
    }

    pub fn answer(&mut self, text: &str, failed: bool) {
        self.reply = text.into();
        self.failed = failed;
        self.thinking = false;
        self.dirty = true;
    }

    /// `anchor`: karakterin veya imlecin yeri; `gap`: ondan bırakılacak yatay boşluk.
    pub fn open(&mut self, anchor: (f32, f32), gap: f32, dpi: f32, area: Rect) {
        self.dpi = dpi.clamp(0.75, 4.0);
        self.area = area;
        let w = W * self.dpi;
        let right = anchor.0 + gap;
        let x = if right + w + 8.0 <= area.right { right } else { anchor.0 - gap - w };
        let low = area.bottom - 8.0;
        let high = area.top + self.height() * self.dpi + 8.0;
        self.at.0 = x.min(area.right - w - 8.0).max(area.left + 8.0) as i32;
        self.bottom = (anchor.1 + 30.0 * self.dpi).max(high).min(low) as i32;
        (self.hover, self.focus) = (None, None);
        self.open = true;
        self.opened = Instant::now();
        self.dirty = true;
        self.render();
        unsafe {
            (*self.shared).raw.borrow_mut().clear();
            self.before = GetForegroundWindow();
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            let _ = SetForegroundWindow(self.hwnd);
            let _ = SetFocus(Some(self.hwnd));
        }
    }

    pub fn close(&mut self) {
        if !std::mem::take(&mut self.open) {
            return;
        }
        unsafe {
            let front = GetForegroundWindow() == self.hwnd;
            let _ = ShowWindow(self.hwnd, SW_HIDE);
            if front && !self.before.is_invalid() {
                let _ = SetForegroundWindow(self.before);
            }
        }
    }

    /// Bekleyen tuş ve fareyi işler, değiştiyse yeniden çizer. `secs`: programın açık süresi.
    pub fn poll(&mut self, secs: f32) -> Vec<Action> {
        // SAFETY: shared, Drop'a kadar geçerli; borç hemen bırakılır.
        let raw = std::mem::take(&mut *unsafe { &*self.shared }.raw.borrow_mut());
        let mut out = Vec::new();
        if !self.open {
            return out;
        }
        for r in raw {
            match r {
                Raw::Move(x, y) => self.set_hover(self.hit(x, y)),
                Raw::Leave => self.set_hover(None),
                Raw::Down(x, y) => {
                    self.focus = None;
                    if let Some(id) = self.hit(x, y) {
                        self.press(id, &mut out);
                    }
                }
                Raw::Char(c) => self.typed(c),
                Raw::Key(k, shift) => self.key(k, shift, &mut out),
                Raw::Wheel(d) if matches!(self.hover, Some(WHEEL..=WHEEL_NEXT)) => {
                    self.notch -= d;
                    self.turn(self.notch / 120);
                    self.notch %= 120;
                }
                Raw::Wheel(_) => {}
                // Tepsiden açılırken görev çubuğu odağı bir an geri alabilir.
                // Denemede başka pencereler öndeyken de açık kalır.
                Raw::Blur if crate::desktop::trial().is_none() && self.opened.elapsed() > SETTLE => self.close(),
                Raw::Blur => {}
            }
            if !self.open {
                return out;
            }
        }
        // Odağı hiç alamadıysa da dışarı tıklayınca kapanır.
        if self.opened.elapsed() > SETTLE && window::left_button() && self.outside(window::cursor()) {
            self.close();
            return out;
        }
        self.spin(&mut out);
        let tick = (secs * 4.0) as u32;
        if self.dirty || tick != self.tick {
            self.tick = tick;
            self.render();
        }
        out
    }

    fn outside(&self, (x, y): (f32, f32)) -> bool {
        let (x, y) = (x as i32, y as i32);
        x < self.at.0 || y < self.at.1 || x >= self.at.0 + self.canvas.w || y >= self.at.1 + self.canvas.h
    }

    fn set_hover(&mut self, id: Option<usize>) {
        self.dirty |= self.hover != id;
        self.hover = id;
    }

    fn press(&mut self, id: usize, out: &mut Vec<Action>) {
        self.dirty = true;
        if id == FIELD {
            return;
        }
        if let Some(Kind::Wheel(by)) = self.items().iter().find(|i| i.id == id).map(|i| i.kind) {
            self.turn(by);
            return;
        }
        let keep = self.items().iter().any(|i| {
            i.id == id && matches!(i.kind, Kind::Switch(_) | Kind::Size(..))
        });
        out.push(Action::Command(id));
        // Yapacağı şey ekranda görünsün diye çekilir; ayarlar açık kalır.
        if !keep {
            self.close();
        }
    }

    fn typed(&mut self, c: u16) {
        match c {
            8 => {
                self.input.pop();
            }
            22 => {
                let room = MAX_ASK.saturating_sub(self.input.chars().count());
                let text = clipboard(self.hwnd).unwrap_or_default();
                self.input.extend(text.chars().map(|c| if c.is_control() { ' ' } else { c }).take(room));
            }
            0xD800..=0xDBFF => {
                self.high = Some(c);
                return;
            }
            32.. if !(c == 32 && self.focus.is_some()) => {
                let pair: Vec<u16> = self.high.take().into_iter().chain([c]).collect();
                if self.input.chars().count() < MAX_ASK {
                    self.input.extend(char::decode_utf16(pair).flatten().filter(|c| !c.is_control()));
                }
            }
            _ => return,
        }
        self.dirty = true;
    }

    fn key(&mut self, k: u16, shift: bool, out: &mut Vec<Action>) {
        if k == VK_ESCAPE.0 {
            self.close();
        } else if k == VK_TAB.0 {
            let ids: Vec<usize> = self.items().iter().map(|i| i.id).filter(|i| *i != FIELD && *i != WHEEL).collect();
            let at = self.focus.and_then(|f| ids.iter().position(|i| *i == f));
            // Sonuncudan sonra yazı satırına döner.
            self.focus = match (at, shift) {
                (None, false) => ids.first().copied(),
                (None, true) => ids.last().copied(),
                (Some(i), false) => ids.get(i + 1).copied(),
                (Some(i), true) => i.checked_sub(1).map(|i| ids[i]),
            };
            self.dirty = true;
        } else if k == VK_LEFT.0 || k == VK_RIGHT.0 {
            self.turn(if k == VK_LEFT.0 { -1 } else { 1 });
        } else if let Some(id) = self.focus.filter(|_| k == VK_RETURN.0 || k == VK_SPACE.0) {
            self.press(id, out);
        } else if k == VK_RETURN.0 && !self.thinking && !self.input.trim().is_empty() {
            let text = std::mem::take(&mut self.input);
            self.thinking = true;
            self.failed = false;
            self.dirty = true;
            out.push(Action::Say(text));
        }
    }

    fn hit(&self, x: i32, y: i32) -> Option<usize> {
        let (x, y) = (x as f32 / self.dpi, y as f32 / self.dpi);
        self.items()
            .iter()
            .find(|i| x >= i.r[0] && x < i.r[0] + i.r[2] && y >= i.r[1] && y < i.r[1] + i.r[3])
            .map(|i| i.id)
    }

    fn reply_lines(&self) -> Vec<String> {
        let text = if self.thinking { "Düşünüyorum…" } else { self.reply.as_str() };
        // Yazı kalemi ölçüm için değişken ister; ölçüler için geçici kalem yeter.
        let pen = RefCell::new(Pen::new());
        let px = (14.0 * self.dpi).round() as i32;
        let width = |s: &str| pen.borrow_mut().as_mut().map_or(0, |p| p.size(s, px, 400).0);
        let mut lines = wrap(text, ((W - 2.0 * PAD - 22.0) * self.dpi) as i32, &width);
        lines.truncate(8);
        lines
    }

    /// Cevap kutusunun boyu.
    fn talk_height(&self) -> f32 {
        match self.reply_lines().len() {
            0 => 0.0,
            n => n as f32 * LINE + 34.0,
        }
    }

    fn height(&self) -> f32 {
        self.items().iter().map(|i| i.r[1] + i.r[3]).fold(0.0, f32::max) + 10.0
    }

    fn items(&self) -> Vec<Item> {
        let s = &self.state;
        let mut out = Vec::new();
        let full = W - 2.0 * PAD;
        let mut y = PEEK + 58.0 + self.talk_height();
        let mut add = |id: usize, kind: Kind, label: &str, r: [f32; 4]| {
            out.push(Item { id, kind, label: label.into(), r });
        };
        add(FIELD, Kind::Field, "", [PAD, y, full, 38.0]);
        y += 50.0;
        let toys = toys(s.nature, s.focusing);
        let w = full / 3.0;
        for (i, (id, icon, label)) in toys.into_iter().enumerate() {
            add(id, Kind::Toy(icon), label, [PAD + (i % 3) as f32 * w, y + (i / 3) as f32 * 70.0, w, 68.0]);
        }
        y += 150.0;
        let folder = if s.inside { "Klasörden çıkar" } else { "Bir klasöre sok" };
        for (id, icon, label) in [
            (window::CMD_FOLDER, &FOLDER, folder),
            (window::CMD_CARRY, &CARRY, "Bir simge taşıt"),
            (window::CMD_RESTORE, &RESTORE, "Simgeleri eski yerine koy"),
        ] {
            add(id, Kind::Row(icon), label, [PAD, y, full, 32.0]);
            y += 32.0;
        }
        y += 14.0;
        for (id, on, label) in [
            (window::CMD_QUIET, s.quiet, "Kendiliğinden konuşmasın"),
            (window::CMD_TOUCH, s.touch_icons, "Simgelere dokunabilsin"),
            (window::CMD_AUTOSTART, s.autostart, "Açılışta tepside beklesin"),
        ] {
            add(id, Kind::Switch(on), label, [PAD, y, full, 29.0]);
            y += 29.0;
        }
        y += 8.0;
        for i in 0..3u8 {
            let label = ["Küçük", "Orta", "Büyük"][usize::from(i)];
            add(window::CMD_SIZE + usize::from(i), Kind::Size(i, s.size == i), label, [
                W - PAD - (3 - i) as f32 * 38.0,
                y,
                38.0,
                36.0,
            ]);
        }
        y += 38.0;
        if s.characters.len() > 1 {
            let third = full / 3.0;
            for (i, (id, by)) in [(WHEEL_BACK, -1), (WHEEL, 0), (WHEEL_NEXT, 1)].into_iter().enumerate() {
                add(id, Kind::Wheel(by), "", [PAD + i as f32 * third, y, third, DRUM]);
            }
            y += DRUM + 2.0;
        }
        y += 8.0;
        let hide = if s.hidden { "Geri çağır" } else { "Tepsiye gizle" };
        add(window::CMD_HIDE, Kind::Text, hide, [PAD, y, 120.0, 30.0]);
        add(window::CMD_QUIT, Kind::Text, "Tamamen kapat", [W - PAD - 124.0, y, 124.0, 30.0]);
        out
    }

    fn render(&mut self) {
        self.dirty = false;
        let d = self.dpi;
        let items = self.items();
        let (w, h) = ((W * d) as i32, (self.height() * d) as i32);
        // Uzun cevap ekranın üstüne taşarsa aşağı kayar.
        let top = (self.bottom - h).max(self.area.top as i32 + 2);
        self.at.1 = top;
        let mut c = std::mem::take(&mut self.canvas);
        c.reset(0, 0, w, h);
        self.paint(&mut c, &items);
        window::present(self.hwnd, &mut self.surface, self.at.0, top, w, h, &c.px);
        self.canvas = c;
    }

    fn paint(&mut self, c: &mut Canvas, items: &[Item]) {
        let d = self.dpi;
        let px = |v: f32| (v * d).round() as i32;
        let u = px(3.0).max(2);
        let (w, h) = (c.w, c.h);
        let top = px(PEEK);

        plate(c, 0, top, w, h, u, EDGE);
        plate(c, u, top + u, w - u, h - u, u, GROUND);
        // Karakter çekmecenin arkasında durur: beline kadar görünür.
        let blink = self.tick % 24;
        let frame = if blink == 23 { 1 } else { 0 };
        if let Some((pw, ph, art)) = self.portrait.get(frame).or(self.portrait.first()) {
            let k = *pw as f32;
            // Omuz hizası çekmece kenarına gelir.
            let y = top as f32 - *ph as f32 * 0.60;
            let m = Affine::shift((px(PAD) + px(38.0)) as f32 - k * 0.5, y.round());
            c.draw(Picture { w: *pw, h: *ph, px: art }, Affine::shift(m.x.round(), m.y), 1.0, Some(top as f32));
        }
        let name = self.name.clone();
        self.pen.draw(c, &name, px(PAD), top + px(13.0), px(21.0), 600, LIGHT);
        self.pen.draw(c, &self.mood, px(PAD), top + px(36.0), px(13.0), 400, SOFT);

        let lines = self.reply_lines();
        if !lines.is_empty() {
            let y = top + px(68.0);
            let end = y + px(lines.len() as f32 * LINE + 16.0);
            let paper = if self.failed { CORAL } else { accent(self.state.nature) };
            plate(c, px(PAD), y, w - px(PAD), end, u, paper);
            // Balonun ucu yukarıda duran karaktere bakar.
            for i in 0..3 {
                rect(c, px(PAD + 26.0) + i * u, y - (3 - i) * u, px(PAD + 26.0) + (i + 1) * u + u, y, paper);
            }
            for (i, line) in lines.iter().enumerate() {
                self.pen.draw(c, line, px(PAD + 11.0), y + px(8.0 + i as f32 * LINE), px(14.0), 400, EDGE);
            }
        }
        for i in items {
            self.paint_item(c, i, u);
        }
        let y = |k: usize| items.iter().find(|i| i.id == k).map(|i| i.r[1]);
        if let Some(y) = y(window::CMD_SIZE) {
            self.pen.draw(c, "Boyu", px(PAD), px(y + 11.0), px(14.0), 400, LIGHT);
        }
        if let Some(y) = y(WHEEL) {
            self.paint_wheel(c, px(y), px(y + DRUM), u);
        }
    }

    /// Yandan görünen dönen silindir: isimler ortada büyür, kenara doğru küçülüp söner.
    fn paint_wheel(&mut self, c: &mut Canvas, y0: i32, y1: i32, u: i32) {
        let px = |v: f32| (v * self.dpi).round() as i32;
        let (x0, x1, mid) = (px(PAD), px(W - PAD), c.w / 2);
        let n = self.state.characters.len() as i32;
        let ink = accent(self.state.nature);
        let mix = |a: [u8; 3], b: [u8; 3], t: f32| {
            let t = t.clamp(0.0, 1.0);
            [0, 1, 2].map(|k| (f32::from(a[k]) + (f32::from(b[k]) - f32::from(a[k])) * t) as u8)
        };
        plate(c, x0, y0, x1, y1, u, WELL);
        // Silindirin yuvarlaklığı: kenara gittikçe koyulaşan dikey şeritler.
        let half = (x1 - x0) as f32 / 2.0;
        for k in 0..12 {
            let edge = |k: i32| (half * (k as f32 / 12.0 * 1.45).sin() / 1.45f32.sin()) as i32;
            let tone = mix(LIFT, WELL, (k as f32 / 9.0).powf(0.8));
            for (a, b) in [(mid + edge(k), mid + edge(k + 1)), (mid - edge(k + 1), mid - edge(k))] {
                rect(c, a.max(x0 + 2 * u), y0 + u, b.min(x1 - 2 * u), y1 - u, tone);
            }
        }
        let near = self.roll.round() as i32;
        let short = |i: i32| -> String { self.state.characters[i.rem_euclid(n) as usize].chars().take(12).collect() };
        // Ortadaki yuva isme göre genişler.
        let wide = self.pen.size(&short(near), px(17.0), 600).0.max(px(44.0)) / 2 + px(12.0);
        let hot = matches!(self.hover, Some(WHEEL));
        plate(c, mid - wide, y0 + px(5.0), mid + wide, y1 - px(5.0), u, if hot { mix(ink, LIGHT, 0.25) } else { ink });
        for k in -2..=2 {
            let off = (near + k) as f32 - self.roll;
            let (sin, cos) = (off * STEP).sin_cos();
            if cos < 0.3 || (off * STEP).abs() > 1.4 {
                continue;
            }
            let name = short(near + k);
            let size = px(17.0 * (0.45 + 0.55 * cos));
            let front = 1.0 - (off.abs() * 2.2).min(1.0);
            let side = if k < 0 { WHEEL_BACK } else { WHEEL_NEXT };
            let far = if self.hover == Some(side) && k.abs() == 1 { LIGHT } else { mix(WELL, LIGHT, cos * 0.95) };
            let (w, h) = self.pen.size(&name, size, if front > 0.5 { 600 } else { 400 });
            let x = mid + (px(134.0) as f32 * sin) as i32 - w / 2;
            self.pen.draw(c, &name, x, (y0 + y1 - h) / 2, size, if front > 0.5 { 600 } else { 400 }, mix(far, EDGE, front));
        }
        // Kenar okları.
        for (id, x, dir) in [(WHEEL_BACK, x0 + px(9.0), 1), (WHEEL_NEXT, x1 - px(9.0), -1)] {
            let on = self.hover == Some(id) || self.focus == Some(id);
            let t = (u * 2 / 3).max(1);
            for i in 0..4 {
                let a = x + dir * i * t;
                let (l, r) = (a.min(a + dir * t), a.max(a + dir * t));
                rect(c, l, (y0 + y1) / 2 - (i + 1) * t, r, (y0 + y1) / 2 + (i + 1) * t, if on { ink } else { SOFT });
            }
        }
    }

    fn paint_item(&mut self, c: &mut Canvas, i: &Item, u: i32) {
        let d = self.dpi;
        let px = |v: f32| (v * d).round() as i32;
        let (x0, y0) = (px(i.r[0]), px(i.r[1]));
        let (x1, y1) = (px(i.r[0] + i.r[2]), px(i.r[1] + i.r[3]));
        let hot = self.hover == Some(i.id) || self.focus == Some(i.id);
        let size = px(14.0);
        if matches!(i.kind, Kind::Wheel(_)) {
            return;
        }
        if self.focus == Some(i.id) {
            plate(c, x0 - u, y0 - u, x1 + u, y1 + u, u, accent(self.state.nature));
            plate(c, x0, y0, x1, y1, u, GROUND);
        }
        match i.kind {
            Kind::Toy(icon) => {
                if hot {
                    plate(c, x0, y0, x1, y1, u, LIFT);
                }
                // Üstüne gelince oyuncak bir piksel zıplar.
                let side = 12 * u;
                let y = y0 + px(9.0) - if hot { u } else { 0 };
                stamp(c, icon, (x0 + x1 - side) / 2, y, u);
                let small = px(12.5);
                let w = self.pen.size(&i.label, small, 400).0;
                self.pen.draw(c, &i.label, (x0 + x1 - w) / 2, y1 - px(19.0), small, 400, LIGHT);
            }
            Kind::Row(icon) => {
                if hot {
                    plate(c, x0, y0, x1, y1, u, LIFT);
                }
                let cell = (u * 2 / 3).max(1);
                stamp(c, icon, x0 + px(8.0), (y0 + y1 - 12 * cell) / 2, cell);
                self.pen.draw(c, &i.label, x0 + px(42.0), y0 + px(7.0), size, 400, LIGHT);
            }
            Kind::Switch(on) => {
                let ink = if hot { accent(self.state.nature) } else { LIGHT };
                self.pen.draw(c, &i.label, x0, y0 + px(6.0), size, 400, ink);
                let (w, h) = (11 * u, 6 * u);
                let (sx, sy) = (x1 - w, (y0 + y1 - h) / 2);
                let ink = if on { accent(self.state.nature) } else { WELL };
                rect(c, sx + u, sy, x1 - u, sy + h, ink);
                rect(c, sx, sy + u, x1, sy + h - u, ink);
                let kx = if on { x1 - 5 * u } else { sx + u };
                rect(c, kx, sy + u, kx + 4 * u, sy + h - u, if on { EDGE } else { SOFT });
            }
            Kind::Size(n, on) => {
                // Büyüdükçe büyüyen figür.
                let k = px([13.0, 18.0, 23.0][usize::from(n)]);
                let (cx, base) = ((x0 + x1) / 2, y1 - px(6.0));
                let ink = if on { accent(self.state.nature) } else if hot { LIGHT } else { SOFT };
                // Yuvarlak baş, geniş omuz.
                let (e, neck) = ((k / 8).max(1), base - k * 9 / 20);
                rect(c, cx - k / 4 + e, base - k, cx + k / 4 - e, neck - e, ink);
                rect(c, cx - k / 4, base - k + e, cx + k / 4, neck - 2 * e, ink);
                rect(c, cx - k * 2 / 5 + e, neck, cx + k * 2 / 5 - e, base, ink);
                rect(c, cx - k * 2 / 5, neck + e, cx + k * 2 / 5, base, ink);
                if on {
                    rect(c, cx - px(9.0), y1 - px(3.0), cx + px(9.0), y1 - px(3.0) + (u * 2 / 3).max(1), accent(self.state.nature));
                }
            }
            Kind::Wheel(_) => {}
            Kind::Text => {
                let quit = i.id == window::CMD_QUIT;
                let ink = match (hot, quit) {
                    (true, true) => CORAL,
                    (true, false) => accent(self.state.nature),
                    _ => SOFT,
                };
                let w = self.pen.size(&i.label, size, 400).0;
                let x = if quit { x1 - w } else { x0 };
                self.pen.draw(c, &i.label, x, y0 + px(6.0), size, 400, ink);
            }
            Kind::Field => {
                plate(c, x0, y0, x1, y1, u, WELL);
                let (left, room) = (x0 + px(12.0), i.r[2] - 26.0);
                let ty = y0 + px(10.0);
                let mut end = left;
                if self.input.is_empty() {
                    let hint = format!("{} ile konuş", self.name);
                    self.pen.draw(c, &hint, left + u, ty, size, 400, SOFT);
                } else {
                    // Sığmayınca yazının sonu görünür.
                    let mut text = self.input.as_str();
                    while self.pen.size(text, size, 400).0 > px(room) {
                        let mut chars = text.chars();
                        chars.next();
                        text = chars.as_str();
                    }
                    let text = text.to_string();
                    self.pen.draw(c, &text, left, ty, size, 400, LIGHT);
                    end += self.pen.size(&text, size, 400).0;
                }
                if self.focus.is_none() && self.tick % 4 < 2 {
                    rect(c, end, ty, end + (u * 2 / 3).max(1), ty + px(17.0), accent(self.state.nature));
                }
            }
        }
    }
}

impl Drop for Panel {
    fn drop(&mut self) {
        self.surface = None;
        unsafe {
            SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
            let _ = DestroyWindow(self.hwnd);
            drop(Box::from_raw(self.shared));
        }
    }
}

type Toy = (usize, &'static Icon, &'static str);

/// Her huyun kendi altı düğmesi.
fn toys(n: Nature, busy: bool) -> [Toy; 6] {
    let come: Toy = (window::CMD_COME, &COME, "Yanıma gel");
    let nap: Toy = (window::CMD_NAP, &MOON, "Uyut, uyandır");
    match n {
        Nature::Plain => [
            (window::CMD_BALL, &BALL, "Top oyna"),
            (window::CMD_SEEK, &SEEK, "Saklambaç"),
            (window::CMD_GAME, &CHASE, "Kovalamaca"),
            come,
            (window::CMD_TREAT, &COOKIE, "Kurabiye ver"),
            nap,
        ],
        Nature::Curious => [
            (window::CMD_TELL, &SCISSORS, "Kombin öner"),
            (window::CMD_DOLL, &PLUSH, "Bebeğini çağır"),
            (window::CMD_GAME, &CHASE, "Kovalamaca"),
            come,
            (window::CMD_BALL, &BALL, "Top oyna"),
            nap,
        ],
        Nature::Stern => [
            (window::CMD_FOCUS, &GLASS, if busy { "Odağı bitir" } else { "Odak, 25 dk" }),
            (window::CMD_DRILL, &TARGET, "Antrenman"),
            (window::CMD_TELL, &BUBBLE, "Öğüt iste"),
            come,
            (window::CMD_BALL, &BALL, "Refleks topu"),
            nap,
        ],
        Nature::Graceful => [
            (window::CMD_FOCUS, &TEA, if busy { "Çayı bitir" } else { "Çay, 5 dk" }),
            (window::CMD_DANCE, &NOTE, "Dans et"),
            (window::CMD_TELL, &SCROLL, "Bir dize söyle"),
            come,
            (window::CMD_SEEK, &SEEK, "Saklambaç"),
            nap,
        ],
        Nature::Cheerful => [
            (window::CMD_DANCE, &NOTE, "Dans et"),
            (window::CMD_TELL, &BUBBLE, "Moral ver"),
            (window::CMD_SEEK, &SEEK, "Saklambaç"),
            come,
            (window::CMD_TREAT, &COOKIE, "Kurabiye ver"),
            nap,
        ],
        Nature::Drowsy => [
            (window::CMD_FOCUS, &GLASS, if busy { "Dersi bitir" } else { "Ders, 40 dk" }),
            (window::CMD_DOLL, &CHART, "Haritasını aç"),
            (window::CMD_TELL, &STAR, "Yıldız yorumu"),
            come,
            (window::CMD_TREAT, &COOKIE, "Kurabiye ver"),
            nap,
        ],
    }
}

/// Karakterin vurgu rengi.
fn accent(n: Nature) -> [u8; 3] {
    match n {
        Nature::Stern => [190, 168, 255],
        Nature::Graceful => [156, 220, 255],
        Nature::Cheerful => [255, 150, 128],
        Nature::Drowsy => [140, 176, 255],
        _ => BUTTER,
    }
}

fn rect(c: &mut Canvas, x0: i32, y0: i32, x1: i32, y1: i32, rgb: [u8; 3]) {
    let (x0, x1) = (x0.clamp(0, c.w), x1.clamp(0, c.w));
    for y in y0.max(0)..y1.min(c.h) {
        for x in x0..x1 {
            let i = ((y * c.w + x) * 4) as usize;
            c.px[i..i + 4].copy_from_slice(&[rgb[2], rgb[1], rgb[0], 255]);
        }
    }
}

/// Köşeleri merdiven gibi kırık levha; `u`: basamak.
fn plate(c: &mut Canvas, x0: i32, y0: i32, x1: i32, y1: i32, u: i32, rgb: [u8; 3]) {
    if x1 - x0 <= 4 * u || y1 - y0 <= 4 * u {
        rect(c, x0, y0, x1, y1, rgb);
        return;
    }
    rect(c, x0 + 2 * u, y0, x1 - 2 * u, y0 + u, rgb);
    rect(c, x0 + u, y0 + u, x1 - u, y0 + 2 * u, rgb);
    rect(c, x0, y0 + 2 * u, x1, y1 - 2 * u, rgb);
    rect(c, x0 + u, y1 - 2 * u, x1 - u, y1 - u, rgb);
    rect(c, x0 + 2 * u, y1 - u, x1 - 2 * u, y1, rgb);
}

fn stamp(c: &mut Canvas, icon: &Icon, x: i32, y: i32, u: i32) {
    for (row, line) in icon.iter().enumerate() {
        for (col, ch) in line.bytes().enumerate() {
            let rgb = match ch {
                b'y' => BUTTER,
                b'c' => CORAL,
                b'w' => LIGHT,
                b'd' => EDGE,
                b't' => SOFT,
                _ => continue,
            };
            let (px, py) = (x + col as i32 * u, y + row as i32 * u);
            rect(c, px, py, px + u, py + u, rgb);
        }
    }
}

fn clipboard(hwnd: HWND) -> Option<String> {
    const CF_UNICODETEXT: u32 = 13;
    unsafe {
        OpenClipboard(Some(hwnd)).ok()?;
        let text = GetClipboardData(CF_UNICODETEXT).ok().and_then(|h| {
            let mem = HGLOBAL(h.0);
            let p = GlobalLock(mem) as *const u16;
            if p.is_null() {
                return None;
            }
            // Pano metni sıfırla biter; yine de sınırlı okunur.
            let len = (0..MAX_ASK * 2).take_while(|i| *p.add(*i) != 0).count();
            let text = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
            let _ = GlobalUnlock(mem);
            Some(text)
        });
        let _ = CloseClipboard();
        text
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        let shared = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Shared;
        let Some(shared) = shared.as_ref() else {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        };
        let point = || (i32::from(lparam.0 as u16 as i16), i32::from((lparam.0 >> 16) as u16 as i16));
        let raw = match msg {
            WM_MOUSEMOVE => {
                let (x, y) = point();
                Raw::Move(x, y)
            }
            WM_LBUTTONDOWN => {
                let (x, y) = point();
                Raw::Down(x, y)
            }
            WM_NCMOUSEMOVE => Raw::Leave,
            WM_MOUSEWHEEL => Raw::Wheel(i32::from((wparam.0 >> 16) as u16 as i16)),
            WM_CHAR => Raw::Char(wparam.0 as u16),
            WM_KEYDOWN => Raw::Key(wparam.0 as u16, GetKeyState(i32::from(VK_SHIFT.0)) < 0),
            WM_ACTIVATE if wparam.0 as u16 == 0 => Raw::Blur,
            WM_CLOSE => Raw::Key(VK_ESCAPE.0, false),
            _ => return DefWindowProcW(hwnd, msg, wparam, lparam),
        };
        if let Ok(mut list) = shared.raw.try_borrow_mut() {
            list.push(raw);
        }
        LRESULT(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> MenuState {
        MenuState {
            quiet: true,
            hidden: false,
            size: 2,
            autostart: false,
            characters: vec!["Bir".into(), "İkinci".into()],
            character: 1,
            touch_icons: true,
            nature: Nature::Plain,
            focusing: false,
            inside: false,
        }
    }

    #[test]
    fn every_command_is_reachable_and_nothing_overlaps() {
        let p = Panel::new(state()).unwrap();
        let items = p.items();
        for i in &items {
            assert!(i.id >= FIELD || window::command(i.id).is_some(), "{}", i.label);
            assert!(i.r[0] >= PAD - 0.1 && i.r[0] + i.r[2] <= W - PAD + 0.1, "{}", i.label);
        }
        for (n, a) in items.iter().enumerate() {
            for b in &items[n + 1..] {
                let apart = a.r[0] + a.r[2] <= b.r[0] + 0.1
                    || b.r[0] + b.r[2] <= a.r[0] + 0.1
                    || a.r[1] + a.r[3] <= b.r[1] + 0.1
                    || b.r[1] + b.r[3] <= a.r[1] + 0.1;
                assert!(apart, "{} / {}", a.label, b.label);
            }
        }
        assert_eq!(items.len(), 1 + 6 + 3 + 3 + 3 + 3 + 2);
        // Her huyun düğmeleri çalışır ve hepsinde gel ile uyut bulunur.
        for n in [Nature::Plain, Nature::Curious, Nature::Stern, Nature::Graceful, Nature::Cheerful, Nature::Drowsy] {
            for busy in [false, true] {
                let t = toys(n, busy);
                assert!(t.iter().all(|t| window::command(t.0).is_some() && t.2.chars().count() <= 14));
                assert!(t.iter().all(|t| t.1.iter().all(|row| row.len() == 12)));
                let ids: std::collections::HashSet<usize> = t.iter().map(|t| t.0).collect();
                assert!(ids.len() == 6 && ids.contains(&window::CMD_COME) && ids.contains(&window::CMD_NAP));
            }
        }
    }

    #[test]
    fn typing_sends_once_and_keyboard_walks_the_buttons() {
        let mut p = Panel::new(state()).unwrap();
        p.open = true;
        let mut out = Vec::new();
        for c in "Selam ğ😀".encode_utf16() {
            p.typed(c);
        }
        assert_eq!(p.input, "Selam ğ😀");
        p.typed(8);
        p.key(VK_RETURN.0, false, &mut out);
        assert!(matches!(&out[..], [Action::Say(t)] if t == "Selam ğ"));
        // Cevap beklerken ikinci soru gitmez.
        p.typed(65);
        p.key(VK_RETURN.0, false, &mut out);
        assert_eq!(out.len(), 1);
        p.answer("Merhaba", false);
        p.key(VK_TAB.0, false, &mut out);
        assert_eq!(p.focus, Some(window::CMD_BALL));
        p.key(VK_RETURN.0, false, &mut out);
        assert!(matches!(out[1], Action::Command(window::CMD_BALL)) && !p.open);
    }

    #[test]
    fn wheel_goes_round_and_picks_once_it_stops() {
        let four = || MenuState {
            characters: ["A", "B", "C", "D"].map(String::from).to_vec(),
            character: 0,
            ..state()
        };
        let mut p = Panel::new(four()).unwrap();
        p.open = true;
        let mut out = Vec::new();
        let run = |p: &mut Panel, out: &mut Vec<Action>, n: usize| {
            for _ in 0..n {
                p.rolled = Instant::now() - Duration::from_millis(16);
                p.spin(out);
            }
        };
        // Baştan geriye dönünce sona gelir.
        p.press(WHEEL_BACK, &mut out);
        run(&mut p, &mut out, 200);
        assert!(p.open && out.is_empty() && !p.rolling());
        p.turned = Some(Instant::now() - CHOOSE);
        run(&mut p, &mut out, 5);
        assert!(matches!(out[..], [Action::Command(c)] if c == window::CMD_CHARACTER + 3));
        // Dışarıdan değişince en kısa yoldan oraya döner, yeniden seçmez.
        p.set_state(four());
        assert_eq!(p.aim, 0);
        run(&mut p, &mut out, 200);
        assert!(out.len() == 1 && p.roll == 0.0);
        // Tam tur atınca aynı karakter yeniden yüklenmez.
        p.turn(4);
        run(&mut p, &mut out, 300);
        p.turned = Some(Instant::now() - CHOOSE);
        run(&mut p, &mut out, 2);
        assert_eq!(out.len(), 1);
    }

    /// Gözle bakmak için: ORNEK_KLASOR=klasör cargo test --lib ornek_panel -- --ignored
    #[test]
    #[ignore]
    fn ornek_panel() {
        let dir = std::env::var("ORNEK_KLASOR").unwrap();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("karakter");
        let mut sheet = crate::sprite::Sheet::load(&root.join("chiori")).unwrap();
        let mut p = Panel::new(state()).unwrap();
        p.dpi = 1.25;
        let (w, h, art) = sheet.frame(crate::types::Anim::Idle, 0, Panel::portrait_scale(1.25));
        p.set_character("Chiori", vec![(w, h, art.to_vec())]);
        p.mood = "Etrafa bakınıyor".into();
        p.state.characters = ["Chiori", "Nilou", "Skirk"].map(String::from).to_vec();
        for (n, reply) in [(0, ""), (1, "Tırmandım bile! Yukarıdan bakınca klasörlerin çok dağınık duruyor, birini taşımamı ister misin?")] {
            p.reply = reply.into();
            if n == 1 {
                p.input = "Bana bir şey anlat".into();
                p.hover = Some(window::CMD_SEEK);
                p.roll += 0.4;
            }
            let items = p.items();
            let mut c = Canvas::default();
            c.reset(0, 0, (W * p.dpi) as i32, (p.height() * p.dpi) as i32);
            p.paint(&mut c, &items);
            let img = image::RgbaImage::from_fn(c.w as u32, c.h as u32, |x, y| {
                let s = &c.px[((y as i32 * c.w + x as i32) * 4) as usize..][..4];
                let bg = [150u32, 185, 215];
                let f = |k: usize| (u32::from(s[2 - k]) + bg[k] * (255 - u32::from(s[3])) / 255).min(255) as u8;
                image::Rgba([f(0), f(1), f(2), 255])
            });
            img.save(format!("{dir}/panel{n}.png")).unwrap();
        }
    }
}
