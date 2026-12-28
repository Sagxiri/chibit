//! Hareketin ağırlığı: hazırlanma, gerilme, ezilme, savrulma. Karelere dokunmaz, yalnız nasıl
//! çizileceklerini belirler. Kararları `brain` verir; burası görüntüden ibarettir.

use std::f32::consts::{PI, TAU};

use crate::types::{Act, Anim, Pose, Rise, Temper};

/// Sönümlü yay.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spring {
    pub x: f32,
    pub v: f32,
}

impl Spring {
    /// `freq`: saniyedeki salınım; `damp`: 1 = taşmadan durur, küçükse sallanır.
    pub fn step(&mut self, target: f32, freq: f32, damp: f32, dt: f32) {
        let w = freq * TAU;
        let steps = (dt * 240.0).ceil().clamp(1.0, 60.0);
        let h = dt / steps;
        for _ in 0..steps as u32 {
            self.v += ((target - self.x) * w * w - 2.0 * damp * w * self.v) * h;
            self.x += self.v * h;
        }
        if !self.x.is_finite() || !self.v.is_finite() {
            *self = Spring::default();
        }
    }
}

/// Kareyi ayak noktasına göre çizme biçimi. Uzunluklar kare birimidir (208 = boy).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub sx: f32,
    pub sy: f32,
    /// Ayak çevresinde eğilme.
    pub lean: f32,
    /// Tutma noktası çevresinde sallanma.
    pub hang: f32,
    /// Ayakların yerden yüksekliği.
    pub lift: f32,
    /// Bu kadarı zemin çizgisinin altında kalır ve görünmez.
    pub sink: f32,
    pub alpha: f32,
}

impl Default for Look {
    fn default() -> Self {
        Look { sx: 1.0, sy: 1.0, lean: 0.0, hang: 0.0, lift: 0.0, sink: 0.0, alpha: 1.0 }
    }
}

/// Bu adımda doğan toz ve benzeri.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Puff {
    /// Yere iniş; 0..=1 şiddet.
    Land(f32),
    /// Sıçrarken yeri itme.
    Push,
    /// Koşarken arkada kalan toz; koşu yönü.
    Step(f32),
}

#[derive(Default)]
pub struct Motion {
    /// Huyun yaylanmaya ve nefese etkisi.
    pub temper: Temper,
    /// Basamakta geçen son sekişin payı.
    hop: f32,
    squash: Spring,
    lean: Spring,
    clock: f32,
    phase: f32,
    act: Option<Act>,
    fall: f32,
    old: Option<(f32, f32)>,
    vx: f32,
    dust: f32,
    beat: u32,
    beats: u32,
    turn: f32,
}

impl Motion {
    /// Dokunulunca jöle gibi titreme.
    pub fn poke(&mut self, force: f32) {
        self.squash.v += force;
    }

