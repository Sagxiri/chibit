//! Karakter klasöründen kare sayfasını okur ve kareleri ölçekler.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};

use image::{ImageFormat, ImageReader};

use crate::types::{Anim, Nature, Rise};

const COLS: usize = 8;
const ROWS: usize = 9;
/// Fazladan satırlar isteğe bağlıdır (`Anim::fallback`).
const MAX_ROWS: usize = 17;
const FRAME_W: usize = 192;
const FRAME_H: usize = 208;
const SHEET_W: usize = COLS * FRAME_W;
const SHEET_H: usize = ROWS * FRAME_H;

const MAX_JSON: u64 = 1024 * 1024;
const MAX_IMAGE: u64 = 64 * 1024 * 1024;
/// Bu değerin altındaki alfa görünmez; tıklamayı da yakalamasın diye sıfırlanır.
const MIN_ALPHA: u8 = 3;

pub struct Sheet {
    /// Tüm sayfa, önceden çarpılmış BGRA.
    pixels: Vec<u8>,
    rows: usize,
    /// Önbelleğin ait olduğu kare boyutu (tek ölçek).
    size: (usize, usize),
    cache: HashMap<usize, Vec<u8>>,
}

impl Sheet {
    pub fn load(dir: &Path) -> Result<Sheet, String> {
        let json = read_limited(&dir.join("pet.json"), MAX_JSON, "pet.json")?;
        // Bazı düzenleyiciler dosyanın başına BOM ekler.
        let json = json.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&json);
        let value: serde_json::Value =
            serde_json::from_slice(json).map_err(|e| format!("pet.json çözümlenemedi: {e}"))?;
        let rel = value
            .get("spritesheetPath")
            .and_then(|v| v.as_str())
            .ok_or("pet.json içinde \"spritesheetPath\" metni yok")?;
        let path = safe_join(dir, rel)?;
        let bytes = read_limited(&path, MAX_IMAGE, "Kare sayfası")?;

        // Büyük bir resmi açmadan önce boyutuna bakılır.
        let (w, h) = reader(&bytes)?
            .into_dimensions()
            .map_err(|e| format!("Kare sayfası okunamadı: {e}"))?;
        let rows = h as usize / FRAME_H;
        if w as usize != SHEET_W || !(h as usize).is_multiple_of(FRAME_H) || !(ROWS..=MAX_ROWS).contains(&rows)
        {
            return Err(format!(
                "Kare sayfasının boyutu {SHEET_W}x{SHEET_H} olmalı, bu dosya {w}x{h}"
            ));
        }
        let mut pixels = reader(&bytes)?
            .decode()
            .map_err(|e| format!("Kare sayfası çözülemedi: {e}"))?
            .into_rgba8()
            .into_raw();
        premultiply_bgra(&mut pixels);

        Ok(Sheet {
            pixels,
            rows,
            size: (0, 0),
            cache: HashMap::new(),
        })
    }

    /// Ölçeklenmiş, önceden çarpılmış BGRA; (genişlik, yükseklik, pikseller). Son ölçek önbellekte.
    pub fn frame(&mut self, anim: Anim, frame: usize, scale: f32) -> (i32, i32, &[u8]) {
        let scale = if scale.is_finite() {
            scale.clamp(0.1, 8.0)
        } else {
            1.0
        };
        let w = ((FRAME_W as f32 * scale).round() as usize).max(1);
        let h = ((FRAME_H as f32 * scale).round() as usize).max(1);
        if self.size != (w, h) {
            self.cache = HashMap::new();
            self.size = (w, h);
        }
        let need = anim as usize + anim.frames().div_ceil(COLS);
        let anim = if need <= self.rows {
            anim
        } else {
            anim.fallback()
        };
        let col = frame % anim.frames();
        let row = anim as usize;
        let pixels = &self.pixels;
        let data = self
            .cache
            .entry(row * COLS + col)
            .or_insert_with(|| scale_frame(pixels, col % COLS, row + col / COLS, w, h));
        (w as i32, h as i32, data.as_slice())
    }
}

