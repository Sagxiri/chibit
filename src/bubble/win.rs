//! Balonun Windows penceresi ve GDI yazısı.

use std::ffi::c_void;

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use super::*;

const CLASS: PCWSTR = w!("KarakterV2Balon");

pub(super) struct Shell {
    hwnd: HWND,
}

impl Shell {
    pub(super) fn new() -> Result<Self, String> {
        unsafe {
            let instance = GetModuleHandleW(None)
                .map_err(|e| format!("Balon modülü bulunamadı: {e}"))?
                .into();
            let class = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(wndproc),
                hInstance: instance,
                lpszClassName: CLASS,
                ..Default::default()
            };
            // Sınıf zaten kayıtlıysa 0 döner; sorun olursa pencere açılmaz.
            RegisterClassExW(&class);
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_TOOLWINDOW
                    | WS_EX_TOPMOST
                    | WS_EX_NOACTIVATE,
                CLASS,
                w!(""),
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
            .map_err(|e| format!("Balon penceresi açılamadı: {e}"))?;
            Ok(Shell { hwnd })
        }
    }

    pub(super) fn id(&self) -> HWND {
        self.hwnd
    }

    pub(super) fn show(&mut self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
        }
    }

    pub(super) fn hide(&mut self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    pub(super) fn shift(&mut self, left: i32, top: i32) {
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                Some(HWND_TOPMOST),
                left,
                top,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    pub(super) fn present(&mut self, left: i32, top: i32, w: i32, h: i32, px: &[u8]) -> bool {
        let Some(mut canvas) = Canvas::new(w, h) else {
            return false;
        };
        canvas.pixels().copy_from_slice(px);
        let position = POINT { x: left, y: top };
        let size = SIZE {
            cx: w,
            cy: h,
        };
        let origin = POINT::default();
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        unsafe {
            UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&position),
                Some(&size),
                Some(canvas.dc),
                Some(&origin),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
            .is_ok()
        }
    }
}

impl Drop for Shell {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

/// Üstten aşağı 32 bit bitmap'li bellek DC'si; bırakılınca GDI nesneleri silinir.
struct Canvas {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    len: usize,
}

impl Canvas {
    fn new(w: i32, h: i32) -> Option<Self> {
        unsafe {
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                return None;
            }
            let info = BITMAPINFO {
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
            let mut bits: *mut c_void = std::ptr::null_mut();
            match CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
                Ok(bitmap) if !bits.is_null() => Some(Canvas {
                    dc,
                    bitmap,
                    old: SelectObject(dc, bitmap.into()),
                    bits: bits.cast(),
                    len: w as usize * h as usize * 4,
                }),
                other => {
                    if let Ok(bitmap) = other {
                        let _ = DeleteObject(bitmap.into());
                    }
                    let _ = DeleteDC(dc);
                    None
                }
            }
        }
    }

    fn pixels(&mut self) -> &mut [u8] {
        // Bellek bitmap yaşadığı sürece geçerli, boyu len kadar.
        unsafe { std::slice::from_raw_parts_mut(self.bits, self.len) }
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

/// DC'ye seçili yazı tipi; bırakılınca silinir.
struct Font {
    dc: HDC,
    font: HFONT,
    old: HGDIOBJ,
}

impl Font {
    fn select(dc: HDC, dpi: f32) -> Self {
        unsafe {
            let font = CreateFontW(
                -(FONT_PX * dpi).round() as i32,
                0,
                0,
                0,
                FW_NORMAL.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_TT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                ANTIALIASED_QUALITY,
                0,
                w!("Segoe UI"),
            );
            let old = SelectObject(dc, font.into());
            Font { dc, font, old }
        }
    }
}

impl Drop for Font {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.font.into());
        }
    }
}

/// Balon yazısının ölçüleri.
pub(super) struct Type {
    // Sıra önemli: yazı tipi, seçili olduğu yüzeyden önce bırakılır.
    _font: Font,
    canvas: Canvas,
}

impl Type {
    pub(super) fn new(dpi: f32) -> Option<Self> {
        let canvas = Canvas::new(1, 1)?;
        Some(Type { _font: Font::select(canvas.dc, dpi), canvas })
    }

    pub(super) fn width(&self, s: &str) -> i32 {
        let wide: Vec<u16> = s.encode_utf16().collect();
        let mut size = SIZE::default();
        unsafe {
            let _ = GetTextExtentPoint32W(self.canvas.dc, &wide, &mut size);
        }
        size.cx
    }

    pub(super) fn line_height(&self) -> i32 {
        let mut tm = TEXTMETRICW::default();
        unsafe {
            let _ = GetTextMetricsW(self.canvas.dc, &mut tm);
        }
        tm.tmHeight
    }
}

/// Yazının kapsama maskesi (0 boş, 255 dolu), pencere boyutunda.
pub(super) fn text_mask(block: &Block, s: &Shape, dpi: f32) -> Option<Vec<u8>> {
    let mut canvas = Canvas::new(s.win_w, s.win_h)?;
    // Beyaza siyah yazılır: GDI'nin gama düzeltmesi koyu yazıya uyar.
    canvas.pixels().fill(255);
    {
        let _font = Font::select(canvas.dc, dpi);
        let left = s.pad + (s.body_w - block.width) / 2;
        let top = s.pad + (s.body_h - block.height) / 2;
        unsafe {
            SetBkMode(canvas.dc, TRANSPARENT);
            SetTextColor(canvas.dc, COLORREF(0));
            for (i, line) in block.lines.iter().enumerate() {
                let _ = TextOutW(canvas.dc, left, top + block.line_height * i as i32, &line.encode_utf16().collect::<Vec<u16>>());
            }
            let _ = GdiFlush();
        }
    }
    Some(
        canvas
            .pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| 255 - p[1])
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Threading::{GR_GDIOBJECTS, GetCurrentProcess, GetGuiResources};

    #[test]
    fn window_shows_without_leaking_gdi_objects() {
        let count = || unsafe { GetGuiResources(GetCurrentProcess(), GR_GDIOBJECTS) };
        let mut b = Bubble::new().unwrap();
        // Ekranda görünmesin diye monitörlerin dışındaki bir alan.
        let area = Rect {
            left: -30000.0,
            top: -30000.0,
            right: -28000.0,
            bottom: -29000.0,
        };
        b.show("Deneme", -29000, -29200, 1.0, area);
        b.hide();
        let before = count();
        for i in 0..200 {
            b.show(
                "Uzun bir deneme cümlesi, satır kaydırsın diye.",
                -29000,
                -29200,
                1.5,
                area,
            );
            assert!(b.visible());
            assert!(unsafe { IsWindowVisible(b.hwnd()) }.as_bool());
            b.move_to(-29000 + i, -29200, area);
            b.move_to(-28010, -29990, area);
            b.hide();
        }
        assert!(count() <= before + 8, "{before} -> {}", count());
        assert!(!b.visible());
        b.show("  ", 0, 0, 1.0, area);
        assert!(!b.visible());
    }
}