    /// `beat`: müzikteki vuruş sayacı. `s`: ekran pikseli / kare birimi.
    pub fn update(&mut self, dt: f32, p: &Pose, beat: u32, s: f32, puffs: &mut Vec<Puff>) -> Look {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.1) } else { 0.0 };
        self.clock += dt;
        let old = self.old.replace((p.x, p.y)).unwrap_or((p.x, p.y));
        let (mut vx, mut vy) = (0.0, 0.0);
        if dt > 0.0 {
            // Yer değiştirme (klasöre girip çıkma) hız sayılmaz.
            let (dx, dy) = (p.x - old.0, p.y - old.1);
            if dx.hypot(dy) < 400.0 * s {
                (vx, vy) = (dx / dt / s, dy / dt / s);
            }
        }
        self.vx += (vx - self.vx) * (dt * 14.0).min(1.0);

        let before = self.act.replace(p.act);
        let air = |a: Option<Act>| matches!(a, Some(Act::Air | Act::Ride(Rise::Glide | Rise::Steps, _)));
        if p.act == Act::Air && before.is_some() && !air(before) && vy < -200.0 {
            self.squash.v -= 1.6;
            puffs.push(Puff::Push);
        }
        if air(before) && !air(Some(p.act)) && p.act != Act::Held {
            let force = (self.fall / 1500.0).clamp(0.12, 1.0);
            let crisp = if matches!(before, Some(Act::Ride(Rise::Glide, _))) { 0.45 } else { 1.0 };
            self.squash.v += (1.2 + 3.4 * force) * self.temper.bounce * crisp;
            puffs.push(Puff::Land(force * crisp));
        }
        self.fall = if p.act == Act::Air { vy.max(0.0) } else { 0.0 };

        let mut look = Look { sink: p.sink, ..Look::default() };
        let (mut squash, mut lean) = (0.0, 0.0);
        let breathe = |rate: f32| (self.clock * TAU / rate).sin();
        match p.act {
            Act::Stand => {
                let deep = self.temper.breath;
                look.sy += 0.012 * deep * breathe(3.2 * deep.max(0.8));
                look.sx -= 0.006 * deep * breathe(3.2 * deep.max(0.8));
                if deep > 1.5 {
                    // Uykulu karakter dururken de hafifçe salınır.
                    lean = (self.clock * 1.15).sin() * 0.022 * (deep - 1.0).min(1.2);
                } else if self.temper.bounce < 0.4 {
                    // Ölçülü duruş: gereksiz yaylanma ve esneme kısılır.
                    look.sy = 1.0 + (look.sy - 1.0) * 0.5;
                    look.sx = 1.0 + (look.sx - 1.0) * 0.5;
                }
            }
            Act::Sleep => {
                look.sy += 0.028 * breathe(4.6);
                look.sx -= 0.016 * breathe(4.6);
            }
            Act::Crouch(k) => {
                let k = k.clamp(0.0, 1.0);
                squash = 0.13 * self.temper.bounce.min(1.2) * (1.0 - (1.0 - k) * (1.0 - k));
                lean = -0.03 * p.dir * k;
            }
            Act::Air => {
                // Piksel resim döndükçe ve esnedikçe bozulur; ikisi de az tutulur.
                squash = -(vy.abs() / 1900.0).min(1.0) * 0.05;
                lean = (vx / 700.0).clamp(-1.0, 1.0) * 0.07;
            }
            Act::Walk | Act::Run => {
                let run = p.act == Act::Run;
                let Temper { walk, run: pace, bounce, .. } = self.temper;
                self.phase += dt * if run { 21.0 * pace } else { 11.0 * walk };
                let bob = self.phase.sin().abs();
                look.lift = bob * bounce * if run { 9.0 } else { 3.5 };
                look.sy += (0.5 - bob) * bounce * if run { 0.07 } else { 0.025 };
                // Yorgun olan iki yana daha çok sallanır, ölçülü olan dik yürür.
                let sway = 0.025 * self.temper.breath;
                lean = p.dir * if run { 0.17 } else { 0.05 } * bounce.min(1.2) + self.phase.cos() * sway;
                self.dust += dt;
                if run && self.dust > 0.17 {
                    self.dust = 0.0;
                    puffs.push(Puff::Step(p.dir));
                }
            }
            Act::Dance if p.anim == Anim::Dance => {
                if beat != self.beat {
                    self.beats += 1;
                    self.squash.v += 1.4;
                }
                self.turn = 0.0;
                lean = (self.clock * 2.2).sin() * 0.035;
                look.lift = (self.clock * 4.4).sin().abs() * 4.5;
            }
            Act::Dance => {
                if beat != self.beat {
                    self.beats += 1;
                    self.squash.v += 4.2;
                    if self.beats.is_multiple_of(8) {
                        self.turn = 1.0;
                    }
                }
                let side = if self.beats.is_multiple_of(2) { 1.0 } else { -1.0 };
                lean = side * 0.17;
                look.lift = (self.squash.v.min(0.0) * -1.6).min(14.0);
                self.turn = (self.turn - dt * 2.2).max(0.0);
                // Kendi çevresinde dönüş: genişlik kosinüsle daralıp ters döner.
                look.sx *= (smooth(1.0 - self.turn) * TAU).cos();
            }
            Act::Lunge(k) => {
                let k = k.clamp(0.0, 1.0);
                squash = if k < 0.3 { 0.2 } else { -0.10 };
                lean = p.dir * if k < 0.3 { -0.16 } else { 0.24 * (1.0 - k) };
            }
            Act::Held => {
                look.hang = p.tilt;
                squash = -(self.vx.abs().max(vy.abs()) / 2600.0).min(1.0) * 0.13 - 0.03;
            }
            Act::Tumble(v) => {
                // Gövde geride kalır; çarpınca ezilme dışarıdan verilir.
                lean = (-v / 1100.0).clamp(-1.0, 1.0) * 0.42;
                squash = -(v.abs() / 2400.0).min(1.0) * 0.06;
            }
            Act::Throw(k) => {
                lean = p.dir * if k < 0.35 { -0.06 } else { 0.05 };
                squash = if k < 0.35 { 0.07 } else { -0.03 };
            }
            Act::Climb(k) => {
                // Çekerken uzar, tutunurken toplanır; ip hafifçe sallanır.
                squash = -0.05 * (k * TAU).sin();
                lean = 0.03 * (self.clock * 2.3).sin();
            }
            Act::Ride(Rise::Steps, f) => {
                if f < self.hop {
                    puffs.push(Puff::Push);
                }
                // Basamağa basınca çöker, havada uzar.
                squash = if f < 0.16 { 0.15 * (f / 0.16 * PI).sin() } else { -(vy.abs() / 1500.0).min(1.0) * 0.07 };
                lean = (self.vx / 600.0).clamp(-1.0, 1.0) * 0.10;
            }
            Act::Ride(Rise::Cloud, _) => {
                look.sy += 0.022 * breathe(4.6);
                look.sx -= 0.012 * breathe(4.6);
                lean = (self.vx / 300.0).clamp(-1.0, 1.0) * 0.05 + (self.clock * 1.7).sin() * 0.03;
            }
            Act::Ride(Rise::Glide, _) => {
                // Ölçülü, yönüne göre hafif eğimli süzülme.
                let speed = self.vx.hypot(vy);
                squash = -(speed / 1500.0).min(1.0) * 0.04;
                lean = p.dir * 0.065 + (self.vx / 900.0).clamp(-1.0, 1.0) * 0.055;
            }
            Act::Ride(..) => {
                // Gittiği yöne eğilir; hızlandıkça hafifçe uzar.
                let speed = self.vx.hypot(vy);
                squash = -(speed / 1200.0).min(1.0) * 0.06;
                lean = (self.vx / 520.0).clamp(-1.0, 1.0) * 0.20;
            }
            Act::Toss(k) => {
                // Yüklenir, doğrulurken fırlatır.
                squash = if k < 0.4 { 0.30 * smooth(k / 0.4) } else { -0.16 * (1.0 - smooth((k - 0.4) / 0.6)) };
                lean = p.dir * if k < 0.4 { -0.20 } else { 0.22 * (1.0 - smooth((k - 0.4) / 0.6)) };
            }
        }
        if p.act != Act::Dance {
            self.turn = 0.0;
        }
        self.beat = beat;
        self.hop = if let Act::Ride(Rise::Steps, f) = p.act { f } else { 0.0 };
        let damp = if p.act == Act::Dance { 0.34 } else { 0.5 };
        self.squash.step(squash, 3.8, damp, dt);
        self.lean.step(lean, 2.3, 0.45, dt);
        self.squash.x = self.squash.x.clamp(-0.4, 0.5);
        self.lean.x = self.lean.x.clamp(-0.6, 0.6);

        // Hacim korunur: kısalan genişler.
        let y = 1.0 - self.squash.x;
        look.sy *= y;
        look.sx *= 1.0 / y.sqrt();
        look.lean = self.lean.x;
        look.sx *= p.size;
        look.sy *= p.size;
        look
    }

    /// Yatay hız (kare birimi/sn); elde taşınan simge buna göre geride kalır.
    pub fn speed(&self) -> f32 {
        self.vx
    }
}

