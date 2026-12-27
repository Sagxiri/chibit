//! Karakterin katmanlı penceresi, fare etkileşimi, menü ve tepsi simgesi.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateBitmap, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GdiFlush,
    HBITMAP, HDC, HGDIOBJ, SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, GetCapture, ReleaseCapture, SetCapture, VK_LBUTTON};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyWindow, FindWindowW, HICON, ICONINFO,
    PostMessageW,
    DispatchMessageW, GWLP_USERDATA, GetCursorPos, GetMessagePos,
    GetMessageTime, GetWindowLongPtrW, HWND_BOTTOM, HWND_TOPMOST, IDC_ARROW, IDC_HAND, IDI_APPLICATION,
    LoadCursorW, LoadIconW, MA_NOACTIVATE, 
    MSG, PM_REMOVE, PeekMessageW, RegisterClassExW,
    RegisterWindowMessageW, SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, 
    TranslateMessage, ULW_ALPHA, UpdateLayeredWindow, WM_APP,
    WM_CAPTURECHANGED, WM_CLOSE, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE,
    WM_MOUSEMOVE, WM_QUIT, WM_RBUTTONUP, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP, WindowFromPoint,
};
use windows::core::{PCWSTR, w};

use crate::types::{Input, Nature, Reaction, Trick};

pub enum UiEvent {
    Input(Input),
    DragTo { x: i32, y: i32 },
    Menu(MenuCmd),
    /// Sağ tıklandı. `true`: tepsi simgesinden.
    OpenPanel(bool),
    /// Tepsi simgesine sol tıklandı.
    Tray,
    /// Program ikinci kez açıldı: çalışan kopya kendini gösterir.
    Show,
}

pub enum MenuCmd {
    ToggleQuiet,
    ToggleHidden,
    SetSize(u8),
    /// `MenuState::characters` içindeki sıra.
    SetCharacter(usize),
    ToggleAutostart,
    SayNow,
    /// Karaktere doğrudan iletilen istek.
    Do(Input),
    /// Bir klasöre gir; içerideyse çık.
    Folder,
    CarryIcon,
    RestoreIcons,
    ToggleTouch,
    /// Odak veya çay seansını başlat ya da bitir.
    Focus,
    /// Kombin, dize veya öğüt söylet.
    Tell,
    Quit,
}

pub struct MenuState {
    pub quiet: bool,
    pub hidden: bool,
    /// 0 küçük, 1 orta, 2 büyük
    pub size: u8,
    pub autostart: bool,
    pub characters: Vec<String>,
    pub character: usize,
    pub touch_icons: bool,
    /// Oyuncak düğmeleri ve vurgu rengi buna göre değişir.
    pub nature: Nature,
    pub focusing: bool,
    /// Şu an bir klasörün içinde.
    pub inside: bool,
}

const CLASS: PCWSTR = w!("MasaustuKarakterV2Pencere");
const WM_TRAY: u32 = WM_APP + 1;
/// Menü komutunu menüyü açmadan verir (deneme betikleri için); wparam: komut numarası.
const WM_COMMAND_ID: u32 = WM_APP + 2;
const TRAY_ID: u32 = 1;
/// Bundan fazla hareket sürükleme sayılır (piksel).
const DRAG_THRESHOLD: i32 = 4;
const VELOCITY_WINDOW_MS: u32 = 80;
const MAX_SPEED: f32 = 6000.0;

