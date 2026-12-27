//! Konuşma balonu: tıklama geçiren katmanlı pencere. Şekil, kenar ve gölge
//! burada hesaplanır; GDI yalnız yazının gri tonlu maskesini çizer.

use std::ffi::c_void;

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use crate::types::Rect;

const CLASS: PCWSTR = w!("KarakterV2Balon");

// Ölçüler mantıksal piksel (96 dpi).
const FONT_PX: f32 = 15.0;
const MAX_TEXT: f32 = 240.0;
const PAD_X: f32 = 14.0;
const PAD_Y: f32 = 9.0;
const RADIUS: f32 = 14.0;
const BORDER: f32 = 1.3;
const TAIL_H: f32 = 11.0;
const TAIL_HALF: f32 = 7.5;
const TAIL_LEAN: f32 = 11.0;
const EDGE: f32 = 4.0;
const SHADOW_BLUR: f32 = 6.0;
const SHADOW_DROP: f32 = 3.0;
const SHADOW_ALPHA: f32 = 0.17;

// RGB
const PAPER: [f32; 3] = [252.0, 247.0, 237.0];
const INK: [f32; 3] = [28.0, 36.0, 72.0];
const LINE: [f32; 3] = [52.0, 64.0, 112.0];
const SHADE: [f32; 3] = [20.0, 22.0, 44.0];

/// Ölçülmüş ve satırlara bölünmüş yazı.
struct Block {
    lines: Vec<Vec<u16>>,
    width: i32,
    line_height: i32,
    height: i32,
}

/// Pencerenin içindeki yerleşim; konumdan bağımsız, değişmedikçe yeniden çizilmez.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shape {
    win_w: i32,
    win_h: i32,
    pad: i32,
    body_w: i32,
    body_h: i32,
    /// Kuyruk ucu ve tabanının ortası, pencere içi x.
    tip_x: i32,
    base_x: i32,
    tail_h: i32,
}

pub struct Bubble {
    hwnd: HWND,
    visible: bool,
    dpi: f32,
    block: Option<Block>,
    shape: Option<Shape>,
}

impl Bubble {
    pub fn new() -> Result<Self, String> {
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
            Ok(Bubble {
                hwnd,
                visible: false,
                dpi: 1.0,
                block: None,
                shape: None,
            })
        }
    }

    /// (x, y): kuyruk ucu. `area` içine sığdırılır.
    pub fn show(&mut self, text: &str, x: i32, y: i32, dpi: f32, area: Rect) {
        self.dpi = if dpi.is_finite() {
            dpi.clamp(0.75, 4.0)
        } else {
            1.0
        };
        self.shape = None;
        self.block = measure(text, self.dpi, area);
        if self.block.is_none() {
            self.hide();
            return;
        }
        self.visible = true;
        self.move_to(x, y, area);
        if self.shape.is_none() {
            self.hide();
            return;
        }
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
        }
    }

    pub fn move_to(&mut self, x: i32, y: i32, area: Rect) {
        let Some(block) = self.block.as_ref().filter(|_| self.visible) else {
            return;
        };
        let (shape, left, top) = place(block.width, block.height, x, y, self.dpi, area);
        if self.shape == Some(shape) {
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
        } else if present(self.hwnd, block, &shape, self.dpi, left, top) {
            self.shape = Some(shape);
        }
    }

    pub fn hide(&mut self) {
        self.visible = false;
        self.block = None;
        self.shape = None;
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    pub fn visible(&self) -> bool {
        self.visible
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }
}

