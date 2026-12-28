//! Windows'un pencere ve ekran listesi.

use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromPoint, MonitorFromWindow,
};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GA_ROOT, GWL_EXSTYLE, GWL_STYLE, GetAncestor, GetClassNameW, GetDesktopWindow,
    GetForegroundWindow, GetShellWindow, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, IsZoomed, WS_CAPTION, WS_EX_APPWINDOW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};
use windows::core::BOOL;

use super::*;

fn to_rect(r: RECT) -> Rect {
    Rect {
        left: r.left as f32,
        top: r.top as f32,
        right: r.right as f32,
        bottom: r.bottom as f32,
    }
}

fn scale_of(monitor: HMONITOR) -> f32 {
    let (mut x, mut y) = (0u32, 0u32);
    match unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) } {
        Ok(()) if x > 0 => x as f32 / 96.0,
        _ => 1.0,
    }
}

fn monitor_info(monitor: HMONITOR) -> Option<MONITORINFO> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe { GetMonitorInfoW(monitor, &mut info) }
        .as_bool()
        .then_some(info)
}

unsafe extern "system" fn push_monitor(m: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
    // SAFETY: list, EnumDisplayMonitors süresince yaşayan Vec'i gösterir.
    unsafe { (*(list.0 as *mut Vec<HMONITOR>)).push(m) };
    true.into()
}

unsafe extern "system" fn push_window(hwnd: HWND, list: LPARAM) -> BOOL {
    // SAFETY: list, EnumWindows süresince yaşayan Vec'i gösterir.
    unsafe { (*(list.0 as *mut Vec<HWND>)).push(hwnd) };
    true.into()
}

pub(super) fn read_areas() -> Vec<Area> {
    let mut monitors: Vec<HMONITOR> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(push_monitor),
            LPARAM(&raw mut monitors as isize),
        );
    }
    monitors
        .into_iter()
        .filter_map(|m| {
            let info = monitor_info(m)?;
            let dpi = scale_of(m);
            Some(Area {
                monitor: to_rect(info.rcMonitor),
                work: to_rect(info.rcWork),
                headroom: HEADROOM * dpi,
                min_segment: MIN_SEGMENT * dpi,
                dpi,
            })
        })
        .collect()
}

/// Gölge ve görünmez yeniden boyutlandırma payı hariç pencere sınırı.
fn frame_bounds(hwnd: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    let dwm = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut r).cast(),
            size_of::<RECT>() as u32,
        )
    };
    if dwm.is_err() {
        unsafe { GetWindowRect(hwnd, &mut r) }.ok()?;
    }
    Some(r)
}

fn on_screen(hwnd: HWND) -> bool {
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return false;
        }
        let mut cloaked = 0u32;
        let ok = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast(),
            size_of::<u32>() as u32,
        );
        ok.is_err() || cloaked == 0
    }
}

/// Masaüstü ve kabuk pencereleri; sınıf adından tanınır, başlık okunmaz.
fn is_shell(hwnd: HWND) -> bool {
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(hwnd, &mut buf) }.max(0) as usize;
    matches!(
        String::from_utf16_lossy(&buf[..n]).as_str(),
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "XamlExplorerHostIslandWindow"
            | "MultitaskingViewFrame"
            | "ForegroundStaging"
    )
}

fn window_box(hwnd: HWND, areas: &[Area]) -> Option<WindowBox> {
    if !on_screen(hwnd) {
        return None;
    }
    // Kendi pencerelerimiz (karakter, balon) üzerinde durduğu kenarı örtmesin.
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if pid == std::process::id() {
        return None;
    }
    let ex = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32;
    // Tıklama geçiren kaplamalar (ekran üstü göstergeler) yok sayılır.
    if ex & WS_EX_TRANSPARENT.0 != 0 || is_shell(hwnd) {
        return None;
    }
    let rect = to_rect(frame_bounds(hwnd)?);
    let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
    if w <= 1.0 || h <= 1.0 {
        return None;
    }
    let tool = ex & WS_EX_TOOLWINDOW.0 != 0;
    let passive = tool || ex & WS_EX_NOACTIVATE.0 != 0;
    // Görünmeyen tam ekran kaplamalar her şeyi örtmüş sayılmasın.
    if passive && ex & WS_EX_LAYERED.0 != 0 && areas.iter().any(|a| covers(&rect, &a.work)) {
        return None;
    }
    let (cx, cy) = ((rect.left + rect.right) * 0.5, (rect.top + rect.bottom) * 0.5);
    let dpi = cached_dpi(areas, cx, cy)
        .unwrap_or_else(|| scale_of(unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) }));
    let app = !passive || (!tool && ex & WS_EX_APPWINDOW.0 != 0);
    Some(WindowBox {
        id: hwnd.0 as isize,
        rect,
        platform: app && w >= MIN_PLATFORM_W * dpi && h >= MIN_PLATFORM_H * dpi,
    })
}

pub(super) fn windows(ignore: &[Id], areas: &[Area]) -> Vec<WindowBox> {
    let mut handles: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(push_window), LPARAM(&raw mut handles as isize));
    }
    // EnumWindows z sırasında, en üstteki pencereden başlar.
    handles
        .into_iter()
        .filter(|h| !ignore.contains(h))
        .filter_map(|h| window_box(h, areas))
        .collect()
}

pub(super) fn hour() -> u8 {
    unsafe { GetLocalTime() }.wHour.min(23) as u8
}

pub(super) fn scale_at(x: f32, y: f32) -> f32 {
    let at = POINT { x: x as i32, y: y as i32 };
    scale_of(unsafe { MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST) })
}

/// Klasör görünümünün ekrandaki yeri; kapandıysa veya simge durumundaysa yok.
pub fn view_rect(view: isize) -> Option<Rect> {
    let view = HWND(view as _);
    unsafe {
        let root = GetAncestor(view, GA_ROOT);
        if !IsWindow(Some(view)).as_bool() || !IsWindowVisible(view).as_bool() || !on_screen(root) {
            return None;
        }
        let mut r = RECT::default();
        GetWindowRect(view, &mut r).ok()?;
        Some(to_rect(r))
    }
}

/// `area`, klasör penceresinin önündeki başka bir pencereyle örtülü mü.
pub fn covered(view: isize, area: &Rect) -> bool {
    let root = unsafe { GetAncestor(HWND(view as _), GA_ROOT) };
    let mut handles: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(push_window), LPARAM(&raw mut handles as isize));
    }
    let areas = areas();
    handles
        .into_iter()
        .take_while(|h| *h != root)
        .filter_map(|h| window_box(h, &areas))
        .any(|w| {
            w.rect.left < area.right
                && w.rect.right > area.left
                && w.rect.top < area.bottom
                && w.rect.bottom > area.top
        })
}

/// Ön pencere tam ekran mı (oyun, video, sunum).
pub fn fullscreen_active() -> bool {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_invalid()
            || hwnd == GetShellWindow()
            || hwnd == GetDesktopWindow()
            || !on_screen(hwnd)
            || is_shell(hwnd)
        {
            return false;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == std::process::id() {
            return false;
        }
        // Görev çubuğu gizliyken büyütülmüş pencere de ekranı kaplar; o tam ekran değildir.
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        if IsZoomed(hwnd).as_bool() && style & WS_CAPTION.0 == WS_CAPTION.0 {
            return false;
        }
        let Some(info) = monitor_info(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST)) else {
            return false;
        };
        frame_bounds(hwnd).is_some_and(|r| covers(&to_rect(r), &to_rect(info.rcMonitor)))
    }
}
