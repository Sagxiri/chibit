//! Tepkilerin başın üstünde beliren küçük simgeleri (kalp, yıldız, ünlem...). Karakter karelerine dokunmaz.

use crate::stage::Canvas;
use crate::types::Reaction;

/// Bir simge pikselinin kare birimi.
const PIXEL: f32 = 4.0;
/// Simgeler saniyede 20 kez güncellenir; daha sıkı çizmek işlemciyi boşuna yorar.
const STEP: f32 = 0.05;
const MAX_PARTS: usize = 24;
const MAX_BITS: usize = 60;
/// Uykudaki harflerin ömrü ve arası: başının üstünde hep üç tane durur.
const SNORE_LIFE: f32 = 2.4;
const SNORE_GAP: f32 = SNORE_LIFE / 3.0;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Dust,
    Paper,
    /// Süzülürken geride kalan ışık pikseli.
    Spark,
    /// Kılıcın havada bıraktığı yay; `spin` yönü, `r` yarıçapı.
    Slash,
}

/// Ekranda serbest uçan parça; yeri ekran pikseli.
#[derive(Clone, Copy)]
struct Bit {
    kind: Kind,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    r: f32,
    angle: f32,
    spin: f32,
    age: f32,
    life: f32,
    rgb: [u8; 3],
}