/// Paneli açar (deneme için).
const CMD_PANEL: usize = 30;
const CMD_SHOW: usize = 31;
const CMD_SAY: usize = 1;
pub const CMD_QUIET: usize = 2;
pub const CMD_HIDE: usize = 3;
pub const CMD_AUTOSTART: usize = 4;
pub const CMD_QUIT: usize = 5;
pub const CMD_COME: usize = 6;
pub const CMD_GAME: usize = 7;
pub const CMD_TREAT: usize = 8;
pub const CMD_NAP: usize = 9;
pub const CMD_FOLDER: usize = 20;
pub const CMD_CARRY: usize = 21;
pub const CMD_RESTORE: usize = 22;
pub const CMD_TOUCH: usize = 23;
pub const CMD_BALL: usize = 24;
pub const CMD_SEEK: usize = 25;
pub const CMD_FOCUS: usize = 26;
pub const CMD_TELL: usize = 27;
pub const CMD_DANCE: usize = 28;
pub const CMD_DRILL: usize = 29;
pub const CMD_DOLL: usize = 32;
pub const CMD_SIZE: usize = 10;
pub const CMD_CHARACTER: usize = 100;
const MAX_CHARACTERS: usize = 50;

#[derive(Clone, Copy, Debug)]
struct Sample {
    t: u32,
    x: i32,
    y: i32,
}

struct Press {
    start: (i32, i32),
    dragging: bool,
    samples: VecDeque<Sample>,
}

/// Okşama algısı: kısa sürede en az üç yön değişimi.
struct Hover {
    x: i32,
    t: u32,
    dir: i32,
    turns: u32,
}

const STROKE_STEP: i32 = 8;
const STROKE_PAUSE_MS: u32 = 700;
const STROKE_TURNS: u32 = 3;

/// Pencere yordamıyla paylaşılan durum.
#[derive(Default)]
struct Shared {
    events: Vec<UiEvent>,
    press: Option<Press>,
    hover: Option<Hover>,
}

struct State {
    taskbar_created: u32,
    /// Karakterin yüzü; boşsa sistemin sıradan simgesi.
    icon: Cell<HICON>,
    /// Simgenin üstüne gelince çıkan yazı.
    tip: RefCell<String>,
    shared: RefCell<Shared>,
}

/// Yalnız boyut değişince yeniden oluşturulan çizim yüzeyi.
pub(crate) struct Surface {
    pub(crate) dc: HDC,
    bitmap: HBITMAP,
    previous: HGDIOBJ,
    pub(crate) bits: *mut u8,
    w: i32,
    h: i32,
}

pub struct PetWindow {
    hwnd: HWND,
    state: *mut State,
    surface: Option<Surface>,
    visible: bool,
    shown: bool,
    last_raise: Instant,
}

impl PetWindow {
    pub fn new() -> Result<Self, String> {
        unsafe {
            // Daha önce ayarlandıysa hata döner; sorun değil.
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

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
            // İkinci kayıt başarısız olur; asıl hata CreateWindowExW'de görünür.
            RegisterClassExW(&class);

            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                CLASS,
                w!("Masaüstü karakteri"),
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
            .map_err(|e| format!("Pencere oluşturulamadı: {e}"))?;

            let state = Box::into_raw(Box::new(State {
                taskbar_created: RegisterWindowMessageW(w!("TaskbarCreated")),
                icon: Cell::new(HICON::default()),
                tip: RefCell::new("Masaüstü karakteri".into()),
                shared: RefCell::new(Shared::default()),
            }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state as isize);
            // Gezgin henüz hazır değilse TaskbarCreated gelince eklenir.
            add_tray(hwnd, HICON::default(), "Masaüstü karakteri");

            Ok(PetWindow {
                hwnd,
                state,
                surface: None,
                visible: true,
                shown: false,
                last_raise: Instant::now(),
            })
        }
    }

    pub fn draw(&mut self, left: i32, top: i32, w: i32, h: i32, bgra: &[u8]) {
        let updated = present(self.hwnd, &mut self.surface, left, top, w, h, bgra);
        if updated && self.visible && !self.shown {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
            self.shown = true;
        }
    }

    /// Tepsi simgesini ve üstüne gelince çıkan yazıyı değiştirir; `px`: `side` x `side`, düz alfalı BGRA.
    pub fn set_icon(&mut self, side: i32, px: &[u8], tip: &str) {
        let Some(icon) = make_icon(side, px) else { return };
        // SAFETY: state, Drop'a kadar geçerli.
        let state = unsafe { &*self.state };
        let old = state.icon.replace(icon);
        state.tip.replace(tip.into());
        let data = tray_data(self.hwnd, icon, tip);
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
            if !old.is_invalid() {
                let _ = DestroyIcon(old);
            }
        }
    }

