//! Karakteri, gölgesini, izini ve klasör sahnesini tek tuvalde birleştirir.

use std::collections::VecDeque;

use crate::desktop::Image;
use crate::effects::Effects;
use crate::motion::{Look, Scene, enter_scene, leave_scene};
use crate::sprite::Sheet;
use crate::stage::{Affine, Canvas, Picture};
use crate::toys::Placed;
use crate::types::{Act, Anim, Pose, Ride, Rise, Rope};

/// Ayakların karedeki yüksekliği (208 üzerinden).
const FOOT: f32 = 203.0;
/// Klasör resminde ön kapağın başladığı yer.
const FLAP: f32 = 0.49;

/// Bulutun pikselleri; 'a': açık, 'b': gölge. Karakterin pikselleriyle aynı boydadır.
const CLOUD: [&str; 9] = [
    ".......aaaaa............",
    ".....aaaaaaaaa..aaaa....",
    "...aaaaaaaaaaaaaaaaaaa..",
    "..aaaaaaaaaaaaaaaaaaaaa.",
    ".aaaaaaaaaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaaaaaaaaaa",
    "abbaaabbbaaaabbbaaaabbba",
    ".bbbbbbbbbbbbbbbbbbbbbb.",
    "...bbbb..bbbbbb..bbbb...",
];
const PAD: [&str; 3] = [
    ".a..aaaaa..a.",
    "aabbbbbbbbbaa",
    "..aaaaaaaaa..",
];
/// Süzülme halkası; iki rengi `Painter::glide` verir.
const RING: [&str; 3] = [
    "..bbbbbbbb..",
    "bbaaaaaaaabb",
    "..bbbbbbbb..",
];

/// Girilen veya çıkılan klasörün resmi, ortası ve kenarı.
#[derive(Clone, Copy)]
pub struct FolderView<'a> {
    pub image: &'a Image,
    pub center: (f32, f32),
    pub side: f32,
}

#[derive(Default)]
pub struct Painter {
    pub canvas: Canvas,
    /// Süzülme halkasının ve izinin renkleri; yoksa mavi ve çivit.
    pub glide: Option<[[u8; 3]; 2]>,
    trail: VecDeque<Affine>,
    key: Vec<i32>,
}

impl Painter {
    /// Sonraki `paint` ne olursa olsun yeniden çizer.
    pub fn reset(&mut self) {
        self.key.clear();
        self.trail.clear();
    }