/// Duruş karesinden kafayı kesip kare simge yapar; düz alfalı BGRA.
pub fn face(sheet: &mut Sheet, side: usize) -> Vec<u8> {
    let (w, h, px) = sheet.frame(Anim::Idle, 0, 1.0);
    let (w, h) = (w as usize, h as usize);
    let solid = |x: usize, y: usize| px[(y * w + x) * 4 + 3] > 40;
    let mut out = vec![0u8; side * side * 4];
    let Some(top) = (0..h).find(|&y| (0..w).any(|x| solid(x, y))) else { return out };
    // Kafa, gövdenin üst yarısındaki en geniş yerdir.
    let head = top..top + (h - top) / 2;
    let used = |x: &usize| head.clone().any(|y| solid(*x, y));
    let (Some(left), Some(right)) = ((0..w).find(used), (0..w).rev().find(used)) else { return out };
    let size = (right + 1 - left).max(1);
    for y in 0..side {
        for x in 0..side {
            // Hedef pikselin altında kalan alanın ortalaması.
            let span = |i: usize| (i * size / side, ((i + 1) * size).div_ceil(side).max(i * size / side + 1));
            let ((x0, x1), (y0, y1)) = (span(x), span(y));
            let (mut sum, mut n) = ([0u32; 4], 0);
            for sy in y0..y1 {
                for sx in x0..x1 {
                    n += 1;
                    if top + sy < h && left + sx < w {
                        let i = ((top + sy) * w + left + sx) * 4;
                        (0..4).for_each(|c| sum[c] += u32::from(px[i + c]));
                    }
                }
            }
            let d = &mut out[(y * side + x) * 4..][..4];
            if sum[3] > 0 {
                (0..3).for_each(|c| d[c] = (sum[c] * 255 / sum[3]).min(255) as u8);
                d[3] = (sum[3] / n) as u8;
            }
        }
    }
    out
}

pub struct Character {
    /// Klasör adı.
    pub id: String,
    pub name: String,
    /// pet.json içindeki `"personality"`: curious, stern, graceful, cheerful veya drowsy.
    pub nature: Nature,
    /// `"jump": "run"`: zıplama karesi yok, havada koşu kareleri kullanılır.
    pub stride: bool,
    /// `"climb": true`: sayfada tırmanma satırları var.
    pub climbs: bool,
    /// `"dance": true`: sayfada özel dans satırları var.
    pub dances: bool,
    /// `"cut": true`: top oyununda topa vurmaz, keser.
    pub cuts: bool,
    /// Yükseğe çıkma biçimi; olağanı iptir.
    pub rise: Rise,
    /// `"greeting"`: menüden seçilince söylediği söz.
    pub greeting: Option<String>,
    /// `"show"`: 10-11. satırlardaki gösterinin menüdeki adı.
    pub show: Option<String>,
    /// `"showing"`: gösteri sürerken menüde yazan durum.
    pub showing: Option<String>,
    /// `"trail"`: uçarken bıraktığı izin iki rengi, `"#rrggbb"`.
    pub trail: Option<[[u8; 3]; 2]>,
}