impl Bit {
    const NEW: Bit = Bit {
        kind: Kind::Dust,
        x: 0.0,
        y: 0.0,
        vx: 0.0,
        vy: 0.0,
        r: 1.0,
        angle: 0.0,
        spin: 0.0,
        age: 0.0,
        life: 1.0,
        rgb: [255; 3],
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Icon {
    Heart,
    Star,
    Exclaim,
    Question,
    Note,
    Sleep,
    Drop,
    Anger,
    Bolt,
    Cookie,
}

impl Icon {
    /// '#': çerçeve, 'a': ana renk, 'b': parlak renk.
    fn rows(self) -> &'static [&'static str] {
        match self {
            Icon::Heart => &[
                ".##.##.", "#ba#aa#", "#aaaaa#", "#aaaaa#", ".#aaa#.", "..#a#..", "...#...",
            ],
            Icon::Star => &[
                "...#...", "..#b#..", "###b###", "#abbba#", ".#aaa#.", "#aa#aa#", "###.###",
            ],
            Icon::Exclaim => &[
                "####", "#aa#", "#aa#", "#aa#", "#aa#", "####", "#aa#", "####",
            ],
            Icon::Question => &[
                ".####.", "#aaaa#", "#a##a#", "###aa#", ".#aa#.", ".####.", ".#aa#.", ".####.",
            ],
            Icon::Note => &[
                "..#####", "..#aaa#", "..#a#a#", "..#a#a#", "###a#a#", "#aa#aa#", "#######",
            ],
            Icon::Sleep => &["######", "#aaaa#", "###a##", "##a###", "#aaaa#", "######"],
            Icon::Drop => &["..#..", ".#a#.", ".#a#.", "#baa#", "#aaa#", ".###."],
            Icon::Anger => &[
                ".##.##.", "#a#.#a#", "#aa#aa#", ".##.##.", "#aa#aa#", "#a#.#a#", ".##.##.",
            ],
            Icon::Bolt => &["..###", ".#aa#", "#aa#.", "#aaa#", ".#aa#", "#aa#.", "###.."],
            Icon::Cookie => &[
                "..###..", ".#aba#.", "#a#aaa#", "#aaa#a#", "#ba#aa#", ".#aaa#.", "..###..",
            ],
        }
    }

    /// (ana, parlak) RGB.
    fn colors(self) -> ([u8; 3], [u8; 3]) {
        match self {
            Icon::Heart => ([232, 72, 96], [255, 190, 200]),
            Icon::Star => ([250, 200, 60], [255, 244, 180]),
            Icon::Exclaim => ([250, 176, 40], [255, 255, 255]),
            Icon::Question => ([96, 168, 236], [255, 255, 255]),
            Icon::Note => ([120, 200, 140], [255, 255, 255]),
            Icon::Sleep => ([188, 204, 240], [255, 255, 255]),
            Icon::Drop => ([110, 190, 240], [226, 246, 255]),
            Icon::Anger => ([220, 60, 50], [255, 255, 255]),
            Icon::Bolt => ([252, 214, 50], [255, 255, 255]),
            Icon::Cookie => ([206, 150, 90], [236, 196, 140]),
        }
    }
}

const OUTLINE: [u8; 3] = [48, 36, 48];

#[derive(Clone, Copy, Debug)]
enum Motion {
    /// Yavaşça yükselir.
    Rise,
    /// Olduğu yerde kısa bir zıplama yapar.
    Pop,
    /// Başın çevresinde döner.
    Orbit,
    /// Yukarıdan ele iner.
    Drop,
    /// Uyku harfi: yana doğru yükselir, yükseldikçe büyür.
    Snore,
}

struct Part {
    icon: Icon,
    motion: Motion,
    x: f32,
    y: f32,
    /// Negatifken henüz görünmez.
    age: f32,
    life: f32,
    phase: f32,
}

#[derive(Default)]
pub struct Effects {
    parts: Vec<Part>,
    bits: Vec<Bit>,
    clock: f32,
    sleep_clock: f32,
    count: u32,
    version: u32,
}

impl Effects {
    pub fn react(&mut self, r: Reaction) {
        use Icon::*;
        match r {
            Reaction::Love => self.rise(Heart, 2),
            Reaction::Poke => self.rise(Star, 1),
            Reaction::Annoyed => self.pop(Anger, 1.4),
            Reaction::Dizzy => {
                self.parts.retain(|p| !matches!(p.motion, Motion::Orbit));
                for i in 0..3 {
                    self.push(Star, Motion::Orbit, 0.0, -196.0, 0.0, 2.6, i as f32 / 3.0);
                }
            }
            Reaction::Startled | Reaction::Woken => self.pop(Exclaim, 1.0),
            Reaction::Curious => self.pop(Question, 2.0),
            Reaction::Hello | Reaction::GameStart => self.rise(Note, 2),
            Reaction::Caught => {
                self.rise(Star, 2);
                self.rise(Note, 1);
            }
            Reaction::GameOver(_) => self.rise(Star, 5),
            Reaction::Welcome => self.rise(Heart, 3),
            Reaction::ChargeOn => self.pop(Bolt, 1.6),
            Reaction::ChargeOff => self.pop(Drop, 1.6),
            Reaction::Treat => {
                self.push(Cookie, Motion::Drop, 0.0, -210.0, 0.0, 1.1, 0.0);
                for i in 0..3 {
                    let x = (i as f32 - 1.0) * 34.0;
                    self.push(Heart, Motion::Rise, x, -176.0, -1.0 - i as f32 * 0.2, 1.4, 0.0);
                }
            }
            // Harfler uyuyunca kendiliğinden çıkar.
            Reaction::Sleepy => self.snore(),
            Reaction::Inspect => self.pop(Question, 2.0),
            Reaction::Lift | Reaction::Back => self.rise(Star, 2),
            Reaction::GoIn => self.pop(Exclaim, 1.0),
            Reaction::Found => self.rise(Heart, 3),
            Reaction::Music => self.rise(Note, 4),
            Reaction::BallStart | Reaction::SeekStart => self.pop(Exclaim, 1.2),
            Reaction::BallOver(_) | Reaction::Unseen | Reaction::FocusDone => self.rise(Star, 5),
            Reaction::Trained => self.rise(Star, 3),
            Reaction::FocusStart | Reaction::FocusCut | Reaction::Drill => self.pop(Exclaim, 1.2),
            Reaction::Dance => self.rise(Note, 4),
            Reaction::DanceEnd => self.rise(Heart, 2),
            Reaction::DollEnd | Reaction::Held | Reaction::Dropped | Reaction::Rise => {}
            Reaction::Doll => self.rise(Heart, 2),
            Reaction::Seen(_) => {
                self.pop(Exclaim, 1.0);
                self.rise(Heart, 2);
            }
        }
    }