    /// Görüntü değiştiyse tuvali yeniler ve `true` döner. `s`: ekran pikseli / kare birimi.
    pub fn paint(&mut self, sheet: &mut Sheet, pose: &Pose, look: &Look, folder: Option<FolderView>, effects: &Effects, s: f32) -> bool {
        let scene = pose.folder.zip(folder).map(|(f, v)| {
            let unit = v.side / s;
            (if f.leaving { leave_scene(f.t, unit) } else { enter_scene(f.t, unit) }, v)
        });
        let (w, h, _) = sheet.frame(pose.anim, pose.frame, s);
        let (w, h) = (w as f32, h as f32);
        let base = Affine::shift(-w * 0.5, -h * FOOT / 208.0);
        let around = |y: f32, a: Affine| Affine::shift(0.0, y).after(a).after(Affine::shift(0.0, -y));
        let (m, clip, alpha) = match &scene {
            Some((c, v)) => {
                let y = 1.0 - c.stretch;
                let m = Affine::shift(v.center.0, v.center.1 + c.y * s)
                    .after(Affine::turn(c.lean))
                    .after(Affine::scale(c.size / y.sqrt(), c.size * y))
;
                let floor = v.center.1 + 0.28 * v.side * c.folder;
                (m, c.behind.then_some(floor), if c.hidden { 0.0 } else { 1.0 })
            }
            None => {
                // Hamle kareleri sağa bakar.
                let flip = if pose.anim == Anim::Dash && pose.dir < 0.0 { -1.0 } else { 1.0 };
                let m = Affine::shift(pose.x, pose.y - look.lift * s + look.sink * 186.0 * s)
                    .after(Affine::turn(look.lean))
                    .after(Affine::scale(look.sx * flip, look.sy))
                    .after(around(-170.0 * s, Affine::turn(-look.hang)));
                (m, (look.sink > 0.0).then_some(pose.y), look.alpha)
            }
        };
        let m = m.after(base);
        let glide = matches!(pose.act, Act::Ride(Rise::Glide, k) if (0.22..0.86).contains(&k));
        let ghosts = scene.is_none() && (glide || matches!(pose.act, Act::Lunge(k) if (0.28..0.7).contains(&k)));
        if ghosts {
            self.trail.push_front(m);
            self.trail.truncate(7);
        } else {
            self.trail.pop_back();
        }

        let mut key: Vec<i32> = [m.a, m.b, m.c, m.d].iter().map(|v| (v * 160.0).round() as i32).collect();
        key.extend([m.x, m.y].iter().map(|v| (v * 2.0).round() as i32));
        key.extend([
            pose.anim as i32,
            pose.frame as i32,
            effects.version() as i32,
            self.trail.len() as i32,
            clip.map_or(-1, |c| c as i32),
        ]);
        if let Some((c, _)) = &scene {
            key.extend([c.folder * 200.0, c.folder_angle * 200.0, c.folder_squash * 200.0].map(|v| v as i32));
        }
        if let Some(r) = &pose.ride {
            key.extend([(r.k * 2000.0) as i32, (r.glow * 100.0) as i32, pose.dir as i32]);
        }
        if key == self.key {
            return false;
        }
        self.key = key;

        // Pay: dönen kollar, toz ve başın üstündeki simgeler.
        let (side, up, down) = if scene.is_some() { (190.0, 460.0, 120.0) } else { (170.0, 300.0, match pose.ride {
            Some(_) => 210.0,
            None if ghosts => 110.0,
            None => 34.0,
        }) };
        let (left, top) = ((pose.x - side * s).floor(), (pose.y - up * s).floor());
        self.canvas.reset(left as i32, top as i32, (2.0 * side * s).ceil() as i32, ((up + down) * s).ceil() as i32);

        if scene.is_none() && look.sink <= 0.0 && !matches!(pose.act, Act::Air | Act::Held | Act::Climb(_) | Act::Ride(..)) {
            let k = pose.size * (1.0 - look.lift / 40.0).max(0.4);
            self.canvas.blob(pose.x, pose.y, 46.0 * s * k * look.sx.abs().max(0.5), 7.0 * s * k, [20, 18, 30], 0.34, 0.9);
        }
        if let Some((c, v)) = &scene {
            self.folder(c, v, 0.0);
        }
        if let Some(r) = &pose.ride {
            self.ride(r, pose, 0, s);
        }
        let (fw, fh, px) = sheet.frame(pose.anim, pose.frame, s);
        let pic = Picture { w: fw, h: fh, px };
        for (i, a) in [(6, 0.10), (4, 0.18), (2, 0.28)] {
            if let Some(old) = self.trail.get(i) {
                self.canvas.draw(pic, *old, if glide { a * 0.6 } else { a }, clip);
            }
        }
        self.canvas.draw(pic, m, alpha, clip);
        if let Some((c, v)) = &scene
            && c.behind
        {
            self.folder(c, v, FLAP);
        }
        if let Some(r) = pose.ride.as_ref().filter(|r| r.rise == Rise::Cloud) {
            // Bulutun önü ayakları örter.
            self.ride(r, pose, 5, s);
        }
        effects.paint(&mut self.canvas, pose.x, pose.y, s);
        true
    }