fn color(text: &str) -> Option<[u8; 3]> {
    let hex = text.strip_prefix('#').filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))?;
    let n = u32::from_str_radix(hex, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

/// Karakter dosyasından gelen, ekranda gösterilecek kısa metin.
fn plain(text: &str, max: usize) -> String {
    text.chars().filter(|c| !c.is_control()).take(max).collect()
}

/// `karakter` klasöründe pet.json bulunan alt klasörler, ada göre sıralı.
pub fn list(root: &Path) -> Vec<Character> {
    let mut found: Vec<Character> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let id = e.file_name().into_string().ok()?;
            let json = read_limited(&e.path().join("pet.json"), MAX_JSON, "pet.json").ok()?;
            let json = json.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&json);
            let value: serde_json::Value = serde_json::from_slice(json).ok()?;
            let name = plain(value.get("displayName").and_then(|v| v.as_str()).unwrap_or(&id), 40);
            let nature = Nature::parse(value.get("personality").and_then(|v| v.as_str()));
            let stride = value.get("jump").and_then(|v| v.as_str()) == Some("run");
            let climbs = value.get("climb").and_then(|v| v.as_bool()) == Some(true);
            let dances = value.get("dance").and_then(|v| v.as_bool()) == Some(true);
            let cuts = value.get("cut").and_then(|v| v.as_bool()) == Some(true);
            let rise = Rise::parse(value.get("rise").and_then(|v| v.as_str()));
            let text = |key: &str, max| {
                value.get(key).and_then(|v| v.as_str()).map(|t| plain(t.trim(), max)).filter(|t| !t.is_empty())
            };
            let (greeting, show, showing) = (text("greeting", 120), text("show", 14), text("showing", 40));
            let trail = value.get("trail").and_then(|v| v.as_array()).and_then(|v| match v.as_slice() {
                [a, b] => Some([color(a.as_str()?)?, color(b.as_str()?)?]),
                _ => None,
            });
            Some(Character { id, name, nature, stride, climbs, dances, cuts, rise, greeting, show, showing, trail })
        })
        .collect();
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

fn reader(bytes: &[u8]) -> Result<ImageReader<Cursor<&[u8]>>, String> {
    let r = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| format!("Kare sayfası okunamadı: {e}"))?;
    match r.format() {
        Some(ImageFormat::Png | ImageFormat::WebP) => Ok(r),
        _ => Err("Kare sayfası webp veya png olmalı".into()),
    }
}

fn read_limited(path: &Path, max: u64, what: &str) -> Result<Vec<u8>, String> {
    let file =
        File::open(path).map_err(|e| format!("{what} açılamadı ({}): {e}", path.display()))?;
    let mut buf = Vec::new();
    file.take(max + 1)
        .read_to_end(&mut buf)
        .map_err(|e| format!("{what} okunamadı: {e}"))?;
    if buf.len() as u64 > max {
        return Err(format!("{what} çok büyük"));
    }
    Ok(buf)
}

/// pet.json güvenilmez: yol karakter klasörünün içinde kalmalı.
fn safe_join(dir: &Path, rel: &str) -> Result<PathBuf, String> {
    let outside = || format!("\"spritesheetPath\" karakter klasörünün dışını gösteriyor: {rel}");
    let path = Path::new(rel);
    let plain = path
        .components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
        // Windows yolu Linux'ta sıradan bir ad sayılır; orada da kabul edilmez.
        && (cfg!(windows) || !rel.contains('\\'));
    // ':' sürücü harfi ve gizli veri akışı yollarını da kapatır.
    if rel.is_empty() || rel.contains(':') || !plain {
        return Err(outside());
    }
    let base = dir
        .canonicalize()
        .map_err(|e| format!("Karakter klasörü açılamadı: {e}"))?;
    let full = dir
        .join(path)
        .canonicalize()
        .map_err(|e| format!("Kare sayfası bulunamadı ({rel}): {e}"))?;
    // Klasör içindeki bağlantılar (symlink/junction) dışarı çıkabilir.
    if !full.starts_with(&base) || !full.is_file() {
        return Err(outside());
    }
    Ok(full)
}

/// RGBA (düz alfa) -> BGRA (önceden çarpılmış).
fn premultiply_bgra(pixels: &mut [u8]) {
    for p in pixels.as_chunks_mut::<4>().0 {
        let a = u32::from(p[3]);
        let mul = |c: u8| ((u32::from(c) * a + 127) / 255) as u8;
        let (r, g, b) = (mul(p[0]), mul(p[1]), mul(p[2]));
        p[0] = b;
        p[1] = g;
        p[2] = r;
    }
}