    /// Dansta vuruşla çıkan nota.
    pub fn note(&mut self) {
        self.rise(Icon::Note, 1);
    }

    fn snore(&mut self) {
        self.push(Icon::Sleep, Motion::Snore, 30.0, -146.0, 0.0, SNORE_LIFE, 0.0);
    }

    fn rise(&mut self, icon: Icon, n: u32) {
        for i in 0..n {
            self.count = self.count.wrapping_add(1);
            // Altın oran dizisi: rastgele görünür ama üst üste binmez.
            let k = (self.count as f32 * 0.618_034).fract();
            let x = (k - 0.5) * 110.0;
            self.push(icon, Motion::Rise, x, -178.0, -0.18 * i as f32, 1.4, k);
        }
    }

    fn pop(&mut self, icon: Icon, life: f32) {
        self.push(icon, Motion::Pop, 40.0, -206.0, 0.0, life, 0.0);
    }

    #[allow(clippy::too_many_arguments)]
    fn push(&mut self, icon: Icon, motion: Motion, x: f32, y: f32, age: f32, life: f32, phase: f32) {
        if self.parts.len() >= MAX_PARTS {
            self.parts.remove(0);
        }
        self.parts.push(Part { icon, motion, x, y, age, life, phase });
    }

    pub fn clear(&mut self) {
        self.parts.clear();
        self.bits.clear();
        self.version = self.version.wrapping_add(1);
    }

    pub fn active(&self) -> bool {
        !self.parts.is_empty() || !self.bits.is_empty()
    }

    /// Görüntü değiştikçe artan sayı.
    pub fn version(&self) -> u32 {
        self.version
    }

    pub fn update(&mut self, dt: f32, sleeping: bool) {
        let dt = if dt.is_finite() { dt.clamp(0.0, 1.0) } else { 0.0 };
        self.sleep_clock = if sleeping { self.sleep_clock + dt } else { 0.0 };
        if self.sleep_clock >= SNORE_GAP {
            self.sleep_clock -= SNORE_GAP;
            self.snore();
        }
        if !self.bits.is_empty() {
            for b in &mut self.bits {
                b.age += dt;
                b.x += b.vx * dt;
                b.y += b.vy * dt;
                b.angle += b.spin * dt;
                let (drag, g) = match b.kind {
                    Kind::Dust => (5.0, 0.0),
                    Kind::Paper => (1.6, 85.0 * b.r),
                    Kind::Spark | Kind::Slash => (0.0, 0.0),
                };
                b.vx -= b.vx * (drag * dt).min(1.0);
                b.vy += (g - b.vy * drag) * dt;
            }
            self.bits.retain(|b| b.age < b.life);
            self.version = self.version.wrapping_add(1);
        }
        self.clock += dt;
        if self.clock < STEP {
            return;
        }
        let passed = std::mem::take(&mut self.clock);
        if self.parts.is_empty() {
            return;
        }
        for p in &mut self.parts {
            p.age += passed;
        }
        self.parts.retain(|p| p.age < p.life);
        self.version = self.version.wrapping_add(1);
    }

    /// İnişte ve koşarken kalkan toz. `x`, `y`: ayakların ekrandaki yeri; `dir` 0 ise iki yana saçılır.
    pub fn dust(&mut self, x: f32, y: f32, scale: f32, force: f32, dir: f32) {
        let n = 3 + (force * 7.0) as u32;
        for i in 0..n {
            let k = self.next();
            let side = if dir != 0.0 { -dir } else if i % 2 == 0 { 1.0 } else { -1.0 };
            let v = side * (50.0 + 190.0 * force * k) * scale;
            let up = -(18.0 + 70.0 * force * self.next()) * scale;
            let r = (5.0 + 9.0 * force * self.next()) * scale;
            self.bit(Bit { kind: Kind::Dust, x: x + side * 14.0 * scale, y: y - r * 0.4, vx: v, vy: up, r, life: 0.35 + 0.3 * k, ..Bit::NEW });
        }
    }