    /// Yolculukta altındaki basamaklar, bulut veya süzülme halkası. `from`: bulutun ilk çizilen satırı.
    fn ride(&mut self, r: &Ride, pose: &Pose, from: usize, s: f32) {
        let u = 6.0 * s;
        let c = &mut self.canvas;
        match r.rise {
            Rise::Cloud => {
                let size = u * (0.35 + 0.65 * r.glow);
                let top = pose.y - 2.0 * size;
                if from == 0 && r.glow > 0.05 {
                    let phase = r.k * std::f32::consts::TAU * 3.0;
                    for i in 0..3 {
                        let a = phase + i as f32 * (std::f32::consts::TAU / 3.0);
                        let sx = pose.x + a.cos() * 78.0 * s;
                        let sy = pose.y - 98.0 * s + a.sin() * 34.0 * s;
                        let tw = 0.45 + 0.55 * (r.k * 28.0 + i as f32 * 2.1).sin().abs();
                        let alpha = (r.glow * tw).clamp(0.0, 1.0);
                        let star = u * if tw > 0.72 { 1.0 } else { 0.75 };
                        c.slab(sx, sy, star, star, 0.0, [255, 224, 128], alpha);
                        if tw > 0.72 {
                            c.slab(sx - star, sy, star * 0.5, star * 0.5, 0.0, [255, 244, 196], alpha * 0.85);
                            c.slab(sx + star, sy, star * 0.5, star * 0.5, 0.0, [255, 244, 196], alpha * 0.85);
                            c.slab(sx, sy - star, star * 0.5, star * 0.5, 0.0, [255, 244, 196], alpha * 0.85);
                            c.slab(sx, sy + star, star * 0.5, star * 0.5, 0.0, [255, 244, 196], alpha * 0.85);
                        }
                    }
                }
                pixels(c, &CLOUD[from..], (pose.x, top + from as f32 * size), size, [[250, 251, 255], [203, 212, 240]], r.glow.min(1.0) * 0.97);
            }
            Rise::Steps => {
                for (x, y, light) in r.pads {
                    if light > 0.02 {
                        c.blob(x, y + u, 50.0 * s, 14.0 * s, [90, 210, 245], 0.34 * light, 1.0);
                        pixels(c, &PAD, (x, y), u, [[72, 206, 238], [220, 252, 255]], light);
                    }
                }
            }
            Rise::Glide => {
                let [light, dark] = self.glide.unwrap_or([[118, 232, 255], [44, 34, 88]]);
                let in_flight = (0.16..0.88).contains(&r.k);
                let strength = r.glow.max(if in_flight { 0.85 } else { 0.0 });
                if strength > 0.02 {
                    let lift = if in_flight { 4.0 * s } else { 0.0 };
                    let ry = pose.y - lift;
                    c.blob(pose.x, ry + 6.0 * s, 72.0 * s * strength, 14.0 * s * strength, dark, 0.50 * strength, 0.95);
                    c.blob(pose.x, ry + 4.0 * s, 48.0 * s * strength, 9.0 * s * strength, light, 0.55 * strength, 0.95);
                    let ring_u = u * (0.75 + 0.25 * strength);
                    pixels(c, &RING, (pose.x, ry - ring_u * 0.35), ring_u, [light, dark], (strength * 0.92).min(1.0));
                }
                if in_flight {
                    let back = if pose.dir < 0.0 { 1.0 } else { -1.0 };
                    for i in 0..4 {
                        let phase = (r.k * 10.0 + i as f32 * 0.27).fract();
                        let mx = pose.x + back * (34.0 + phase * 96.0) * s;
                        let my = pose.y - (32.0 + i as f32 * 30.0) * s + (phase * 6.28 + i as f32).sin() * 10.0 * s;
                        let a = (1.0 - phase) * 0.9;
                        let rgb = if i % 2 == 0 { light } else { dark };
                        c.slab(mx, my, u, u, 0.0, rgb, a);
                    }
                }
            }
            _ => {
                if r.glow > 0.02 {
                    c.blob(pose.x, pose.y + 12.0 * s, 62.0 * s * r.glow, 11.0 * s * r.glow, [168, 196, 255], 0.55 * r.glow, 0.9);
                }
            }
        }
    }

    /// Klasörü çizer; `from`: resmin bu oranından aşağısı (ön kapak).
    fn folder(&mut self, c: &Scene, v: &FolderView, from: f32) {
        let hem = 0.32 * v.side;
        let m = Affine::shift(v.center.0, v.center.1)
            .after(Affine::turn(c.folder_angle))
            .after(Affine::scale(c.folder, c.folder))
            .after(Affine::shift(0.0, hem))
            .after(Affine::scale(1.0 + 0.5 * c.folder_squash, 1.0 - c.folder_squash))
            .after(Affine::shift(0.0, -hem));
        draw_image(&mut self.canvas, v.image, m, v.side, from);
    }
}