/// Mitchell-Netravali süzgeci (B = C = 1/3): keskin ama halkalanması az.
fn mitchell(x: f32) -> f32 {
    let x = x.abs();
    if x < 1.0 {
        (7.0 * x * x * x - 12.0 * x * x + 16.0 / 3.0) / 6.0
    } else if x < 2.0 {
        (-7.0 / 3.0 * x * x * x + 12.0 * x * x - 20.0 * x + 32.0 / 3.0) / 6.0
    } else {
        0.0
    }
}

/// Her hedef piksel için (ilk kaynak indisi, ağırlıklar). Kenarlar kare içinde kalır.
fn weights(src: usize, dst: usize) -> Vec<(usize, Vec<f32>)> {
    let ratio = src as f32 / dst as f32;
    let filter = ratio.max(1.0);
    let last = src as isize - 1;
    (0..dst)
        .map(|i| {
            let center = (i as f32 + 0.5) * ratio - 0.5;
            let lo = (center - 2.0 * filter).ceil() as isize;
            let hi = (center + 2.0 * filter).floor() as isize;
            let start = lo.clamp(0, last);
            let end = hi.clamp(0, last);
            let mut w = vec![0.0f32; (end - start + 1) as usize];
            for j in lo..=hi {
                w[(j.clamp(0, last) - start) as usize] += mitchell((j as f32 - center) / filter);
            }
            let sum: f32 = w.iter().sum();
            w.iter_mut().for_each(|v| *v /= sum);
            (start as usize, w)
        })
        .collect()
}

