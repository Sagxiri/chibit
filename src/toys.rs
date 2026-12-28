//! Karakterin dışındaki nesneler: taşınan simge ve top. Saf fizik; Windows çağrısı yoktur.

use std::f32::consts::TAU;
use std::sync::Arc;

use crate::desktop::Image;
use crate::motion::{Spring, back, smooth};
use crate::types::{Rect, World};

/// Başın üstüne çıkma ve hücreye uçma süreleri.
const RISE_SECS: f32 = 0.5;
const SETTLE_SECS: f32 = 0.3;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Rise,
    Head,
    /// (nereden, ne kadar sürecek)
    Fly((f32, f32), f32),
    Settle,
}

/// Elindeki simgenin resmi. Gerçek simge o sırada varış hücresinde, bir örtünün altındadır.
pub struct Cargo {
    pub icon: isize,
    pub image: Arc<Image>,
    /// Resmin ortasının varacağı yer.
    pub dest: (f32, f32),
    /// Masaüstündeki kenarı (piksel).
    pub side: f32,
    phase: Phase,
    from: (f32, f32),
    t: f32,
    sway: Spring,
    squash: Spring,
}

/// Resmin çizileceği yer: orta, kenar, ezilme, açı.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub x: f32,
    pub y: f32,
    pub side: f32,
    pub squash: f32,
    pub angle: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    Going,
    /// Hücresine çarptı: örtü kalkabilir.
    Landed,
    Done,
}

impl Cargo {
    pub fn new(icon: isize, image: Arc<Image>, from: (f32, f32), dest: (f32, f32), side: f32) -> Self {
        let squash = Spring { x: 0.0, v: -6.0 };
        Cargo { icon, image, dest, side, phase: Phase::Rise, from, t: 0.0, sway: Spring::default(), squash }
    }

    /// Hedefe doğru fırlatır; havadaysa etkisizdir.
    pub fn toss(&mut self, now: &Placed) {
        if matches!(self.phase, Phase::Rise | Phase::Head) {
            let far = (self.dest.0 - now.x).hypot(self.dest.1 - now.y);
            let secs = (0.45 + far / 1900.0).min(1.1);
            self.phase = Phase::Fly((now.x, now.y), secs);
            self.t = 0.0;
        }
    }

    pub fn flying(&self) -> bool {
        matches!(self.phase, Phase::Fly(..) | Phase::Settle)
    }

    /// `head`: başın üstü; `vx`: karakterin hızı (kare birimi/sn); `grow`: taşırkenki büyütme.
    pub fn step(&mut self, dt: f32, head: (f32, f32), vx: f32, grow: f32) -> (Placed, Moment) {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.1) } else { 0.0 };
        self.t += dt;
        // Koşunca geride kalır, durunca öne savrulur.
        self.sway.step((-vx / 520.0).clamp(-0.45, 0.45), 1.7, 0.22, dt);
        self.squash.step(0.0, 3.6, 0.28, dt);
        let big = self.side * grow;
        let held = Placed {
            x: head.0 + self.sway.x * big * 0.55,
            y: head.1 - big * 0.34,
            side: big,
            squash: self.squash.x,
            angle: self.sway.x * 0.8,
        };
        match self.phase {
            Phase::Rise => {
                let k = (self.t / RISE_SECS).min(1.0);
                if k >= 1.0 {
                    self.phase = Phase::Head;
                    self.squash.v += 6.0;
                }
                let e = back(k);
                let place = Placed {
                    x: self.from.0 + (held.x - self.from.0) * smooth(k),
                    y: self.from.1 + (held.y - self.from.1) * e,
                    side: self.side + (big - self.side) * smooth(k),
                    ..held
                };
                (place, Moment::Going)
            }
            Phase::Head => (held, Moment::Going),
            Phase::Fly(from, secs) => {
                let k = (self.t / secs).min(1.0);
                let far = (self.dest.0 - from.0).abs();
                let arc = 90.0 + far * 0.22;
                let dir = if self.dest.0 < from.0 { -1.0 } else { 1.0 };
                let place = Placed {
                    x: from.0 + (self.dest.0 - from.0) * k,
                    y: from.1 + (self.dest.1 - from.1) * k - arc * 4.0 * k * (1.0 - k),
                    side: big + (self.side - big) * smooth(k),
                    squash: -0.18 * (2.0 * k - 1.0).abs(),
                    angle: dir * TAU * (1.0 - (1.0 - k) * (1.0 - k)),
                };
                if k >= 1.0 {
                    self.phase = Phase::Settle;
                    self.t = 0.0;
                    self.squash = Spring { x: 0.0, v: 11.0 };
                    return (Placed { angle: 0.0, ..place }, Moment::Landed);
                }
                (place, Moment::Going)
            }
            Phase::Settle => {
                let place = Placed {
                    x: self.dest.0,
                    y: self.dest.1,
                    side: self.side,
                    // Gerçek simgeden küçük kalmasın; altından o görünürdü.
                    squash: self.squash.x.max(0.0) * (1.0 - self.t / SETTLE_SECS).max(0.0),
                    angle: 0.0,
                };
                (place, if self.t >= SETTLE_SECS { Moment::Done } else { Moment::Going })
            }
        }
    }
}

