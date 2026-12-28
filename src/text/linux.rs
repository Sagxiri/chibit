//! Yazı, sistemde kurulu yazı tipinden çizilir.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

use ab_glyph::{Font, FontVec, GlyphId, PxScale, ScaleFont, VariableFont, point};
use fontdb::{Database, Family, Query, Weight};

use crate::stage::Canvas;

/// Sırayla denenir; hiçbiri yoksa sistemin düz yazı tipi.
const FAMILIES: [&str; 7] =
    ["Noto Sans", "Ubuntu", "Cantarell", "Adwaita Sans", "DejaVu Sans", "Liberation Sans", "Open Sans"];

/// Belli boyda bir yazı tipi.
pub(crate) struct Face {
    font: &'static FontVec,
    scale: PxScale,
}

fn load(weight: u16) -> Option<FontVec> {
    static FONTS: OnceLock<Database> = OnceLock::new();
    let fonts = FONTS.get_or_init(|| {
        let mut db = Database::new();
        db.load_system_fonts();
        db
    });
    let mut families: Vec<Family> = FAMILIES.iter().map(|f| Family::Name(f)).collect();
    families.push(Family::SansSerif);
    let id = fonts
        .query(&Query { families: &families, weight: Weight(weight), ..Default::default() })
        .or_else(|| fonts.faces().next().map(|f| f.id))?;
    let mut font = fonts.with_face_data(id, |data, index| FontVec::try_from_vec_and_index(data.to_vec(), index).ok())??;
    // Tek dosyada bütün kalınlıkları taşıyan yazı tiplerinde kalınlık ayrıca seçilir.
    font.set_variation(b"wght", f32::from(weight));
    Some(font)
}

impl Face {
    /// `px`: harf boyu (em), piksel.
    pub(crate) fn new(px: f32, weight: u16) -> Option<Self> {
        // Birkaç kalınlık kullanılır; program boyunca bellekte kalır.
        static LOADED: Mutex<Option<HashMap<u16, Option<&'static FontVec>>>> = Mutex::new(None);
        let mut loaded = LOADED.lock().unwrap_or_else(PoisonError::into_inner);
        let font = (*loaded
            .get_or_insert_default()
            .entry(weight)
            .or_insert_with(|| load(weight).map(|f| &*Box::leak(Box::new(f)))))?;
        let em = font.units_per_em().filter(|u| *u > 0.0)?;
        Some(Face { font, scale: PxScale::from(px * font.height_unscaled() / em) })
    }

    /// Harfler ve soldan uzaklıkları; sonda toplam genişlik.
    fn layout(&self, text: &str) -> (Vec<(GlyphId, f32)>, f32) {
        let font = self.font.as_scaled(self.scale);
        let (mut x, mut last) = (0.0, None);
        let glyphs = text
            .chars()
            .map(|c| {
                let id = font.glyph_id(c);
                x += last.map_or(0.0, |l| font.kern(l, id));
                let at = x;
                x += font.h_advance(id);
                last = Some(id);
                (id, at)
            })
            .collect();
        (glyphs, x)
    }

    pub(crate) fn width(&self, text: &str) -> i32 {
        self.layout(text).1.ceil() as i32
    }

    pub(crate) fn height(&self) -> i32 {
        self.font.as_scaled(self.scale).height().ceil() as i32
    }

    /// Sol üstü (x, y) olan yazının dolu piksellerini `put(x, y, kapsama)` ile verir.
    pub(crate) fn draw(&self, text: &str, x: i32, y: i32, mut put: impl FnMut(i32, i32, u8)) {
        let base = y as f32 + self.font.as_scaled(self.scale).ascent().round();
        for (id, at) in self.layout(text).0 {
            let glyph = id.with_scale_and_position(self.scale, point(x as f32 + at, base));
            let Some(shape) = self.font.outline_glyph(glyph) else { continue };
            let from = shape.px_bounds().min;
            shape.draw(|gx, gy, cover| {
                let cover = (cover.clamp(0.0, 1.0) * 255.0).round() as u8;
                if cover > 0 {
                    put(from.x as i32 + gx as i32, from.y as i32 + gy as i32, cover);
                }
            });
        }
    }
}

pub struct Pen(());

impl Pen {
    pub fn new() -> Option<Self> {
        Face::new(14.0, 400).map(|_| Pen(()))
    }

    pub fn size(&mut self, text: &str, px: i32, weight: i32) -> (i32, i32) {
        Face::new(px as f32, weight as u16).map_or((0, 0), |f| (f.width(text), f.height()))
    }

    /// (x, y): yazının sol üstü, tuval pikseli.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, c: &mut Canvas, text: &str, x: i32, y: i32, px: i32, weight: i32, rgb: [u8; 3]) {
        let Some(face) = Face::new(px as f32, weight as u16) else { return };
        face.draw(text, x, y, |tx, ty, cover| {
            if tx < 0 || ty < 0 || tx >= c.w || ty >= c.h {
                return;
            }
            let (a, i) = (u32::from(cover), ((ty * c.w + tx) * 4) as usize);
            for (k, v) in [rgb[2], rgb[1], rgb[0], 255].into_iter().enumerate() {
                let d = &mut c.px[i + k];
                *d = ((u32::from(v) * a + u32::from(*d) * (255 - a) + 127) / 255) as u8;
            }
        });
    }
}