    /// Süzülürken geride kalan küçük ışık. `x`, `y`: gövdenin ortası.
    pub fn spark(&mut self, x: f32, y: f32, scale: f32, rgb: Option<[[u8; 3]; 2]>) {
        let rgb = rgb.unwrap_or([[168, 206, 255], [206, 190, 255]]);
        let (k, j, r) = (self.next(), self.next(), self.next());
        self.bit(Bit {
            kind: Kind::Spark,
            x: x + (k - 0.5) * 46.0 * scale,
            y: y + (j - 0.5) * 90.0 * scale,
            vy: 26.0 * scale,
            r: (4.0 + 3.0 * r) * scale,
            life: 0.45 + 0.35 * j,
            rgb: rgb[usize::from(r >= 0.5)],
            ..Bit::NEW
        });
    }

    /// Kesişin yayı ve kıvılcımları. `x`, `y`: kesilen şeyin ortası; `dir`: hamlenin yönü.
    pub fn slash(&mut self, x: f32, y: f32, scale: f32, dir: f32, rgb: Option<[[u8; 3]; 2]>) {
        let [light, dark] = rgb.unwrap_or([[214, 246, 255], [92, 84, 190]]);
        for (r, rgb) in [(104.0, dark), (92.0, light)] {
            self.bit(Bit { kind: Kind::Slash, x, y, r: r * scale, spin: dir, life: 0.30, rgb, ..Bit::NEW });
        }
        for i in 0..8 {
            let (k, j) = (self.next(), self.next());
            let up = if i % 2 == 0 { -1.0 } else { 1.0 };
            self.bit(Bit {
                kind: Kind::Spark,
                x,
                y,
                vx: dir * (60.0 + 330.0 * k) * scale,
                vy: up * (30.0 + 210.0 * j) * scale,
                r: (4.0 + 4.0 * j) * scale,
                life: 0.25 + 0.25 * k,
                rgb: if i % 3 == 0 { dark } else { light },
                ..Bit::NEW
            });
        }
    }

    /// Duvara çarpma: sarı kıvılcımlar duvardan içeri saçılır.
    pub fn bump(&mut self, x: f32, y: f32, scale: f32, side: f32, force: f32) {
        self.dust(x, y, scale, 0.4 * force, side);
        for _ in 0..4 + (5.0 * force) as u32 {
            let (k, j) = (self.next(), self.next());
            self.bit(Bit {
                kind: Kind::Spark,
                x,
                y,
                vx: -side * (40.0 + 300.0 * k * force) * scale,
                vy: (j - 0.65) * 420.0 * scale,
                r: (5.0 + 4.0 * k) * scale,
                life: 0.28 + 0.25 * j,
                rgb: if j < 0.5 { [255, 220, 110] } else { [255, 246, 200] },
                ..Bit::NEW
            });
        }
    }

    /// Klasörden saçılan kâğıtlar ve pırıltılar.
    pub fn papers(&mut self, x: f32, y: f32, scale: f32, n: u32) {
        const COLORS: [[u8; 3]; 5] = [[252, 250, 242], [250, 214, 110], [150, 200, 240], [244, 150, 140], [170, 220, 160]];
        for i in 0..n {
            let (k, j, size, spin) = (self.next(), self.next(), self.next(), self.next());
            self.bit(Bit {
                kind: Kind::Paper,
                x: x + (k - 0.5) * 40.0 * scale,
                y,
                vx: (k - 0.5) * 620.0 * scale,
                vy: -(230.0 + 420.0 * j) * scale,
                r: (7.0 + 5.0 * size) * scale,
                spin: (spin - 0.5) * 22.0,
                angle: j * 6.0,
                life: 0.9 + 0.5 * k,
                rgb: COLORS[i as usize % COLORS.len()],
                ..Bit::NEW
            });
        }
    }

    fn next(&mut self) -> f32 {
        self.count = self.count.wrapping_add(1);
        // Peş peşe gelen sayılar birbirine benzemesin.
        let mut h = self.count.wrapping_mul(0x9E37_79B1);
        h = (h ^ (h >> 15)).wrapping_mul(0x85EB_CA77);
        ((h ^ (h >> 13)) >> 8) as f32 / (1 << 24) as f32
    }

