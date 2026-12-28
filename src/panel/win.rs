//! Menünün Windows penceresi, klavyesi ve panosu.

use windows::Win32::Foundation::{HGLOBAL, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, SetFocus, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use crate::window::Surface;

use super::*;

const CLASS: PCWSTR = w!("MasaustuKarakterV2Panel");

struct Shared {
    raw: RefCell<Vec<Raw>>,
}

pub(super) struct Shell {
    hwnd: HWND,
    shared: *mut Shared,
    surface: Option<Surface>,
    /// Menü açılmadan önce öndeki pencere.
    before: HWND,
}

impl Shell {
    pub(super) fn new() -> Result<Self, String> {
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
            let shared = Box::into_raw(Box::new(Shared { raw: RefCell::new(Vec::new()) }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, shared as isize);
            Ok(Shell { hwnd, shared, surface: None, before: HWND::default() })
        }
    }

    pub(super) fn id(&self) -> HWND {
        self.hwnd
    }

    pub(super) fn show(&mut self) {
        unsafe {
            (*self.shared).raw.borrow_mut().clear();
            self.before = GetForegroundWindow();
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            let _ = SetForegroundWindow(self.hwnd);
            let _ = SetFocus(Some(self.hwnd));
        }
    }

    pub(super) fn hide(&mut self) {
        unsafe {
            let front = GetForegroundWindow() == self.hwnd;
            let _ = ShowWindow(self.hwnd, SW_HIDE);
            if front && !self.before.is_invalid() {
                let _ = SetForegroundWindow(self.before);
            }
        }
    }

    /// Son bakıştan beri gelen tuş ve fare.
    pub(super) fn take(&mut self) -> Vec<Raw> {
        // SAFETY: shared, Drop'a kadar geçerli; borç hemen bırakılır.
        std::mem::take(&mut *unsafe { &*self.shared }.raw.borrow_mut())
    }

    pub(super) fn present(&mut self, left: i32, top: i32, w: i32, h: i32, px: &[u8]) {
        window::present(self.hwnd, &mut self.surface, left, top, w, h, px);
    }

    pub(super) fn clipboard(&self) -> Option<String> {
        clipboard(self.hwnd)
    }
}

impl Drop for Shell {
    fn drop(&mut self) {
        self.surface = None;
        unsafe {
            SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
            let _ = DestroyWindow(self.hwnd);
            drop(Box::from_raw(self.shared));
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
            WM_CLOSE => Raw::Key(keys::ESCAPE, false),
            _ => return DefWindowProcW(hwnd, msg, wparam, lparam),
        };
        if let Ok(mut list) = shared.raw.try_borrow_mut() {
            list.push(raw);
        }
        LRESULT(0)
    }
}