/// Zıplayan top. Hızlar piksel/sn.
pub struct Ball {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub r: f32,
    pub angle: f32,
    pub squash: Spring,
    /// Fareyle tutuluyor.
    pub held: bool,
}

const GRAVITY: f32 = 1700.0;
const MAX_SPEED: f32 = 3200.0;

impl Ball {
    pub fn new(x: f32, y: f32, r: f32) -> Self {
        Ball { x, y, vx: 0.0, vy: 0.0, r, angle: 0.0, squash: Spring::default(), held: false }
    }

    pub fn throw(&mut self, vx: f32, vy: f32) {
        let clean = |v: f32| if v.is_finite() { v.clamp(-MAX_SPEED, MAX_SPEED) } else { 0.0 };
        (self.vx, self.vy) = (clean(vx), clean(vy));
        self.held = false;
        self.squash.v += 5.0;
    }

    /// Bir yere çarptıysa şiddetini (0..=1) döndürür.
    pub fn step(&mut self, dt: f32, world: &World) -> f32 {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.1) } else { 0.0 };
        self.squash.step(0.0, 5.0, 0.25, dt);
        if self.held {
            return 0.0;
        }
        let steps = (dt * 240.0).ceil().max(1.0);
        let h = dt / steps;
        let mut hit = 0.0_f32;
        for _ in 0..steps as u32 {
            hit = hit.max(self.advance(h, world));
        }
        if hit > 0.12 {
            self.squash.v += 9.0 * hit;
        }
        hit
    }

    fn advance(&mut self, h: f32, world: &World) -> f32 {
        let k = self.r / 22.0;
        let old = self.y;
        self.vy = (self.vy + GRAVITY * k * h).min(MAX_SPEED);
        self.x += self.vx * h;
        self.y += self.vy * h;
        self.angle += self.vx / self.r * h;
        let mut hit = 0.0_f32;
        let Some(a) = area(world, self.x, old) else { return 0.0 };
        let wall = |x: f32| world.areas.iter().any(|a| x >= a.left && x <= a.right && old >= a.top && old <= a.bottom + 1.0);
        for side in [-1.0, 1.0] {
            if self.vx * side > 0.0 && !wall(self.x + side * self.r) {
                self.x = if side < 0.0 { a.left + self.r } else { a.right - self.r };
                hit = hit.max(self.vx.abs() / 1600.0);
                self.vx *= -0.72;
            }
        }
        if self.vy < 0.0 && self.y - self.r < a.top {
            self.y = a.top + self.r;
            hit = hit.max(-self.vy / 1600.0);
            self.vy *= -0.6;
        }
        if self.vy > 0.0 {
            // Yalnız inerken ve yol boyunca taranarak konur; içinden geçmez.
            let floor = world
                .surfaces
                .iter()
                .filter(|s| self.x >= s.left && self.x <= s.right)
                .map(|s| s.y)
                .chain([a.bottom])
                .filter(|y| *y >= old + self.r - 0.5 && *y <= self.y + self.r)
                .min_by(f32::total_cmp);
            if let Some(y) = floor {
                self.y = y - self.r;
                hit = hit.max(self.vy / 1600.0);
                self.vy = if self.vy < 120.0 * k { 0.0 } else { self.vy * -0.68 };
                self.vx *= (1.0 - 1.1 * h * if self.vy == 0.0 { 1.0 } else { 12.0 }).max(0.0);
                if self.vy == 0.0 && self.vx.abs() < 8.0 {
                    self.vx = 0.0;
                }
            }
        }
        hit.min(1.0)
    }

    pub fn still(&self) -> bool {
        !self.held && self.vx.abs() < 1.0 && self.vy.abs() < 1.0
    }
}

