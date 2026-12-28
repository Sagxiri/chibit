//! Masaüstü simgelerinin yeri ve açık klasör pencereleri (Windows'un kendi kabuk arayüzü).
//! Yalnız simgenin ekrandaki yeri değişir; hiçbir dosya taşınmaz, açılmaz veya silinmez.
//! Gezgin takılırsa karakter donmasın diye ayrı iş parçacığında çalışır.
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::types::Rect;

#[cfg(windows)]
mod win;
#[cfg(windows)]
pub use win::{Desktop, is_open_desktop};
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::Desktop;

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