/// Klasöre girme ve çıkma sahnesinin bir anı. Uzunluklar kare birimi, klasörün ortasına göre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scene {
    /// Ayakların klasör ağzına göre yeri (y aşağı artar) ve karakterin boyu.
    pub y: f32,
    pub size: f32,
    pub stretch: f32,
    pub lean: f32,
    /// Klasörün önünden mi arkasından mı geçiyor; arkadaysa ön kapak onu örter.
    pub behind: bool,
    pub hidden: bool,
    pub folder: f32,
    pub folder_squash: f32,
    pub folder_angle: f32,
    /// Bu an geçilince kâğıtlar saçılır.
    pub burst: bool,
}

pub const ENTER_SECS: f32 = 1.75;
pub const LEAVE_SECS: f32 = 2.7;
/// Çıkışta bırakıldığı yükseklik.
pub const LEAVE_HEIGHT: f32 = 170.0;
/// Klasörün içine sığan boy.
const TINY: f32 = 0.40;
/// Klasör resminin üst kenarının ortadan uzaklığı (kenara oranı).
const RIM: f32 = 0.37;

/// `t`: sahnenin başından beri saniye. `unit`: klasörün ekrandaki kenarı, kare birimiyle.
pub fn enter_scene(t: f32, unit: f32) -> Scene {
    let part = |a: f32, b: f32| ((t - a) / (b - a)).clamp(0.0, 1.0);
    let rest = Scene {
        y: -unit * RIM,
        size: 1.0,
        stretch: 0.0,
        lean: 0.0,
        behind: false,
        hidden: false,
        folder: 1.0 + 0.55 * back(part(0.05, 0.40)),
        folder_squash: 0.0,
        folder_angle: 0.0,
        burst: false,
    };
    let big = 1.55;
    if t < 0.40 {
        // Kapağı ayağıyla yoklar: çömelir, klasör şişer.
        let k = part(0.0, 0.40);
        return Scene {
            stretch: 0.13 * smooth(k),
            folder_squash: 0.10 * (k * PI * 3.0).sin(),
            y: -unit * RIM * rest.folder,
            ..rest
        };
    }
    if t < 1.0 {
        // Sıçrayıp yükselir, küçülerek ağza dalar.
        let k = part(0.40, 1.0);
        let start = -unit * RIM * big;
        let end = unit * 0.5 * big + 208.0 * TINY;
        // Tepeye hızlı çıkar, asılı kalır, hızla iner.
        let y = if k < 0.45 {
            start - 165.0 * (1.0 - (1.0 - k / 0.45).powi(2))
        } else {
            start - 165.0 + (end - start + 165.0) * ((k - 0.45) / 0.55).powi(2)
        };
        let speed = if k < 0.45 { 1.0 - k / 0.45 } else { (k - 0.45) / 0.55 };
        return Scene {
            y,
            size: 1.0 + (TINY - 1.0) * smooth((k / 0.62).min(1.0)),
            stretch: -0.07 * speed,
            behind: k > 0.5,
            folder: big,
            ..rest
        };
    }
    // Yutar: ezilir, kabarır, titreyerek durulur.
    let k = part(1.0, ENTER_SECS);
    let ring = (-k * 4.2).exp();
    Scene {
        hidden: true,
        behind: true,
        folder: 1.0 + 0.55 * (1.0 - smooth(part(1.35, ENTER_SECS))),
        folder_squash: 0.30 * ring * (k * TAU * 2.4).cos(),
        folder_angle: 0.10 * ring * (k * TAU * 3.0).sin(),
        burst: true,
        ..rest
    }
}