    fn bit(&mut self, b: Bit) {
        if self.bits.len() >= MAX_BITS {
            self.bits.remove(0);
        }
        self.bits.push(b);
    }

    /// Ayağın ekrandaki yerine göre simgeleri ve parçaları tuvale basar.
    pub fn paint(&self, c: &mut Canvas, x: f32, foot: f32, scale: f32) {
        for b in &self.bits {
            let t = b.age / b.life;
            match b.kind {
                Kind::Spark => {
                    let r = b.r * (1.0 - 0.6 * t);
                    c.slab(b.x, b.y, r, r, 0.0, b.rgb, 0.75 * (1.0 - t));
                }
                Kind::Slash => {
                    // Önden süpürülür, arkadan söner; ortası kalındır.
                    let (head, tail) = ((t * 2.6).min(1.0), ((t - 0.3) / 0.7).max(0.0));
                    const N: usize = 18;
                    for i in 0..N {
                        let k = (i as f32 + 0.5) / N as f32;
                        if k < tail || k > head {
                            continue;
                        }
                        let a = -1.25 + 2.5 * k;
                        let (sin, cos) = a.sin_cos();
                        let wide = (1.0 - (2.0 * k - 1.0).powi(2)) * 0.15 * b.r + 1.0;
                        let (px, py) = (b.x + b.spin * (cos - 0.62) * b.r, b.y + sin * b.r);
                        c.slab(px, py, wide, 2.7 * b.r / N as f32, b.spin * a, b.rgb, 0.95 * (1.0 - t * t));
                    }
                }
                Kind::Dust => {
                    let r = b.r * (0.6 + 0.9 * t);
                    c.blob(b.x, b.y, r, r * 0.8, [226, 220, 208], 0.62 * (1.0 - t), 0.55);
                }
                Kind::Paper => {
                    // Havada dönerken incelip kalınlaşır.
                    let flat = (b.age * 9.0 + b.angle).cos().abs().max(0.2);
                    let fade = ((1.0 - t) / 0.3).min(1.0);
                    c.slab(b.x, b.y, b.r * 1.3, b.r * 1.6 * flat, b.angle, b.rgb, fade);
                }
            }
        }
        for p in self.parts.iter().filter(|p| p.age >= 0.0) {
            let t = p.age / p.life;
            let grow = if matches!(p.motion, Motion::Snore) { 0.75 + 0.6 * t } else { 1.0 };
            let cell = (PIXEL * scale * grow).round().max(1.0) as i32;
            let (dx, dy) = match p.motion {
                Motion::Rise => (((t + p.phase) * 9.0).sin() * 5.0, -48.0 * t),
                Motion::Pop => (0.0, -14.0 * (p.age * 9.0).min(std::f32::consts::PI).sin()),
                Motion::Orbit => {
                    let a = (p.age * 0.8 + p.phase) * std::f32::consts::TAU;
                    (a.cos() * 58.0, a.sin() * 12.0)
                }
                Motion::Drop => (0.0, 110.0 * t),
                Motion::Snore => (56.0 * t + (t * 7.0).sin() * 4.0, -118.0 * t),
            };
            let fade = ((1.0 - t) / 0.3).clamp(0.0, 1.0);
            let rows = p.icon.rows();
            let (iw, ih) = (rows[0].len() as i32 * cell, rows.len() as i32 * cell);
            let left = (x + (p.x + dx) * scale).round() as i32 - iw / 2 - c.left;
            let top = (foot + (p.y + dy) * scale).round() as i32 - ih / 2 - c.top;
            let (main, light) = p.icon.colors();
            for (r, row) in rows.iter().enumerate() {
                for (k, ch) in row.bytes().enumerate() {
                    let color = match ch {
                        b'#' => OUTLINE,
                        b'a' => main,
                        b'b' => light,
                        _ => continue,
                    };
                    let (x0, y0) = (left + k as i32 * cell, top + r as i32 * cell);
                    for y in y0.max(0)..(y0 + cell).min(c.h) {
                        for x in x0.max(0)..(x0 + cell).min(c.w) {
                            let i = ((y * c.w + x) * 4) as usize;
                            blend(&mut c.px[i..i + 4], color, fade);
                        }
                    }
                }
            }
        }
    }
}

/// Önceden çarpılmış BGRA üstüne RGB rengi bindirir.
fn blend(dst: &mut [u8], rgb: [u8; 3], alpha: f32) {
    let src = [rgb[2], rgb[1], rgb[0], 255];
    for (d, s) in dst.iter_mut().zip(src) {
        *d = (f32::from(s) * alpha + f32::from(*d) * (1.0 - alpha)).round() as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Reaction; 34] = [
        Reaction::Love,
        Reaction::Poke,
        Reaction::Annoyed,
        Reaction::Dizzy,
        Reaction::Startled,
        Reaction::Woken,
        Reaction::Curious,
        Reaction::Hello,
        Reaction::GameStart,
        Reaction::Caught,
        Reaction::GameOver(3),
        Reaction::Welcome,
        Reaction::ChargeOn,
        Reaction::ChargeOff,
        Reaction::Treat,
        Reaction::Sleepy,
        Reaction::Inspect,
        Reaction::Lift,
        Reaction::GoIn,
        Reaction::Found,
        Reaction::Back,
        Reaction::Music,
        Reaction::BallStart,
        Reaction::BallOver(4),
        Reaction::SeekStart,
        Reaction::Seen(9),
        Reaction::Unseen,
        Reaction::Trained,
        Reaction::FocusStart,
        Reaction::FocusDone,
        Reaction::FocusCut,
        Reaction::Dance,
        Reaction::Drill,
        Reaction::Doll,
    ];

    #[test]
    fn icons_are_rectangular() {
        for icon in [
            Icon::Heart,
            Icon::Star,
            Icon::Exclaim,
            Icon::Question,
            Icon::Note,
            Icon::Sleep,
            Icon::Drop,
            Icon::Anger,
            Icon::Bolt,
            Icon::Cookie,
        ] {
            let rows = icon.rows();
            assert!(rows.iter().all(|r| r.len() == rows[0].len()), "{icon:?}");
        }
    }

    #[test]
    fn every_reaction_shows_then_ends() {
        for scale in [0.3, 0.55, 1.0] {
            let (w, h) = ((192.0 * scale) as i32, (290.0 * scale) as i32);
            let mut c = Canvas::default();
            for r in ALL {
                let mut e = Effects::default();
                e.react(r);
                e.dust(500.0, 700.0, scale, 1.0, 0.0);
                e.papers(500.0, 650.0, scale, 6);
                e.slash(500.0, 650.0, scale, 1.0, None);
                e.bump(500.0, 650.0, scale, -1.0, 1.0);
                let mut seen = false;
                for _ in 0..100 {
                    e.update(0.06, false);
                    c.reset(500 - w / 2, 700 - (270.0 * scale) as i32, w, h);
                    e.paint(&mut c, 500.0, 700.0, scale);
                    let px = &c.px;
                    // Önceden çarpılmış biçimde renk alfayı aşamaz.
                    assert!(px.as_chunks::<4>().0.iter().all(|p| p[..3].iter().all(|c| *c <= p[3])));
                    seen |= px.iter().any(|b| *b > 0);
                }
                assert!(seen && !e.active(), "{r:?}");
            }
        }
    }

    #[test]
    fn sleeping_repeats_and_count_is_bounded() {
        let mut e = Effects::default();
        for i in 0..160 {
            e.update(0.05, true);
            // Baştaki birikmeden sonra hep üç harf görünür.
            let n = e.parts.iter().filter(|p| p.icon == Icon::Sleep).count();
            assert!(i < 60 || n == 3, "{i} {n}");
        }
        assert!(e.active());
        for _ in 0..200 {
            e.react(Reaction::Love);
        }
        assert!(e.parts.len() <= MAX_PARTS);
        e.clear();
        assert!(!e.active());
    }
}
