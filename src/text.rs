//! Tuvale yazı basma. GDI yalnız harf maskesini çizer, rengi burası verir.

use std::collections::HashMap;

use windows::Win32::Foundation::{COLORREF, SIZE};
use windows::Win32::Graphics::Gdi::*;
use windows::core::w;

use crate::stage::Canvas;
use crate::window::Surface;

pub struct Pen {
    dc: HDC,
    /// (boy, kalınlık) başına yazı tipi.
    fonts: HashMap<(i32, i32), HFONT>,
}

impl Pen {
    pub fn new() -> Option<Self> {
        let dc = unsafe { CreateCompatibleDC(None) };
        (!dc.is_invalid()).then(|| Pen { dc, fonts: HashMap::new() })
    }

    fn font(&mut self, px: i32, weight: i32) -> HFONT {
        *self.fonts.entry((px, weight)).or_insert_with(|| unsafe {
            CreateFontW(
                -px,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_TT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                ANTIALIASED_QUALITY,
                0,
                w!("Bahnschrift"),
            )
        })
    }

    pub fn size(&mut self, text: &str, px: i32, weight: i32) -> (i32, i32) {
        let font = self.font(px, weight);
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut size = SIZE::default();
        unsafe {
            let old = SelectObject(self.dc, font.into());
            let _ = GetTextExtentPoint32W(self.dc, &wide, &mut size);
            SelectObject(self.dc, old);
        }
        (size.cx, size.cy)
    }

    /// (x, y): yazının sol üstü, tuval pikseli.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, c: &mut Canvas, text: &str, x: i32, y: i32, px: i32, weight: i32, rgb: [u8; 3]) {
        let (w, h) = self.size(text, px, weight);
        if w <= 0 || h <= 0 {
            return;
        }
        // Eğimli harfler ölçünün biraz dışına taşabilir.
        let (pad, w) = (2, w + 4);
        let Some(s) = Surface::new(w, h) else { return };
        let wide: Vec<u16> = text.encode_utf16().collect();
        let font = self.font(px, weight);
        let mask = unsafe {
            let old = SelectObject(s.dc, font.into());
            SetBkMode(s.dc, TRANSPARENT);
            SetTextColor(s.dc, COLORREF(0x00FF_FFFF));
            let _ = TextOutW(s.dc, pad, 0, &wide);
            let _ = GdiFlush();
            SelectObject(s.dc, old);
            // Yüzey yaşadığı sürece geçerli, boyu w*h*4.
            std::slice::from_raw_parts(s.bits, (w * h * 4) as usize)
        };
        for row in 0..h {
            for col in 0..w {
                let (tx, ty) = (x - pad + col, y + row);
                let a = u32::from(mask[((row * w + col) * 4 + 1) as usize]);
                if a == 0 || tx < 0 || ty < 0 || tx >= c.w || ty >= c.h {
                    continue;
                }
                let i = ((ty * c.w + tx) * 4) as usize;
                for (k, v) in [rgb[2], rgb[1], rgb[0], 255].into_iter().enumerate() {
                    let d = &mut c.px[i + k];
                    *d = ((u32::from(v) * a + u32::from(*d) * (255 - a) + 127) / 255) as u8;
                }
            }
        }
    }
}

impl Drop for Pen {
    fn drop(&mut self) {
        unsafe {
            for f in self.fonts.values() {
                let _ = DeleteObject((*f).into());
            }
            let _ = DeleteDC(self.dc);
        }
    }
}