/// Yalnız istenen karenin piksellerini okur; komşu kareden sızma olmaz.
fn scale_frame(sheet: &[u8], col: usize, row: usize, w: usize, h: usize) -> Vec<u8> {
    let offset = |x: usize, y: usize| ((row * FRAME_H + y) * SHEET_W + col * FRAME_W + x) * 4;
    if (w, h) == (FRAME_W, FRAME_H) {
        let mut out = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            out.extend_from_slice(&sheet[offset(0, y)..offset(0, y) + w * 4]);
        }
        out.as_chunks_mut::<4>()
            .0
            .iter_mut()
            .filter(|p| p[3] < MIN_ALPHA)
            .for_each(|p| p.fill(0));
        return out;
    }

    let wx = weights(FRAME_W, w);
    let wy = weights(FRAME_H, h);

    let mut tmp = vec![[0.0f32; 4]; w * FRAME_H];
    for y in 0..FRAME_H {
        for (x, (start, ws)) in wx.iter().enumerate() {
            let acc = &mut tmp[y * w + x];
            for (k, &wt) in ws.iter().enumerate() {
                let i = offset(start + k, y);
                for c in 0..4 {
                    acc[c] += wt * f32::from(sheet[i + c]);
                }
            }
        }
    }

    let mut out = vec![0u8; w * h * 4];
    for (y, (start, ws)) in wy.iter().enumerate() {
        for x in 0..w {
            let mut acc = [0.0f32; 4];
            for (k, &wt) in ws.iter().enumerate() {
                let s = &tmp[(start + k) * w + x];
                for c in 0..4 {
                    acc[c] += wt * s[c];
                }
            }
            let a = acc[3].round().clamp(0.0, 255.0) as u8;
            if a < MIN_ALPHA {
                continue;
            }
            let p = &mut out[(y * w + x) * 4..(y * w + x) * 4 + 4];
            for c in 0..3 {
                // Süzgecin taşması rengi alfanın üstüne çıkarmasın (açık hale olur).
                p[c] = acc[c].round().clamp(0.0, f32::from(a)) as u8;
            }
            p[3] = a;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};
    use std::fs;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("karakter-sprite-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn write_pet(dir: &Path, sheet: &str) {
        let json = serde_json::json!({ "spritesheetPath": sheet });
        fs::write(dir.join("pet.json"), json.to_string()).unwrap();
    }

    /// İlk karede kırmızı kare (şeffaf alanın rengi beyaz), sağ komşusu dolu yeşil.
    fn sample() -> RgbaImage {
        RgbaImage::from_fn(SHEET_W as u32, SHEET_H as u32, |x, y| {
            if y < 208 && (192..384).contains(&x) {
                Rgba([0, 255, 0, 255])
            } else if (60..192).contains(&x) && (60..150).contains(&y) {
                Rgba([200, 0, 0, 255])
            } else {
                Rgba([255, 255, 255, 0])
            }
        })
    }

    #[test]
    fn loads_scales_without_halo_or_bleed() {
        let d = temp("ok");
        sample().save(d.join("sheet.png")).unwrap();
        write_pet(&d, "sheet.png");
        let mut sheet = Sheet::load(&d).unwrap();
        for scale in [0.5, 0.77, 1.0, 1.5, 2.3] {
            let (w, h, px) = sheet.frame(Anim::Idle, 0, scale);
            assert_eq!(px.len(), (w * h * 4) as usize);
            let mut opaque = 0;
            for p in px.as_chunks::<4>().0 {
                // Ne beyaz hale ne de yandaki karenin yeşili.
                assert_eq!((p[0], p[1]), (0, 0), "ölçek {scale}");
                assert!(p[2] <= p[3]);
                opaque += usize::from(p[3] == 255);
            }
            assert!(opaque > 0);
        }
        assert_eq!(sheet.cache.len(), 1);
        let (w, h, _) = sheet.frame(Anim::Wave, 9, 0.5);
        assert_eq!((w, h), (96, 104));
    }

    #[test]
    fn face_is_square_and_visible() {
        let d = temp("yuz");
        sample().save(d.join("sheet.png")).unwrap();
        write_pet(&d, "sheet.png");
        let icon = face(&mut Sheet::load(&d).unwrap(), 32);
        assert_eq!(icon.len(), 32 * 32 * 4);
        // Kırmızı kare simgeyi üstten doldurur; renk alfayla karartılmaz.
        assert_eq!(icon[..4], [0, 0, 200, 255]);
    }

    /// Simgeye bakmak için: ORNEK_KLASOR=klasör cargo test --lib ornek_simge -- --ignored
    #[test]
    #[ignore]
    fn ornek_simge() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("karakter");
        for c in list(&root) {
            let mut px = face(&mut Sheet::load(&root.join(&c.id)).unwrap(), 32);
            px.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
            let path = Path::new(&std::env::var("ORNEK_KLASOR").unwrap()).join(format!("simge-{}.png", c.id));
            RgbaImage::from_raw(32, 32, px).unwrap().save(path).unwrap();
        }
    }

    #[test]
    fn lists_only_character_folders() {
        let d = temp("liste");
        for (id, json) in [("b", "{\"displayName\":\"Zeynep\"}"), ("c", "{}"), ("a", "bozuk")] {
            fs::create_dir_all(d.join(id)).unwrap();
            fs::write(d.join(id).join("pet.json"), json).unwrap();
        }
        fs::create_dir_all(d.join("bos")).unwrap();
        let got: Vec<_> = list(&d).into_iter().map(|c| (c.id, c.name)).collect();
        assert_eq!(
            got,
            [("b".into(), "Zeynep".into()), ("c".into(), "c".to_string())]
        );
        assert!(list(&d.join("yok")).is_empty());
    }

    #[test]
    fn reads_the_greeting() {
        let d = temp("karsilama");
        let long = format!("{{\"greeting\":\"{}\"}}", "a".repeat(500));
        for (id, json) in [("a", "{\"greeting\":\" Selam\\n! \"}"), ("b", "{\"greeting\":\"  \"}"), ("c", "{\"greeting\":5}"), ("d", &long)] {
            fs::create_dir_all(d.join(id)).unwrap();
            fs::write(d.join(id).join("pet.json"), json).unwrap();
        }
        let got: Vec<_> = list(&d).into_iter().map(|c| c.greeting).collect();
        assert_eq!(got, [Some("Selam!".into()), None, None, Some("a".repeat(120))]);
    }

    #[test]
    fn reads_the_show_and_the_trail() {
        let d = temp("gosteri");
        for (id, json) in [
            ("a", r##"{"show":"Yemek ye","showing":"Yemek yiyor","trail":["#F6d25c","#3fb87a"]}"##),
            ("b", r##"{"show":"On dört harften uzun","trail":["#fff","#3fb87a"]}"##),
            ("c", r##"{"show":7,"trail":["#3fb87a"]}"##),
            ("d", r##"{"trail":["#+12345","#3fb87a"]}"##),
        ] {
            fs::create_dir_all(d.join(id)).unwrap();
            fs::write(d.join(id).join("pet.json"), json).unwrap();
        }
        let c = list(&d);
        assert_eq!((c[0].show.as_deref(), c[0].showing.as_deref()), (Some("Yemek ye"), Some("Yemek yiyor")));
        assert_eq!(c[0].trail, Some([[246, 210, 92], [63, 184, 122]]));
        assert_eq!(c[1].show.as_ref().unwrap().chars().count(), 14);
        assert!(c[1..].iter().all(|c| c.trail.is_none()) && c[2].show.is_none());
    }

    #[test]
    fn bundled_characters_have_every_frame() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("karakter");
        for c in list(&root) {
            let mut sheet = Sheet::load(&root.join(&c.id)).unwrap();
            let mut anims = vec![
                Anim::Idle,
                Anim::RunRight,
                Anim::RunLeft,
                Anim::Wave,
                Anim::Jump,
                Anim::Sit,
                Anim::Talk,
                Anim::Play,
                Anim::Think,
                Anim::Doll,
                Anim::Dash,
            ];
            if c.climbs {
                anims.push(Anim::ClimbRight);
                anims.push(Anim::ClimbLeft);
            }
            if c.dances {
                anims.push(Anim::Dance);
            }
            for anim in anims {
                let need = anim as usize + anim.frames().div_ceil(COLS);
                assert!(need <= sheet.rows, "{} {anim:?}: satır eksik ({need} > {})", c.id, sheet.rows);
                for f in 0..anim.frames() {
                    let (_, _, px) = sheet.frame(anim, f, 0.25);
                    let seen = px.as_chunks::<4>().0.iter().filter(|p| p[3] > 128).count();
                    assert!(seen > 100, "{} {anim:?} {f}: boş kare", c.id);
                }
            }
        }
    }

    #[test]
    fn rejects_wrong_size() {
        let d = temp("boyut");
        RgbaImage::new(192, 208).save(d.join("s.png")).unwrap();
        write_pet(&d, "s.png");
        let e = Sheet::load(&d).err().unwrap();
        assert!(e.contains("1536x1872") && e.contains("192x208"), "{e}");
    }

    #[test]
    fn rejects_paths_outside_folder() {
        let root = temp("kacis");
        let d = root.join("pet");
        fs::create_dir_all(&d).unwrap();
        fs::write(root.join("x.png"), b"x").unwrap();
        let abs = root.join("x.png").to_string_lossy().into_owned();
        for bad in [
            "../x.png",
            "..\\x.png",
            "a/../../x.png",
            "/x.png",
            "\\\\s\\p\\x.png",
            "C:x.png",
            "",
            abs.as_str(),
        ] {
            write_pet(&d, bad);
            let e = Sheet::load(&d).err().unwrap();
            assert!(e.contains("dışını"), "{bad}: {e}");
        }
    }

    #[test]
    fn rejects_bad_json() {
        let d = temp("json");
        fs::write(d.join("pet.json"), "{").unwrap();
        assert!(Sheet::load(&d).is_err());
        fs::write(d.join("pet.json"), "{\"spritesheetPath\":5}").unwrap();
        assert!(Sheet::load(&d).is_err());
    }
}