/// Kesilen topun parçaları bu kadar sonra kaybolur.
pub const HALF_SECS: f32 = 1.35;
/// Kesiğin yatayla açısı.
const BLADE: f32 = 0.42;

/// Kesilen topun yarısı: kendi yoluna savrulur, sonunda küçülüp kaybolur.
pub struct Half {
    pub ball: Ball,
    pub image: Image,
    age: f32,
}

impl Half {
    /// `dir`: hamlenin yönü, `s`: ekran pikseli / kare birimi.
    pub fn pair(whole: &Ball, image: &Image, dir: f32, s: f32) -> [Half; 2] {
        [true, false].map(|upper| {
            let mut ball = Ball::new(whole.x, whole.y, whole.r);
            let (vx, vy) = if upper { (430.0, -520.0) } else { (190.0, -170.0) };
            ball.throw(dir * vx * s + whole.vx * 0.2, vy * s);
            ball.angle = dir * BLADE;
            Half { ball, image: half_image(image, upper), age: 0.0 }
        })
    }

    /// Çizileceği yer; kaybolduysa `None`.
    pub fn step(&mut self, dt: f32, world: &World) -> Option<Placed> {
        self.age += if dt.is_finite() { dt.clamp(0.0, 0.1) } else { 0.0 };
        self.ball.step(dt, world);
        let left = ((HALF_SECS - self.age) / 0.3).min(1.0);
        let b = &self.ball;
        (left > 0.02).then_some(Placed {
            x: b.x,
            y: b.y + b.r * (1.0 - left),
            side: b.r * 2.0 * left,
            squash: b.squash.x.clamp(-0.25, 0.4),
            angle: b.angle,
        })
    }
}

/// Resmin üst veya alt yarısı; kesik yüzü açık renktir.
fn half_image(whole: &Image, upper: bool) -> Image {
    let mut px = whole.px.clone();
    let (mid, face) = (whole.h / 2, (whole.h / 14).max(1));
    for y in 0..whole.h {
        let deep = if upper { mid - 1 - y } else { y - mid };
        let row = (y * whole.w * 4) as usize..((y + 1) * whole.w * 4) as usize;
        if deep < 0 {
            px[row].fill(0);
        } else if deep < face {
            for p in px[row].as_chunks_mut::<4>().0 {
                let a = u32::from(p[3]);
                *p = [(214 * a / 255) as u8, (244 * a / 255) as u8, (255 * a / 255) as u8, p[3]];
            }
        }
    }
    Image { w: whole.w, h: whole.h, px, top: whole.top }
}