/// Harflerle verilmiş küçük resmi basar; `at`: üst kenarının ortası, `u`: bir pikselin kenarı.
fn pixels(c: &mut Canvas, rows: &[&str], at: (f32, f32), u: f32, rgb: [[u8; 3]; 2], alpha: f32) {
    for (y, row) in rows.iter().enumerate() {
        let (b, w) = (row.as_bytes(), row.len());
        let mut x = 0;
        while x < w {
            let run = b[x..].iter().take_while(|v| **v == b[x]).count();
            if b[x] != b'.' {
                let mid = at.0 + (x as f32 + run as f32 * 0.5 - w as f32 * 0.5) * u;
                c.slab(mid, at.1 + (y as f32 + 0.5) * u, run as f32 * u, u, 0.0, rgb[usize::from(b[x] == b'b')], alpha);
            }
            x += run;
        }
    }
}

/// Resmi, ortası dönüşümün başlangıcına gelecek ve kenarı `side` olacak biçimde çizer.
fn draw_image(c: &mut Canvas, i: &Image, m: Affine, side: f32, from: f32) {
    let k = side / i.w.max(i.h).max(1) as f32;
    let row = (i.h as f32 * from) as i32;
    let start = (row * i.w * 4) as usize;
    if i.px.len() <= start {
        return;
    }
    let m = m
        .after(Affine::scale(k, k))
        .after(Affine::shift(-i.w as f32 * 0.5, -i.h as f32 * 0.5 + row as f32));
    c.draw(Picture { w: i.w, h: i.h - row, px: &i.px[start..] }, m, 1.0, None);
}

/// Taşınan simge veya top: tek resim, kendi küçük tuvalinde.
pub fn paint_image(c: &mut Canvas, image: &Image, p: &Placed) {
    let half = p.side * 0.95 + 2.0;
    let edge = (half * 2.0).ceil() as i32;
    c.reset((p.x - half).floor() as i32, (p.y - half).floor() as i32, edge, edge);
    let (sx, sy) = (1.0 + 0.6 * p.squash, 1.0 - p.squash.min(0.6));
    // Ezilince tabanı yerinde kalır.
    let hem = p.side * 0.5;
    let m = Affine::shift(p.x, p.y + hem)
        .after(Affine::scale(sx, sy))
        .after(Affine::shift(0.0, -hem))
        .after(Affine::turn(p.angle));
    draw_image(c, image, m, p.side, 0.0);
}