impl Drop for Bubble {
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

fn measure(text: &str, dpi: f32, area: Rect) -> Option<Block> {
    let canvas = Canvas::new(1, 1)?;
    let _font = Font::select(canvas.dc, dpi);
    let width_of = |s: &str| {
        let wide: Vec<u16> = s.encode_utf16().collect();
        let mut size = SIZE::default();
        unsafe {
            let _ = GetTextExtentPoint32W(canvas.dc, &wide, &mut size);
        }
        size.cx
    };
    let room = area.right - area.left - 2.0 * (PAD_X + EDGE) * dpi;
    let max = (MAX_TEXT * dpi).min(room).max(40.0) as i32;
    let lines = balanced(text, max, &width_of);
    if lines.is_empty() {
        return None;
    }
    let mut tm = TEXTMETRICW::default();
    unsafe {
        let _ = GetTextMetricsW(canvas.dc, &mut tm);
    }
    let width = lines.iter().map(|l| width_of(l)).max().unwrap_or(0);
    let line_height = tm.tmHeight;
    Some(Block {
        width,
        line_height,
        height: line_height * lines.len() as i32,
        lines: lines.iter().map(|l| l.encode_utf16().collect()).collect(),
    })
}

/// Sözcük sınırından satır kaydırma; tek sözcük sığmıyorsa harften bölünür.
pub(crate) fn wrap(text: &str, max: i32, width_of: &dyn Fn(&str) -> i32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let joined = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if width_of(&joined) <= max {
            line = joined;
            continue;
        }
        if !line.is_empty() {
            lines.push(std::mem::take(&mut line));
        }
        for c in word.chars() {
            line.push(c);
            if width_of(&line) > max && line.chars().count() > 1 {
                line.pop();
                lines.push(std::mem::replace(&mut line, c.to_string()));
            }
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// Aynı satır sayısını veren en dar genişlik: son satırda tek sözcük kalmasın.
fn balanced(text: &str, max: i32, width_of: &dyn Fn(&str) -> i32) -> Vec<String> {
    let first = wrap(text, max, width_of);
    if first.len() < 2 {
        return first;
    }
    let (mut low, mut high) = (max / 2, max);
    while low < high {
        let mid = (low + high) / 2;
        if wrap(text, mid, width_of).len() > first.len() {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    wrap(text, high, width_of)
}

/// Kuyruk ucuna göre pencere yerleşimi: (şekil, sol, üst).
fn place(text_w: i32, text_h: i32, x: i32, y: i32, dpi: f32, area: Rect) -> (Shape, i32, i32) {
    let px = |v: f32| (v * dpi).round() as i32;
    let pad = px(SHADOW_BLUR + SHADOW_DROP) + 1;
    let tail_h = px(TAIL_H);
    let edge = px(EDGE);
    let min_w = 2 * px(RADIUS) + 2 * px(TAIL_HALF) + px(8.0);
    let body_w = (text_w + 2 * px(PAD_X)).max(min_w);
    let body_h = text_h + 2 * px(PAD_Y);

    let lo = area.left.ceil() as i32 + edge;
    let hi = area.right.floor() as i32 - edge - body_w;
    let body_left = (x - body_w / 2).min(hi).max(lo);
    // Üstte yer yoksa balon ve kuyruğu birlikte aşağı iner.
    let lowest = area.bottom.floor() as i32 - edge - tail_h - body_h;
    let body_top = (y - tail_h - body_h)
        .min(lowest)
        .max(area.top.ceil() as i32 + edge);

    // Ekran kenarında uç gövdenin biraz dışına, gölge payına taşabilir.
    let tip = (x - body_left).clamp(2 - pad, body_w + pad - 2);
    let lean = if tip > body_w / 2 + 1 {
        -px(TAIL_LEAN)
    } else {
        px(TAIL_LEAN)
    };
    let inset = px(RADIUS) + px(TAIL_HALF);
    let base = (tip + lean).clamp(inset, body_w - inset);

    let shape = Shape {
        win_w: body_w + 2 * pad,
        win_h: body_h + tail_h + 2 * pad,
        pad,
        body_w,
        body_h,
        tip_x: pad + tip,
        base_x: pad + base,
        tail_h,
    };
    (shape, body_left - pad, body_top - pad)
}

/// Gövde ve kuyruğun tek parça dış çizgisi.
fn outline(s: &Shape, dpi: f32) -> Vec<(f32, f32)> {
    let (l, t) = (s.pad as f32, s.pad as f32);
    let (r, b) = (l + s.body_w as f32, t + s.body_h as f32);
    let radius = (RADIUS * dpi).min(s.body_h as f32 / 2.0);
    let half = TAIL_HALF * dpi;
    let base = s.base_x as f32;
    let tip = (s.tip_x as f32, b + s.tail_h as f32);
    let h = s.tail_h as f32;

    let mut p = Vec::with_capacity(80);
    let arc = |p: &mut Vec<(f32, f32)>, cx: f32, cy: f32, from: f32| {
        for i in 0..=10 {
            let a = (from + 9.0 * i as f32).to_radians();
            p.push((cx + radius * a.cos(), cy + radius * a.sin()));
        }
    };
    let curve = |p: &mut Vec<(f32, f32)>, a: (f32, f32), c: (f32, f32), z: (f32, f32)| {
        for i in 0..=10 {
            let k = i as f32 / 10.0;
            let m = 1.0 - k;
            p.push((
                m * m * a.0 + 2.0 * m * k * c.0 + k * k * z.0,
                m * m * a.1 + 2.0 * m * k * c.1 + k * k * z.1,
            ));
        }
    };
    arc(&mut p, l + radius, t + radius, 180.0);
    arc(&mut p, r - radius, t + radius, 270.0);
    arc(&mut p, r - radius, b - radius, 0.0);
    // Uca bakan yan içbükey, öteki yan dışbükey: kuyruk kıvrık durur.
    let dir = if tip.0 <= base { 1.0 } else { -1.0 };
    let outer = (base + dir * half * 0.45, b + h * 0.75);
    let inner = (base - dir * half * 0.8, b + h * 0.3);
    let (right, left) = ((base + half, b), (base - half, b));
    if dir > 0.0 {
        curve(&mut p, right, outer, tip);
        curve(&mut p, tip, inner, left);
    } else {
        curve(&mut p, right, inner, tip);
        curve(&mut p, tip, outer, left);
    }
    arc(&mut p, l + radius, b - radius, 90.0);
    p
}

/// Çokgene işaretli uzaklık (içeride eksi).
fn distance(poly: &[(f32, f32)], x: f32, y: f32) -> f32 {
    let mut best = f32::MAX;
    let mut inside = false;
    let mut a = poly[poly.len() - 1];
    for &b in poly {
        let (ex, ey) = (b.0 - a.0, b.1 - a.1);
        let (wx, wy) = (x - a.0, y - a.1);
        let len = ex * ex + ey * ey;
        let k = if len > 0.0 {
            ((wx * ex + wy * ey) / len).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (dx, dy) = (wx - ex * k, wy - ey * k);
        best = best.min(dx * dx + dy * dy);
        if (a.1 > y) != (b.1 > y) && x < a.0 + ex * (y - a.1) / ey {
            inside = !inside;
        }
        a = b;
    }
    if inside { -best.sqrt() } else { best.sqrt() }
}

/// Yazının kapsama maskesi (0 boş, 255 dolu), pencere boyutunda.
fn text_mask(block: &Block, s: &Shape, dpi: f32) -> Option<Vec<u8>> {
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
                let _ = TextOutW(canvas.dc, left, top + block.line_height * i as i32, line);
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

/// Önceden çarpılmış BGRA pikseller.
fn compose(s: &Shape, dpi: f32, mask: &[u8]) -> Vec<u8> {
    let poly = outline(s, dpi);
    let border = BORDER * dpi;
    let blur = SHADOW_BLUR * dpi;
    let drop = SHADOW_DROP * dpi;
    let (l, t) = (s.pad as f32, s.pad as f32);
    let (r, b) = (l + s.body_w as f32, t + s.body_h as f32);
    let radius = (RADIUS * dpi).min(s.body_h as f32 / 2.0);
    let margin = border + 1.0;

    let mut out = vec![0u8; s.win_w as usize * s.win_h as usize * 4];
    for (i, px) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let x = (i % s.win_w as usize) as f32 + 0.5;
        let y = (i / s.win_w as usize) as f32 + 0.5;
        // Gövdenin içi kesin dolu; uzaklık hesabına gerek yok.
        let deep = (x > l + radius && x < r - radius && y > t + margin && y < b - margin)
            || (x > l + margin && x < r - margin && y > t + radius && y < b - radius);
        let (cover, inner) = if deep {
            (1.0, 1.0)
        } else {
            let d = distance(&poly, x, y);
            (
                (0.5 - d).clamp(0.0, 1.0),
                (0.5 - d - border).clamp(0.0, 1.0),
            )
        };
        let shadow = if cover < 1.0 {
            let k = (0.5 - distance(&poly, x, y - drop) / (2.0 * blur)).clamp(0.0, 1.0);
            SHADOW_ALPHA * k * k * (3.0 - 2.0 * k)
        } else {
            0.0
        };
        let under = shadow * (1.0 - cover);
        let alpha = cover + under;
        if alpha <= 0.0 {
            continue;
        }
        let ink = mask[i] as f32 / 255.0;
        for c in 0..3 {
            let paper = PAPER[c] + (INK[c] - PAPER[c]) * ink;
            let face = paper * inner + LINE[c] * (cover - inner);
            px[2 - c] = (face + SHADE[c] * under).round().min(255.0) as u8;
        }
        px[3] = (alpha * 255.0).round() as u8;
    }
    out
}

fn present(hwnd: HWND, block: &Block, s: &Shape, dpi: f32, left: i32, top: i32) -> bool {
    let Some(mask) = text_mask(block, s, dpi) else {
        return false;
    };
    let Some(mut canvas) = Canvas::new(s.win_w, s.win_h) else {
        return false;
    };
    canvas.pixels().copy_from_slice(&compose(s, dpi, &mask));
    let position = POINT { x: left, y: top };
    let size = SIZE {
        cx: s.win_w,
        cy: s.win_h,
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
            hwnd,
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

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Threading::{GR_GDIOBJECTS, GetCurrentProcess, GetGuiResources};

    const AREA: Rect = Rect {
        left: 0.0,
        top: 0.0,
        right: 1920.0,
        bottom: 1040.0,
    };

    fn ten_per_char(s: &str) -> i32 {
        s.chars().count() as i32 * 10
    }

    /// Gövde ve kuyruk ucunun ekran koordinatları.
    fn on_screen(s: &Shape, left: i32, top: i32) -> ([i32; 4], (i32, i32)) {
        let (l, t) = (left + s.pad, top + s.pad);
        (
            [l, t, l + s.body_w, t + s.body_h],
            (left + s.tip_x, t + s.body_h + s.tail_h),
        )
    }

    #[test]
    fn wrap_keeps_words_and_splits_long_ones() {
        assert_eq!(wrap("aaa bbb ccc", 70, &ten_per_char), ["aaa bbb", "ccc"]);
        assert_eq!(wrap("ğşıİğşıİ", 30, &ten_per_char), ["ğşı", "İğş", "ıİ"]);
        assert!(wrap("   ", 70, &ten_per_char).is_empty());
        let lines = wrap("bir iki üç dörtbeşaltıyedi sekiz", 60, &ten_per_char);
        assert!(lines.iter().all(|l| ten_per_char(l) <= 60));
        assert_eq!(
            lines.concat().replace(' ', ""),
            "biriki üçdörtbeşaltıyedisekiz".replace(' ', "")
        );
    }

    #[test]
    fn balanced_avoids_orphan_word() {
        let text = "aaaa bbbb cccc dddd ee";
        assert_eq!(
            wrap(text, 190, &ten_per_char),
            ["aaaa bbbb cccc dddd", "ee"]
        );
        assert_eq!(
            balanced(text, 190, &ten_per_char),
            ["aaaa bbbb", "cccc dddd ee"]
        );
    }

    #[test]
    fn tail_points_at_the_character() {
        let (s, left, top) = place(200, 40, 900, 700, 1.0, AREA);
        let (body, tip) = on_screen(&s, left, top);
        assert_eq!(tip, (900, 700));
        assert!(body[0] < 900 && body[2] > 900 && body[3] < 700);
    }

    #[test]
    fn body_slides_inside_at_edges() {
        for x in [3, 1917] {
            let (s, left, top) = place(220, 40, x, 700, 1.0, AREA);
            let (body, tip) = on_screen(&s, left, top);
            assert!(body[0] >= 4 && body[2] <= 1916, "{body:?}");
            assert_eq!(tip.0, x);
        }
        let (s, ..) = place(220, 40, 1917, 700, 1.0, AREA);
        assert!(s.base_x < s.tip_x);
    }

    #[test]
    fn no_room_above_moves_down_not_below() {
        let (s, left, top) = place(200, 40, 500, 10, 1.0, AREA);
        let (body, tip) = on_screen(&s, left, top);
        assert_eq!(body[1], 4);
        assert!(tip.1 > body[3]);
        // İkinci monitör gibi sıfırdan başlamayan alan.
        let area = Rect {
            left: -1280.0,
            top: -200.0,
            right: 0.0,
            bottom: 824.0,
        };
        let (s, left, top) = place(200, 40, -5, -190, 1.5, area);
        let (body, _) = on_screen(&s, left, top);
        assert!(body[1] >= -200 && body[2] <= 0);
    }

    #[test]
    fn shape_is_stable_while_walking() {
        let a = place(200, 40, 600, 700, 1.25, AREA).0;
        let b = place(200, 40, 777, 640, 1.25, AREA).0;
        assert_eq!(a, b);
    }

    #[test]
    fn pixels_are_premultiplied_and_corners_clear() {
        let block = measure("Işık, ağaç, şeker: İĞŞ", 1.0, AREA).unwrap();
        let (s, ..) = place(block.width, block.height, 500, 500, 1.0, AREA);
        let mask = text_mask(&block, &s, 1.0).unwrap();
        assert!(mask.iter().any(|&v| v > 200));
        assert!(
            mask.iter().any(|&v| v > 20 && v < 230),
            "kenar yumuşatma yok"
        );
        let out = compose(&s, 1.0, &mask);
        assert!(
            out.as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[..3].iter().all(|&c| c <= p[3]))
        );
        assert_eq!(out[3], 0);
        let mid = (s.win_h / 2 * s.win_w + s.pad + 5) as usize * 4;
        assert_eq!(out[mid + 3], 255);
    }

    #[test]
    fn long_text_wraps_within_limit() {
        let text = "Simülasyonda çalışan devre gerçekte nazlanabilir, şaşırma. ".repeat(2);
        for dpi in [1.0, 1.5, 2.0] {
            let block = measure(&text, dpi, AREA).unwrap();
            assert!(block.lines.len() > 1);
            assert!(block.width as f32 <= MAX_TEXT * dpi);
        }
    }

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

    /// Gözle denetim: BALON_PNG yoluna masaüstü benzeri zeminler üstünde örnekler yazar.
    #[test]
    #[ignore]
    fn write_sample_png() {
        let Ok(path) = std::env::var("BALON_PNG") else {
            return;
        };
        let samples = [
            ("Günaydın! Önce bir bardak su, sonra dünya.", 1.0, 400, 300),
            ("Işık, ağaç, şeker, çay: İĞŞÇÖÜ ığşçöü", 1.0, 1915, 300),
            (
                "Uzun zamandır aralıksızsın. Beş dakika ayaklan.",
                1.5,
                8,
                300,
            ),
            ("Kolay gelsin, buradayım.", 2.0, 700, 10),
        ];
        let (cw, ch) = (620u32, 190u32);
        let mut img = image::RgbaImage::from_fn(cw * 2, ch * 4, |x, _| {
            let v = if x < cw {
                [198, 214, 228]
            } else {
                [38, 42, 52]
            };
            image::Rgba([v[0], v[1], v[2], 255])
        });
        for (row, (text, dpi, x, y)) in samples.into_iter().enumerate() {
            let block = measure(text, dpi, AREA).unwrap();
            let (s, left, top) = place(block.width, block.height, x, y, dpi, AREA);
            let out = compose(&s, dpi, &text_mask(&block, &s, dpi).unwrap());
            let (_, tip) = on_screen(&s, left, top);
            for side in 0..2 {
                let ox = side * cw + (cw - s.win_w as u32) / 2;
                let oy = row as u32 * ch + (ch - s.win_h as u32) / 2;
                for (i, p) in out.as_chunks::<4>().0.iter().enumerate() {
                    let (px, py) = (
                        ox + i as u32 % s.win_w as u32,
                        oy + i as u32 / s.win_w as u32,
                    );
                    let under = img.get_pixel_mut(px, py);
                    let keep = 255 - p[3] as u32;
                    for c in 0..3 {
                        under[c] = (p[2 - c] as u32 + under[c] as u32 * keep / 255) as u8;
                    }
                }
                // Kuyruğun göstermesi gereken nokta.
                let (mx, my) = (ox as i32 + tip.0 - left, oy as i32 + tip.1 - top);
                for k in 1..4 {
                    img.put_pixel(mx as u32, (my + k) as u32, image::Rgba([230, 60, 60, 255]));
                }
            }
        }
        img.save(path).unwrap();
    }
}