pub fn leave_scene(t: f32, unit: f32) -> Scene {
    let part = |a: f32, b: f32| ((t - a) / (b - a)).clamp(0.0, 1.0);
    let big = 1.55;
    let deep = unit * 0.5 * big + 208.0 * TINY;
    // Baş ve omuzlar görünecek kadar.
    let peek = unit * 0.02 * big + 208.0 * TINY * 0.42;
    let rest = Scene {
        y: deep,
        size: TINY,
        stretch: 0.0,
        lean: 0.0,
        behind: true,
        hidden: false,
        folder: 1.0 + 0.55 * back(part(0.0, 0.35)),
        folder_squash: 0.0,
        folder_angle: 0.0,
        burst: false,
    };
    if t < 0.75 {
        // İçeriden dürter: iki kıpırtı.
        let k = part(0.0, 0.75);
        return Scene {
            hidden: true,
            folder_angle: 0.13 * (k * TAU * 3.0).sin() * (k * PI).sin(),
            folder_squash: 0.12 * (k * TAU * 2.0).sin(),
            ..rest
        };
    }
    if t < 1.95 {
        // Başını çıkarır, bir sola bir sağa bakar, geri çekilir.
        let up = back(part(0.75, 1.0));
        let down = smooth(part(1.75, 1.95));
        let side = smooth(part(1.05, 1.2)) - 2.0 * smooth(part(1.38, 1.53)) + smooth(part(1.68, 1.8));
        return Scene {
            y: deep + (peek - deep) * up + 34.0 * down,
            lean: -0.24 * side,
            folder: big,
            folder_squash: 0.16 * down,
            ..rest
        };
    }
    // Ok gibi fırlar, büyür.
    let k = part(1.95, LEAVE_SECS);
    let from = peek + 34.0;
    let ring = (-k * 3.0).exp();
    Scene {
        y: from + (-LEAVE_HEIGHT - from) * (1.0 - (1.0 - k).powi(3)),
        size: TINY + (1.0 - TINY) * smooth(k),
        stretch: -0.08 * (1.0 - k),
        behind: k < 0.22,
        folder: 1.0 + 0.55 * (1.0 - smooth(k)),
        folder_squash: 0.28 * ring * (k * TAU * 1.8).cos() * (1.0 - k),
        burst: true,
        ..rest
    }
}