/// İpi piksel örgüsü olarak çizer. `hand`: atarken ipin elden çıktığı yer.
pub fn paint_rope(c: &mut Canvas, r: &Rope, hand: f32, clock: f32, s: f32) {
    let u = (6.0 * s).round().max(2.0);
    let (left, top) = (r.x - 5.0 * u, r.top - 3.0 * u);
    c.reset(left.floor() as i32, top.floor() as i32, (10.0 * u) as i32, (r.bottom - top + u).max(1.0) as i32);
    let tip = hand + (r.top - hand) * r.reach;
    let len = (r.bottom - r.top).max(1.0);
    let mut i = ((r.bottom - tip) / u) as i32;
    while i >= 0 {
        let y = tip + i as f32 * u;
        let k = ((y - r.top) / len).clamp(0.0, 1.0);
        // Uca doğru biraz savrulur; pikseller ızgarada kalır.
        let sway = ((clock * 3.1 + k * 3.0).sin() * k * k * 1.6).round() * u;
        let twist = if (y / u) as i32 % 4 < 2 { -0.5 } else { 0.5 } * u;
        let rgb = if (y / u) as i32 % 2 == 0 { [214, 74, 66] } else { [248, 214, 140] };
        c.slab(r.x + sway, y, 2.0 * u, u, 0.0, [84, 26, 34], 1.0);
        c.slab(r.x + sway + twist, y, u, u, 0.0, rgb, 1.0);
        i -= 1;
    }
    // Uçtaki pirinç kanca.
    c.slab(r.x, tip, 4.0 * u, u, 0.0, [255, 209, 102], 1.0);
    c.slab(r.x - 1.5 * u, tip + u, u, u, 0.0, [214, 150, 60], 1.0);
    c.slab(r.x + 1.5 * u, tip + u, u, u, 0.0, [214, 150, 60], 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::{ENTER_SECS, LEAVE_SECS, Motion};
    use crate::types::Folder;
    use std::path::Path;

    fn folder_image() -> Image {
        // Üstte sekmesi olan sarı klasör.
        let mut px = vec![0u8; 192 * 192 * 4];
        for y in 25..157usize {
            for x in 12..183usize {
                if y > 40 || x < 80 {
                    let v = if y > 94 { [90, 214, 255, 255] } else { [30, 160, 235, 255] };
                    px[(y * 192 + x) * 4..][..4].copy_from_slice(&v);
                }
            }
        }
        Image { w: 192, h: 192, px, top: 0.13 }
    }

    fn sheet() -> Option<Sheet> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("karakter");
        crate::sprite::list(&root).iter().find(|c| c.id == "chiori").and_then(|c| Sheet::load(&root.join(&c.id)).ok())
    }

    #[test]
    fn still_picture_is_not_redrawn() {
        let Some(mut sheet) = sheet() else { return };
        let (mut p, e) = (Painter::default(), Effects::default());
        let mut pose = Pose::at(500.0, 900.0, Anim::Idle);
        assert!(p.paint(&mut sheet, &pose, &Look::default(), None, &e, 0.7));
        assert!(!p.paint(&mut sheet, &pose, &Look::default(), None, &e, 0.7));
        pose.x += 1.0;
        assert!(p.paint(&mut sheet, &pose, &Look::default(), None, &e, 0.7));
        // Saklanırken zemin çizgisinin altına taşmaz.
        let look = Look { sink: 0.5, ..Look::default() };
        assert!(p.paint(&mut sheet, &pose, &look, None, &e, 0.7));
        let row = ((900 - p.canvas.top) * p.canvas.w * 4) as usize;
        assert!(p.canvas.px[row..].iter().all(|b| *b == 0) && p.canvas.px[..row].iter().any(|b| *b > 0));
    }

    #[test]
    fn rides_draw_their_props() {
        let Some(mut sheet) = sheet() else { return };
        let count = |rise: Rise, sheet: &mut Sheet| {
            let mut p = Painter::default();
            let mut pose = Pose::at(500.0, 900.0, Anim::Idle);
            pose.act = Act::Ride(rise, 0.1);
            pose.ride = Some(Ride { rise, k: 0.1, glow: 1.0, pads: [(500.0, 900.0, 1.0), (520.0, 800.0, 0.5), (0.0, 0.0, 0.0)] });
            assert!(p.paint(sheet, &pose, &Look::default(), None, &Effects::default(), 0.9));
            // Ayakların altındaki dolu pikseller.
            let row = ((902 - p.canvas.top) * p.canvas.w * 4) as usize;
            p.canvas.px[row..].as_chunks::<4>().0.iter().filter(|q| q[3] > 30).count()
        };
        for (rise, least) in [(Rise::Cloud, 2500), (Rise::Steps, 400), (Rise::Glide, 200)] {
            let n = count(rise, &mut sheet);
            assert!(n > least, "{rise:?} {n}");
        }
        assert!(
            CLOUD.iter().all(|r| r.len() == CLOUD[0].len())
                && PAD.iter().all(|r| r.len() == PAD[0].len())
                && RING.iter().all(|r| r.len() == RING[0].len())
        );
    }

    /// Gözle bakmak için: ORNEK_KLASOR=klasör cargo test --lib ornek_film -- --ignored
    #[test]
    #[ignore]
    fn ornek_film() {
        let dir = std::env::var("ORNEK_KLASOR").unwrap();
        // ORNEK_KARAKTER verilmezse chiori.
        let id = std::env::var("ORNEK_KARAKTER").unwrap_or("chiori".into());
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("karakter");
        let who = crate::sprite::list(&root).into_iter().find(|c| c.id == id).unwrap();
        let mut sheet = Sheet::load(&root.join(&id)).unwrap();
        let image = folder_image();
        let s = 0.9;
        let (cw, ch) = (360u32, 560u32);
        let save = |name: &str, frames: Vec<Canvas>| {
            let n = frames.len() as u32;
            let mut out = image::RgbaImage::from_pixel(cw * n.min(8), ch * n.div_ceil(8), image::Rgba([120, 130, 140, 255]));
            for (i, c) in frames.iter().enumerate() {
                let (ox, oy) = (i as u32 % 8 * cw, i as u32 / 8 * ch);
                for y in 0..c.h.min(ch as i32) {
                    for x in 0..c.w.min(cw as i32) {
                        let p = &c.px[((y * c.w + x) * 4) as usize..][..4];
                        // Farklı boydaki tuvaller tabandan hizalanır.
                        let ty = oy + (ch as i32 - c.h).max(0) as u32 + y as u32;
                        let d = out.get_pixel_mut(ox + x as u32, ty);
                        for k in 0..3 {
                            d[k] = p[2 - k] + (u32::from(d[k]) * (255 - u32::from(p[3])) / 255) as u8;
                        }
                    }
                }
            }
            out.save(format!("{dir}/{name}.png")).unwrap();
        };
        let copy = |c: &Canvas| Canvas { w: c.w, h: c.h, left: c.left, top: c.top, px: c.px.clone() };

        for (name, leaving, secs) in [("gir", false, ENTER_SECS), ("cik", true, LEAVE_SECS)] {
            let (mut p, mut e, mut frames) = (Painter::default(), Effects::default(), Vec::new());
            let mut burst = false;
            for i in 0..(secs * 60.0) as u32 {
                let t = i as f32 / 60.0;
                let mut pose = Pose::at(500.0, 900.0 - 0.37 * 78.0 * s, Anim::Jump);
                pose.frame = if t < 0.4 { 0 } else { 1 };
                pose.folder = Some(Folder { icon: 1, t, leaving });
                let c = if leaving { leave_scene(t, 78.0) } else { enter_scene(t, 78.0) };
                if c.burst && !burst {
                    burst = true;
                    e.papers(500.0, 880.0, s, 14);
                }
                e.update(1.0 / 60.0, false);
                let v = FolderView { image: &image, center: (500.0, 900.0), side: 78.0 * s };
                p.paint(&mut sheet, &pose, &Look::default(), Some(v), &e, s);
                if i % ((secs * 60.0) as u32 / 16) == 0 && frames.len() < 16 {
                    frames.push(copy(&p.canvas));
                }
            }
            save(name, frames);
        }

        // Gerçek beyinle, sabit kameradan bir zıplama ve bir tırmanış.
        use crate::brain::Brain;
        use crate::types::{Rect, Surface, World};
        for (name, y, every, count) in [("zipla", 1030.0, 4, 24), ("tirman", 760.0, 9, 32)] {
            let w = World {
                areas: vec![Rect { left: 0.0, top: 0.0, right: 1920.0, bottom: 1140.0 }],
                surfaces: vec![Surface { id: 0, left: 0.0, right: 1920.0, y: 1140.0 }, Surface { id: -7, left: 500.0, right: 552.0, y }],
                icons: vec![crate::types::IconSpot { id: -7, left: 500.0, right: 552.0, y, folder: true }],
                cursor: (1800.0, 50.0),
                hour: 14,
                ..World::default()
            };
            let mut b = Brain::new(5, 380.0, 1139.0);
            b.set_nature(who.nature);
            (b.stride, b.climbs, b.dances, b.rise) = (who.stride, who.climbs, who.dances, who.rise);
            let (mut p, mut m, mut e, mut frames) = (Painter::default(), Motion::default(), Effects::default(), Vec::new());
            m.temper = who.nature.temper();
            p.glide = who.trail;
            let (mut n, mut on) = (0, false);
            for i in 0..900 {
                let input = (i == 60).then_some(crate::types::Input::Errand(-7, crate::types::Errand::Look));
                let pose = b.tick(1.0 / 60.0, &w, input.as_slice(), s);
                let mut puffs = Vec::new();
                let look = m.update(1.0 / 60.0, &pose, 0, s, &mut puffs);
                for f in puffs {
                    if let crate::motion::Puff::Land(k) = f {
                        e.dust(pose.x, pose.y, s, k, 0.0);
                    }
                }
                if matches!(pose.act, Act::Ride(crate::types::Rise::Glide, k) if (0.2..0.92).contains(&k)) && i % 3 == 0 {
                    e.spark(pose.x, pose.y - 80.0 * s, s, who.trail);
                }
                e.update(1.0 / 60.0, false);
                p.paint(&mut sheet, &pose, &look, None, &e, s);
                on |= i > 60 && matches!(pose.act, Act::Crouch(_) | Act::Throw(_) | Act::Ride(..));
                if on && n % every == 0 && frames.len() < count {
                    let mut c = Canvas::default();
                    c.reset(320, 580, cw as i32, ch as i32);
                    c.slab(526.0, y + 25.0, 52.0, 50.0, 0.0, [240, 200, 90], 1.0);
                    let mut layers = vec![copy(&p.canvas)];
                    if let Some(r) = &pose.rope {
                        let mut rope = Canvas::default();
                        paint_rope(&mut rope, r, pose.y - 78.0 * s, i as f32 / 60.0, s);
                        layers.insert(0, rope);
                    }
                    for l in &layers {
                        c.draw(Picture { w: l.w, h: l.h, px: &l.px }, Affine::shift(l.left as f32, l.top as f32), 1.0, None);
                    }
                    frames.push(c);
                }
                n += u32::from(on);
            }
            save(name, frames);
        }
    }

    /// Gözle bakmak için: ORNEK_KLASOR=klasör cargo test --lib ornek_hareket -- --ignored
    /// İmleci yakalama, topu kesme, uyku ve sarsılan pencere; her karakter kendi kareleriyle.
    #[test]
    #[ignore]
    fn ornek_hareket() {
        use crate::brain::Brain;
        use crate::toys::{Ball, Half, ball_image};
        use crate::types::{Event, Input, Rect, Surface, World};
        let dir = std::env::var("ORNEK_KLASOR").unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("karakter");
        const DT: f32 = 1.0 / 60.0;
        let (side, s) = (430i32, 0.55);
        let save = |name: String, frames: &[Canvas]| {
            let n = frames.len() as u32;
            let mut out = image::RgbaImage::new(side as u32 * n.min(8), side as u32 * n.div_ceil(8).max(1));
            for (i, c) in frames.iter().enumerate() {
                for y in 0..c.h {
                    for x in 0..c.w {
                        let q = &c.px[((y * c.w + x) * 4) as usize..][..4];
                        let edge = x == 0 || y == 0;
                        let v = if edge { [70, 80, 90, 255] } else { [q[2], q[1], q[0], 255] };
                        out.put_pixel((i as i32 % 8 * side + x) as u32, (i as i32 / 8 * side + y) as u32, image::Rgba(v));
                    }
                }
            }
            out.save(format!("{dir}/{name}.png")).unwrap();
        };
        let (whole, mut half) = (ball_image((44.0 * s) as i32), Canvas::default());
        // ORNEK_KARAKTER verilmezse hepsi.
        let only = std::env::var("ORNEK_KARAKTER").ok();
        for who in crate::sprite::list(&root).into_iter().filter(|c| only.as_ref().is_none_or(|o| *o == c.id)) {
            let mut sheet = Sheet::load(&root.join(&who.id)).unwrap();
            for scene in ["yakala", "kes", "uyku", "sars"] {
                if scene == "kes" && !who.cuts {
                    continue;
                }
                let mut b = Brain::new(5, 90.0, 409.0);
                b.set_nature(who.nature);
                (b.stride, b.climbs, b.dances, b.rise, b.cuts) = (who.stride, who.climbs, who.dances, who.rise, who.cuts);
                let (mut p, mut m, mut e, mut frames) = (Painter::default(), Motion::default(), Effects::default(), Vec::new());
                m.temper = who.nature.temper();
                p.glide = who.trail;
                let mut ball = Ball::new(300.0, 120.0, 22.0 * s);
                let mut halves: Vec<Half> = Vec::new();
                let (every, count, first, last) = match scene {
                    "yakala" => (9, 32, 60, 400),
                    "kes" => (3, 32, 60, 900),
                    "uyku" => (18, 16, 300, 700),
                    _ => (6, 32, 60, 500),
                };
                let (mut old, mut n, mut on) = (0.0, 0, scene != "kes");
                for i in 0..last {
                    let t = i as f32 * DT;
                    // Sarsılan pencere: iki saniye sağa sola, sonra durur.
                    let x0 = if scene == "sars" { 85.0 + 80.0 * ((t - 1.0).clamp(0.0, 1.963) * 16.0).sin() } else { 0.0 };
                    let x1 = if scene == "sars" { x0 + 260.0 } else { side as f32 };
                    let w = World {
                        areas: vec![Rect { left: x0, top: 0.0, right: x1, bottom: 410.0 }],
                        surfaces: vec![Surface { id: 0, left: x0, right: x1, y: 410.0 }],
                        cursor: if scene == "yakala" { (340.0, 90.0) } else { (1e4, 400.0) },
                        ball: (scene == "kes").then_some((ball.x, ball.y)),
                        hour: 14,
                        ..World::default()
                    };
                    if scene == "sars" {
                        b.room_moved(x0 - old, 0.0, DT, (x0, x1), s);
                        old = x0;
                    }
                    let input = match scene {
                        "yakala" => Input::Come,
                        "kes" => Input::Ball,
                        "uyku" => Input::Nap,
                        _ => Input::TalkEnd,
                    };
                    let pose = b.tick(DT, &w, (i == 60).then_some(input).as_slice(), s);
                    match pose.event {
                        Some(Event::Cut { dir }) => {
                            e.slash(ball.x, ball.y, s, dir, who.trail);
                            halves = Half::pair(&ball, &whole, dir, s).into();
                            ball = Ball::new(1e4, 1e4, ball.r);
                            on = true;
                        }
                        Some(Event::Bump { side, force }) => {
                            e.bump(pose.x + side * 44.0 * s, pose.y - 70.0 * s, s, side, force);
                            m.poke(5.0 + 8.0 * force);
                        }
                        _ => {}
                    }
                    let mut puffs = Vec::new();
                    let look = m.update(DT, &pose, 0, s, &mut puffs);
                    if matches!(pose.act, Act::Ride(Rise::Glide, k) if (0.2..0.92).contains(&k)) && i % 3 == 0 {
                        e.spark(pose.x, pose.y - 80.0 * s, s, who.trail);
                    }
                    e.update(DT, pose.sleeping);
                    p.paint(&mut sheet, &pose, &look, None, &e, s);
                    let show = on && i >= first && n % every == 0;
                    n += u32::from(on && i >= first);
                    if scene == "kes" {
                        ball.step(DT, &w);
                    }
                    let places: Vec<_> = halves.iter_mut().enumerate().filter_map(|(k, h)| Some((k, h.step(DT, &w)?))).collect();
                    if frames.len() == count {
                        break;
                    }
                    if !show {
                        continue;
                    }
                    let mut c = Canvas::default();
                    c.reset(0, 0, side, side);
                    c.slab(215.0, 215.0, 430.0, 430.0, 0.0, [104, 124, 140], 1.0);
                    if scene == "sars" {
                        c.slab((x0 + x1) / 2.0, 330.0, x1 - x0, 170.0, 0.0, [236, 240, 244], 1.0);
                    }
                    c.slab(215.0, 421.0, 430.0, 18.0, 0.0, [40, 50, 60], 1.0);
                    let mut lay = |l: &Canvas| c.draw(Picture { w: l.w, h: l.h, px: &l.px }, Affine::shift(l.left as f32, l.top as f32), 1.0, None);
                    if let Some(r) = &pose.rope {
                        paint_rope(&mut half, r, pose.y - 78.0 * s, t, s);
                        lay(&half);
                    }
                    if scene == "kes" {
                        paint_image(&mut half, &whole, &Placed { x: ball.x.min(900.0), y: ball.y.min(900.0), side: ball.r * 2.0, squash: 0.0, angle: ball.angle });
                        lay(&half);
                        for (k, place) in &places {
                            paint_image(&mut half, &halves[*k].image, place);
                            lay(&half);
                        }
                    }
                    lay(&p.canvas);
                    if scene == "yakala" {
                        c.slab(340.0, 90.0, 14.0, 3.0, 0.0, [255, 255, 255], 1.0);
                        c.slab(340.0, 90.0, 3.0, 14.0, 0.0, [255, 255, 255], 1.0);
                    }
                    frames.push(c);
                }
                save(format!("{scene}-{}", who.id), &frames);
            }
        }
    }
}