    pub fn set_visible(&mut self, v: bool) {
        if v == self.visible {
            return;
        }
        self.visible = v;
        unsafe {
            if v {
                // Henüz çizilmediyse ilk draw gösterir.
                if self.surface.is_some() {
                    let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                    self.shown = true;
                }
            } else {
                if GetCapture() == self.hwnd {
                    let _ = ReleaseCapture();
                }
                let _ = ShowWindow(self.hwnd, SW_HIDE);
                self.shown = false;
            }
        }
    }

    /// Bekleyen Windows iletilerini işler, olayları döndürür.
    pub fn poll(&mut self) -> Vec<UiEvent> {
        let mut quit = false;
        unsafe {
            let mut msg = MSG::default();
            // Sürekli ileti gelirse döngü sonsuza kadar sürmesin.
            for _ in 0..1000 {
                if !PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    break;
                }
                if msg.message == WM_QUIT {
                    quit = true;
                    continue;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            // Başka "hep üstte" pencereler öne geçebilir.
            if self.shown && self.last_raise.elapsed() > Duration::from_secs(2) {
                self.last_raise = Instant::now();
                let _ = SetWindowPos(
                    self.hwnd,
                    Some(HWND_TOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
        // SAFETY: state, Drop'a kadar geçerli; borç hemen bırakılır.
        let state = unsafe { &*self.state };
        let mut events = std::mem::take(&mut state.shared.borrow_mut().events);
        if quit {
            events.push(UiEvent::Menu(MenuCmd::Quit));
        }
        events
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

}

/// Tuvali katmanlı pencereye basar.
pub(crate) fn present(hwnd: HWND, surface: &mut Option<Surface>, left: i32, top: i32, w: i32, h: i32, bgra: &[u8]) -> bool {
    if w <= 0 || h <= 0 || w > 8192 || h > 8192 {
        return false;
    }
    let len = w as usize * h as usize * 4;
    if bgra.len() < len {
        return false;
    }
    if surface.as_ref().is_none_or(|s| (s.w, s.h) != (w, h)) {
        *surface = None;
        *surface = Surface::new(w, h);
    }
    let Some(s) = surface else { return false };
    let position = POINT { x: left, y: top };
    let size = SIZE { cx: w, cy: h };
    let origin = POINT::default();
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    unsafe {
        let _ = GdiFlush();
        std::ptr::copy_nonoverlapping(bgra.as_ptr(), s.bits, len);
        UpdateLayeredWindow(
            hwnd,
            None,
            Some(&position),
            Some(&size),
            Some(s.dc),
            Some(&origin),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        )
        .is_ok()
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Layer {
    /// Her şeyin üstünde; tıklama altına geçer.
    Above,
    /// Her şeyin üstünde; fareyle tutulabilir.
    Touchable,
    /// Bütün pencerelerin altında, masaüstünün hemen üstünde.
    Desktop,
}

/// Karakterden ayrı çizilen tek resim: taşınan simge, top, hücre örtüsü.
pub struct Overlay {
    hwnd: HWND,
    surface: Option<Surface>,
    layer: Layer,
    shown: bool,
}

const LAYER_CLASS: PCWSTR = w!("MasaustuKarakterV2Katman");

unsafe extern "system" fn layer_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_MOUSEACTIVATE {
        return LRESULT(MA_NOACTIVATE as isize);
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

impl Overlay {
    pub fn new(layer: Layer) -> Result<Self, String> {
        unsafe {
            let module = GetModuleHandleW(None).map_err(|e| format!("Modül alınamadı: {e}"))?;
            let instance = HINSTANCE(module.0);
            let class = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(layer_proc),
                hInstance: instance,
                hCursor: LoadCursorW(None, IDC_HAND).unwrap_or_default(),
                lpszClassName: LAYER_CLASS,
                ..Default::default()
            };
            RegisterClassExW(&class);
            let mut ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            if layer != Layer::Touchable {
                ex |= WS_EX_TRANSPARENT;
            }
            if layer != Layer::Desktop {
                ex |= WS_EX_TOPMOST;
            }
            let hwnd = CreateWindowExW(ex, LAYER_CLASS, w!(""), WS_POPUP, 0, 0, 1, 1, None, None, Some(instance), None)
                .map_err(|e| format!("Pencere oluşturulamadı: {e}"))?;
            Ok(Overlay { hwnd, surface: None, layer, shown: false })
        }
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    pub fn draw(&mut self, left: i32, top: i32, w: i32, h: i32, bgra: &[u8]) {
        if present(self.hwnd, &mut self.surface, left, top, w, h, bgra) && !self.shown {
            self.shown = true;
            let after = if self.layer == Layer::Desktop { HWND_BOTTOM } else { HWND_TOPMOST };
            unsafe {
                let _ = SetWindowPos(
                    self.hwnd,
                    Some(after),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
        }
    }

    pub fn hide(&mut self) {
        if self.shown {
            self.shown = false;
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
        }
    }

    /// İmleç bu resmin dolu pikselinin üstünde mi.
    pub fn under_cursor(&self) -> bool {
        let mut at = POINT::default();
        unsafe { self.shown && GetCursorPos(&mut at).is_ok() && WindowFromPoint(at) == self.hwnd }
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        self.surface = None;
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

/// Sol fare tuşu şu an basılı mı.
pub fn left_button() -> bool {
    unsafe { GetAsyncKeyState(i32::from(VK_LBUTTON.0)) < 0 }
}

pub fn cursor() -> (f32, f32) {
    let mut at = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut at);
    }
    (at.x as f32, at.y as f32)
}

/// Menü satırının karşılığı.
pub fn command(id: usize) -> Option<MenuCmd> {
    match id {
        CMD_SAY => Some(MenuCmd::SayNow),
        CMD_COME => Some(MenuCmd::Do(Input::Come)),
        CMD_GAME => Some(MenuCmd::Do(Input::Game)),
        CMD_BALL => Some(MenuCmd::Do(Input::Ball)),
        CMD_SEEK => Some(MenuCmd::Do(Input::Seek)),
        CMD_TREAT => Some(MenuCmd::Do(Input::React(Reaction::Treat))),
        CMD_NAP => Some(MenuCmd::Do(Input::Nap)),
        CMD_FOLDER => Some(MenuCmd::Folder),
        CMD_CARRY => Some(MenuCmd::CarryIcon),
        CMD_RESTORE => Some(MenuCmd::RestoreIcons),
        CMD_TOUCH => Some(MenuCmd::ToggleTouch),
        CMD_FOCUS => Some(MenuCmd::Focus),
        CMD_TELL => Some(MenuCmd::Tell),
        CMD_DANCE => Some(MenuCmd::Do(Input::Show(Trick::Dance))),
        CMD_DRILL => Some(MenuCmd::Do(Input::Show(Trick::Drill))),
        CMD_DOLL => Some(MenuCmd::Do(Input::Show(Trick::Doll))),
        CMD_QUIET => Some(MenuCmd::ToggleQuiet),
        CMD_HIDE => Some(MenuCmd::ToggleHidden),
        CMD_AUTOSTART => Some(MenuCmd::ToggleAutostart),
        CMD_QUIT => Some(MenuCmd::Quit),
        i if (CMD_SIZE..CMD_SIZE + 3).contains(&i) => {
            Some(MenuCmd::SetSize((i - CMD_SIZE) as u8))
        }
        i if (CMD_CHARACTER..CMD_CHARACTER + MAX_CHARACTERS).contains(&i) => {
            Some(MenuCmd::SetCharacter(i - CMD_CHARACTER))
        }
        _ => None,
    }
}

impl Drop for PetWindow {
    fn drop(&mut self) {
        self.surface = None;
        unsafe {
            let icon = (*self.state).icon.get();
            let data = tray_data(self.hwnd, icon, "");
            let _ = Shell_NotifyIconW(NIM_DELETE, &data);
            if !icon.is_invalid() {
                let _ = DestroyIcon(icon);
            }
            if GetCapture() == self.hwnd {
                let _ = ReleaseCapture();
            }
            SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
            let _ = DestroyWindow(self.hwnd);
            drop(Box::from_raw(self.state));
        }
    }
}

impl Surface {
    pub(crate) fn new(w: i32, h: i32) -> Option<Self> {
        unsafe {
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                return None;
            }
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h, // üstten alta
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            let Ok(bitmap) = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0)
            else {
                let _ = DeleteDC(dc);
                return None;
            };
            let previous = SelectObject(dc, bitmap.into());
            Some(Surface {
                dc,
                bitmap,
                previous,
                bits: bits.cast(),
                w,
                h,
            })
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.previous);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

/// Açık duran kopyaya kendini göstermesini söyler.
pub fn show_running() {
    unsafe {
        if let Ok(hwnd) = FindWindowW(CLASS, None) {
            let _ = PostMessageW(Some(hwnd), WM_COMMAND_ID, WPARAM(CMD_SHOW), LPARAM(0));
        }
    }
}

fn make_icon(side: i32, px: &[u8]) -> Option<HICON> {
    if side <= 0 || px.len() != (side * side * 4) as usize {
        return None;
    }
    let color = Surface::new(side, side)?;
    unsafe {
        // Yüzey yeni açıldı ve boyu px ile aynı.
        std::ptr::copy_nonoverlapping(px.as_ptr(), color.bits, px.len());
        let _ = GdiFlush();
        // Alfa kanalı varken maske kullanılmaz ama verilmesi gerekir; satırlar 16 bite tamamlanır.
        let zeros = vec![0u8; ((side + 15) / 16 * 2 * side) as usize];
        let mask = CreateBitmap(side, side, 1, 1, Some(zeros.as_ptr().cast()));
        // Seçili bitmap simgeye çevrilemez.
        SelectObject(color.dc, color.previous);
        let info = ICONINFO { fIcon: true.into(), hbmMask: mask, hbmColor: color.bitmap, ..Default::default() };
        let icon = CreateIconIndirect(&info).ok();
        let _ = DeleteObject(mask.into());
        icon
    }
}

fn tray_data(hwnd: HWND, icon: HICON, tip: &str) -> NOTIFYICONDATAW {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ID,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: WM_TRAY,
        // Sistem simgesi paylaşılır, yok edilmez.
        hIcon: if icon.is_invalid() { unsafe { LoadIconW(None, IDI_APPLICATION) }.unwrap_or_default() } else { icon },
        ..Default::default()
    };
    let last = data.szTip.len() - 1;
    data.szTip[..last]
        .iter_mut()
        .zip(tip.encode_utf16())
        .for_each(|(d, c)| *d = c);
    data
}

fn add_tray(hwnd: HWND, icon: HICON, tip: &str) {
    let data = tray_data(hwnd, icon, tip);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_ADD, &data);
    }
}

/// Son ~80 ms'deki hareketten hız (piksel/saniye). `samples` zamana göre sıralı.
fn release_velocity(samples: &VecDeque<Sample>, up: Sample) -> (f32, f32) {
    let age = |s: &Sample| up.t.wrapping_sub(s.t);
    let Some(first) = samples.front() else {
        return (0.0, 0.0);
    };
    // Pencerenin başındaki konum: 80 ms öncesindeki son örnek.
    let before = samples.iter().rev().find(|s| age(s) >= VELOCITY_WINDOW_MS);
    let (mut x, mut y) = (first.x as f32, first.y as f32);
    let mut dt = age(first).min(VELOCITY_WINDOW_MS);
    if let Some(b) = before {
        (x, y) = (b.x as f32, b.y as f32);
        dt = VELOCITY_WINDOW_MS;
        let after = samples.iter().find(|s| age(s) < VELOCITY_WINDOW_MS);
        // Aradaki boşluk kısaysa doğrusal ara değer; uzunsa fare duruyordu.
        if let Some(a) = after {
            let gap = a.t.wrapping_sub(b.t);
            if gap > 0 && gap <= 40 {
                let k = (age(b) - VELOCITY_WINDOW_MS) as f32 / gap as f32;
                x += (a.x - b.x) as f32 * k;
                y += (a.y - b.y) as f32 * k;
            }
        }
    }
    let secs = dt.max(8) as f32 / 1000.0;
    let speed = |d: f32| (d / secs).clamp(-MAX_SPEED, MAX_SPEED);
    (speed(up.x as f32 - x), speed(up.y as f32 - y))
}

fn message_sample() -> Sample {
    let (pos, time) = unsafe { (GetMessagePos(), GetMessageTime()) };
    Sample {
        t: time as u32,
        x: i32::from(pos as u16 as i16),
        y: i32::from((pos >> 16) as u16 as i16),
    }
}

impl Shared {
    fn button_down(&mut self, at: Sample) {
        self.hover = None;
        self.press = Some(Press {
            start: (at.x, at.y),
            dragging: false,
            samples: VecDeque::from([at]),
        });
    }

    fn mouse_move(&mut self, at: Sample) {
        let Some(p) = &mut self.press else {
            self.hover_move(at);
            return;
        };
        if !p.dragging {
            let moved = (at.x - p.start.0).abs().max((at.y - p.start.1).abs());
            if moved <= DRAG_THRESHOLD {
                return;
            }
            p.dragging = true;
            self.events.push(UiEvent::Input(Input::Grab));
        }
        p.samples.push_back(at);
        // Pencere başını hesaplamak için eski bir örnek kalmalı.
        while p.samples.len() > 2 && at.t.wrapping_sub(p.samples[1].t) >= VELOCITY_WINDOW_MS {
            p.samples.pop_front();
        }
        self.events.push(UiEvent::DragTo { x: at.x, y: at.y });
    }

    fn hover_move(&mut self, at: Sample) {
        let fresh = Hover { x: at.x, t: at.t, dir: 0, turns: 0 };
        let h = match &mut self.hover {
            Some(h) if at.t.wrapping_sub(h.t) <= STROKE_PAUSE_MS => h,
            _ => {
                self.hover = Some(fresh);
                return;
            }
        };
        let dx = at.x - h.x;
        if dx.abs() < STROKE_STEP {
            return;
        }
        let turned = h.dir != 0 && dx.signum() != h.dir;
        h.dir = dx.signum();
        h.x = at.x;
        h.t = at.t;
        if turned {
            h.turns += 1;
            if h.turns >= STROKE_TURNS {
                self.events.push(UiEvent::Input(Input::Stroke));
            }
        }
    }

    fn button_up(&mut self, at: Sample) {
        let Some(p) = self.press.take() else { return };
        self.events.push(UiEvent::Input(if p.dragging {
            let (vx, vy) = release_velocity(&p.samples, at);
            Input::Release { vx, vy }
        } else {
            Input::Click
        }));
    }

    /// Fare yakalaması elimizden alındı: sürükleme hızsız biter, tık sayılmaz.
    fn cancel(&mut self) {
        if self.press.take().is_some_and(|p| p.dragging) {
            self.events
                .push(UiEvent::Input(Input::Release { vx: 0.0, vy: 0.0 }));
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const State;
        let Some(state) = state.as_ref() else {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        };
        // Borçlar kısa tutulur: SetCapture/ReleaseCapture bu yordamı yeniden çağırır.
        let with = |f: &dyn Fn(&mut Shared)| {
            if let Ok(mut shared) = state.shared.try_borrow_mut() {
                f(&mut shared);
            }
        };
        match msg {
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            WM_LBUTTONDOWN => {
                SetCapture(hwnd);
                let at = message_sample();
                with(&|s| s.button_down(at));
            }
            WM_MOUSEMOVE => {
                let at = message_sample();
                with(&|s| s.mouse_move(at));
            }
            WM_LBUTTONUP => {
                let at = message_sample();
                // Önce durum temizlenir; ardından gelen WM_CAPTURECHANGED etkisizdir.
                with(&|s| s.button_up(at));
                if GetCapture() == hwnd {
                    let _ = ReleaseCapture();
                }
            }
            WM_CAPTURECHANGED => with(&Shared::cancel),
            WM_RBUTTONUP => with(&|s| {
                if s.press.is_none() {
                    s.events.push(UiEvent::OpenPanel(false));
                }
            }),
            WM_TRAY => {
                match lparam.0 as u32 {
                    WM_RBUTTONUP => with(&|s| s.events.push(UiEvent::OpenPanel(true))),
                    WM_LBUTTONUP => with(&|s| s.events.push(UiEvent::Tray)),
                    _ => {}
                }
            }
            WM_COMMAND_ID if wparam.0 == CMD_PANEL => with(&|s| s.events.push(UiEvent::OpenPanel(false))),
            WM_COMMAND_ID if wparam.0 == CMD_SHOW => with(&|s| s.events.push(UiEvent::Show)),
            WM_COMMAND_ID => with(&|s| s.events.extend(command(wparam.0).map(UiEvent::Menu))),
            WM_CLOSE => with(&|s| s.events.push(UiEvent::Menu(MenuCmd::Quit))),
            m if m == state.taskbar_created && m != 0 => add_tray(hwnd, state.icon.get(), &state.tip.borrow()),
            _ => return DefWindowProcW(hwnd, msg, wparam, lparam),
        }
        LRESULT(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(t: u32, x: i32) -> Sample {
        Sample { t, x, y: 0 }
    }

    fn kinds(events: &[UiEvent]) -> String {
        events
            .iter()
            .map(|e| match e {
                UiEvent::Input(Input::Grab) => 'G',
                UiEvent::Input(Input::Click) => 'C',
                UiEvent::Input(Input::Release { .. }) => 'R',
                UiEvent::Input(Input::Stroke) => 'S',
                UiEvent::DragTo { .. } => 'D',
                _ => '?',
            })
            .collect()
    }

    #[test]
    fn icon_needs_matching_pixels() {
        assert!(make_icon(16, &[0; 10]).is_none() && make_icon(0, &[]).is_none());
        let icon = make_icon(20, &[255; 20 * 20 * 4]).unwrap();
        unsafe { DestroyIcon(icon) }.unwrap();
    }

    #[test]
    fn click_without_movement() {
        let mut sh = Shared::default();
        sh.button_down(s(0, 100));
        sh.mouse_move(s(10, 103));
        sh.button_up(s(20, 103));
        sh.cancel();
        assert_eq!(kinds(&sh.events), "C");
    }

    #[test]
    fn stroking_needs_quick_back_and_forth() {
        let mut sh = Shared::default();
        // Tek yönde geçiş okşama değildir.
        (0..20).for_each(|i| sh.mouse_move(s(i * 10, i as i32 * 10)));
        assert_eq!(kinds(&sh.events), "");
        let zigzag = [0, 30, 0, 30, 0, 30];
        for (i, x) in zigzag.into_iter().enumerate() {
            sh.mouse_move(s(1000 + i as u32 * 100, x));
        }
        assert_eq!(kinds(&sh.events), "SS");
        // Yavaş gidip gelme sayılmaz.
        sh.events.clear();
        for (i, x) in zigzag.into_iter().enumerate() {
            sh.mouse_move(s(9000 + i as u32 * 900, x));
        }
        assert_eq!(kinds(&sh.events), "");
    }

    #[test]
    fn drag_sends_grab_then_release() {
        let mut sh = Shared::default();
        sh.button_down(s(0, 100));
        sh.mouse_move(s(10, 120));
        sh.mouse_move(s(20, 140));
        sh.button_up(s(30, 160));
        assert_eq!(kinds(&sh.events), "GDDR");
    }

    #[test]
    fn lost_capture_releases_drag() {
        let mut sh = Shared::default();
        sh.button_down(s(0, 100));
        sh.mouse_move(s(10, 150));
        sh.cancel();
        sh.button_up(s(30, 160));
        assert_eq!(kinds(&sh.events), "GDR");
    }

    #[test]
    fn velocity_uses_last_80ms() {
        // 1000 px/sn sabit hareket, 10 ms'de bir örnek.
        let samples: VecDeque<_> = (0..30).map(|i| s(i * 10, i as i32 * 10)).collect();
        let (vx, vy) = release_velocity(&samples, s(290, 290));
        assert!((vx - 1000.0).abs() < 1.0, "{vx}");
        assert_eq!(vy, 0.0);
        // Uzun süre durup bırakınca hız sıfır.
        assert_eq!(release_velocity(&samples, s(900, 290)), (0.0, 0.0));
        // Zaman sayacı taşsa da doğru.
        let wrap: VecDeque<_> = VecDeque::from([s(u32::MAX - 19, 0)]);
        assert!((release_velocity(&wrap, s(20, 40)).0 - 1000.0).abs() < 1.0);
    }
}

/// Kareleri eşit aralıklarla uyandırır. Windows'un olağan beklemesi 15,6 ms'lik adımlarla çalışır;
/// 16 ms istenince kimi kare 31 ms'ye çıkar ve hareket takılır.
pub struct Pacer(Option<windows::Win32::Foundation::HANDLE>);

impl Default for Pacer {
    fn default() -> Self {
        use windows::Win32::System::Threading::{
            CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateWaitableTimerExW, TIMER_ALL_ACCESS,
        };
        Pacer(unsafe { CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0) }.ok())
    }
}

impl Pacer {
    /// `since` anından `ms` sonrasına veya bir Windows iletisi gelene kadar bekler.
    pub fn wait(&self, since: Instant, ms: u32) {
        use windows::Win32::System::Threading::{INFINITE, SetWaitableTimer};
        use windows::Win32::UI::WindowsAndMessaging::{MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS, MsgWaitForMultipleObjectsEx, QS_ALLINPUT};
        let left = Duration::from_millis(u64::from(ms)).saturating_sub(since.elapsed()).max(Duration::from_millis(1));
        unsafe {
            // Eksi: şu andan başlayarak, 100 ns birimiyle.
            let due = -(left.as_micros() as i64 * 10);
            let timer = self.0.filter(|h| SetWaitableTimer(*h, &due, 0, None, None, false).is_ok());
            let handles = timer.map(|h| [h]);
            let limit = if timer.is_some() { INFINITE } else { left.as_millis() as u32 };
            MsgWaitForMultipleObjectsEx(handles.as_ref().map(|h| &h[..]), limit, QS_ALLINPUT, MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS(0));
        }
    }
}

impl Drop for Pacer {
    fn drop(&mut self) {
        if let Some(h) = self.0 {
            let _ = unsafe { windows::Win32::Foundation::CloseHandle(h) };
        }
    }
}