pub fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Hedefi biraz aşıp geri gelir.
pub fn back(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * k * k * k + 1.7 * k * k
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Anim;

    const DT: f32 = 1.0 / 60.0;

    fn pose(act: Act, y: f32) -> Pose {
        Pose { act, y, ..Pose::at(500.0, y, Anim::Idle) }
    }

    #[test]
    fn jump_squashes_stretches_and_settles() {
        let mut m = Motion::default();
        let mut puffs = Vec::new();
        let mut look = Look::default();
        for i in 0..16 {
            look = m.update(DT, &pose(Act::Crouch(i as f32 / 15.0), 900.0), 0, 1.0, &mut puffs);
        }
        assert!((0.82..0.93).contains(&look.sy) && look.sx > 1.03, "{look:?}");
        let (mut y, mut tall) = (900.0, 0.0_f32);
        for _ in 0..12 {
            y -= 14.0;
            tall = tall.max(m.update(DT, &pose(Act::Air, y), 0, 1.0, &mut puffs).sy);
        }
        assert!((1.02..1.15).contains(&tall), "{tall}");
        for _ in 0..12 {
            y += 14.0;
            m.update(DT, &pose(Act::Air, y), 0, 1.0, &mut puffs);
        }
        let mut flat = 1.0_f32;
        for _ in 0..180 {
            look = m.update(DT, &pose(Act::Stand, y), 0, 1.0, &mut puffs);
            flat = flat.min(look.sy);
        }
        assert!((0.75..0.96).contains(&flat), "{flat}");
        assert!((look.sy - 1.0).abs() < 0.03 && look.lean.abs() < 0.01, "{look:?}");
        assert!(matches!(puffs[..], [Puff::Push, Puff::Land(_)]), "{puffs:?}");
    }

    #[test]
    fn dance_follows_the_beat() {
        let mut m = Motion::default();
        let (mut left, mut right, mut mirrored) = (false, false, false);
        for i in 0..600u32 {
            let l = m.update(DT, &pose(Act::Dance, 900.0), i / 30, 1.0, &mut Vec::new());
            left |= l.lean < -0.1;
            right |= l.lean > 0.1;
            mirrored |= l.sx < -0.8;
        }
        assert!(left && right && mirrored);
    }

    /// Sahnelerde hiçbir şey bir kareden öbürüne sıçramaz.
    #[test]
    fn folder_scenes_are_continuous() {
        for (scene, secs) in [
            (enter_scene as fn(f32, f32) -> Scene, ENTER_SECS),
            (leave_scene as fn(f32, f32) -> Scene, LEAVE_SECS),
        ] {
            let mut old = scene(0.0, 78.0);
            for i in 1..=(secs * 240.0) as u32 {
                let new = scene(i as f32 / 240.0, 78.0);
                assert!((new.folder - old.folder).abs() < 0.05, "{i}: {old:?} {new:?}");
                assert!((new.folder_squash - old.folder_squash).abs() < 0.32, "{i}");
                if !new.hidden && !old.hidden {
                    assert!((new.y - old.y).abs() < 14.0, "{i}: {} {}", old.y, new.y);
                    assert!((new.size - old.size).abs() < 0.03, "{i}");
                    assert!((new.lean - old.lean).abs() < 0.05, "{i}");
                }
                old = new;
            }
        }
        let end = leave_scene(LEAVE_SECS, 78.0);
        assert!((end.y + LEAVE_HEIGHT).abs() < 0.5 && (end.size - 1.0).abs() < 0.01);
        assert!(enter_scene(0.99, 78.0).behind && enter_scene(1.2, 78.0).hidden);
    }

    #[test]
    fn bad_numbers_do_not_stick() {
        let mut m = Motion::default();
        for dt in [f32::NAN, f32::INFINITY, -1.0, 100.0] {
            m.update(dt, &pose(Act::Air, 1.0e9), 0, 1.0, &mut Vec::new());
        }
        let l = m.update(DT, &pose(Act::Stand, 900.0), 0, 1.0, &mut Vec::new());
        assert!(l.sx.is_finite() && l.sy.is_finite() && l.lean.is_finite());
    }
}