fn area(world: &World, x: f32, y: f32) -> Option<Rect> {
    let far = |a: &Rect| (a.left - x).max(x - a.right).max(0.0).hypot((a.top - y).max(y - a.bottom).max(0.0));
    world.areas.iter().copied().min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// Dilimli, parlak top resmi (önceden çarpılmış BGRA).
pub fn ball_image(side: i32) -> Image {
    let c = side as f32 / 2.0;
    let r = c - 1.0;
    let mut px = vec![0u8; (side * side * 4) as usize];
    for y in 0..side {
        for x in 0..side {
            let (dx, dy) = ((x as f32 + 0.5 - c) / r, (y as f32 + 0.5 - c) / r);
            let d = dx.hypot(dy);
            let a = ((1.0 - d) * r + 0.5).clamp(0.0, 1.0);
            if a <= 0.0 {
                continue;
            }
            let slice = ((dy.atan2(dx) / TAU + 1.0) * 6.0) as i32 % 2;
            let mut rgb = if d < 0.22 {
                [255.0, 214.0, 102.0]
            } else if slice == 0 {
                [238.0, 98.0, 82.0]
            } else {
                [252.0, 244.0, 228.0]
            };
            if d > 0.88 {
                rgb = [70.0, 40.0, 48.0];
            }
            let i = ((y * side + x) * 4) as usize;
            for (k, v) in [rgb[2], rgb[1], rgb[0], 255.0].into_iter().enumerate() {
                px[i + k] = (v * a).round() as u8;
            }
        }
    }
    Image { w: side, h: side, px, top: 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Surface;

    const DT: f32 = 1.0 / 60.0;

    fn world() -> World {
        World {
            areas: vec![Rect { left: 0.0, top: 0.0, right: 1920.0, bottom: 1140.0 }],
            surfaces: vec![
                Surface { id: 0, left: 0.0, right: 1920.0, y: 1140.0 },
                Surface { id: 9, left: 600.0, right: 1200.0, y: 600.0 },
            ],
            ..World::default()
        }
    }

    #[test]
    fn cut_ball_becomes_two_halves_that_part_and_vanish() {
        let w = world();
        let ball = Ball::new(900.0, 1000.0, 22.0);
        let whole = ball_image(44);
        let mut halves = Half::pair(&ball, &whole, -1.0, 1.0);
        let filled = |i: &Image| i.px.as_chunks::<4>().0.iter().filter(|p| p[3] > 0).count();
        // İki yarı birleşince bütün eder ve üst üste binmez.
        assert_eq!(filled(&halves[0].image) + filled(&halves[1].image), filled(&whole));
        for (a, b) in halves[0].image.px.as_chunks::<4>().0.iter().zip(halves[1].image.px.as_chunks::<4>().0) {
            assert!(a[3] == 0 || b[3] == 0);
            assert!(a[..3].iter().all(|c| *c <= a[3]) && b[..3].iter().all(|c| *c <= b[3]));
        }
        let mut widest = 0.0_f32;
        for _ in 0..(HALF_SECS / DT) as u32 - 2 {
            let [a, b] = halves.each_mut().map(|h| h.step(DT, &w));
            if let (Some(a), Some(b)) = (a, b) {
                widest = widest.max((a.x - b.x).hypot(a.y - b.y));
            }
        }
        assert!(widest > 100.0, "{widest}");
        for _ in 0..5 {
            for h in &mut halves {
                h.step(DT, &w);
            }
        }
        assert!(halves.each_mut().map(|h| h.step(DT, &w)).iter().all(Option::is_none));
    }

    #[test]
    fn ball_bounces_stays_inside_and_stops() {
        let w = world();
        for (vx, vy) in [(900.0, -1200.0), (-3000.0, -3000.0), (f32::NAN, f32::INFINITY), (0.0, 3200.0)] {
            let mut b = Ball::new(900.0, 300.0, 22.0);
            b.throw(vx, vy);
            for _ in 0..60 * 25 {
                b.step(DT, &w);
                assert!(b.x >= 21.0 && b.x <= 1899.0 && b.y >= 21.0 && b.y <= 1118.5, "{} {}", b.x, b.y);
            }
            assert!(b.still(), "{} {}", b.vx, b.vy);
        }
        // Pencerenin üstünde durur, içinden geçmez.
        let mut b = Ball::new(900.0, 100.0, 22.0);
        assert!((0..600).map(|_| b.step(DT, &w)).fold(0.0, f32::max) > 0.3);
        assert_eq!(b.y, 578.0);
    }

    #[test]
    fn cargo_rises_rides_and_lands_on_its_cell() {
        let image = Arc::new(ball_image(32));
        let mut c = Cargo::new(-5, image, (50.0, 500.0), (800.0, 300.0), 54.0);
        let mut last = c.step(0.0, (200.0, 900.0), 0.0, 1.5).0;
        assert!((last.x - 50.0).abs() < 1.0 && (last.y - 500.0).abs() < 1.0);
        for _ in 0..60 {
            last = c.step(DT, (200.0, 900.0), 0.0, 1.5).0;
        }
        assert!((last.x - 200.0).abs() < 4.0 && last.side == 81.0, "{last:?}");
        // Koşarken geride kalır.
        for _ in 0..12 {
            last = c.step(DT, (200.0, 900.0), 230.0, 1.5).0;
        }
        assert!(last.x < 195.0 && last.angle < 0.0, "{last:?}");
        c.toss(&last);
        assert!(c.flying());
        let mut seen = Vec::new();
        for _ in 0..200 {
            let (p, m) = c.step(DT, (200.0, 900.0), 0.0, 1.5);
            if m == Moment::Landed {
                assert_eq!((p.x, p.y, p.side), (800.0, 300.0, 54.0));
            }
            if m != Moment::Going {
                seen.push(m);
            }
            if m == Moment::Done {
                break;
            }
        }
        assert_eq!(seen, [Moment::Landed, Moment::Done]);
    }
}
