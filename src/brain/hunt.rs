//! İmleci havada yakalama ve sarsılan klasör penceresinde savrulma.

use super::*;

/// İmlece çıkan ipin zemini yoktur; yerine bu kimlik geçer.
pub(super) const PREY: isize = isize::MIN;
/// İmleç ayaklardan bu kadar yukarıdaysa koşarak yetişilmez.
const OUT_OF_REACH: f32 = 215.0;
/// Yakaladığında imlecin ayaklardan yüksekliği.
const GRIP: f32 = 125.0;
/// Ekranın üst kenarına en çok bu kadar yaklaşır.
const TOP: f32 = 150.0;
/// Yakaladığı imleç bu kadar oynamadan yeniden yakalanmış sayılmaz.
const FRESH: f32 = 150.0;
/// İpli karakter bu kadar yaklaşınca ipi atar.
const ROPE_SPAN: f32 = 330.0;
const HUNT_SECS: f32 = 9.0;
const HOVER_SECS: f32 = 1.1;
/// Bir sekişin süresi ve en uzun adımı.
const STEP_SECS: f32 = 0.42;
const STEP_SPAN: f32 = 210.0;

/// Pencere bundan hızlı çekilirse karakter ayakta kalamaz (kare birimi/sn).
const SHOVE: f32 = 850.0;
/// Yerdeki sürtünme; büyüdükçe pencereye çabuk uyar.
const DRAG: f32 = 3.0;
const HALF: f32 = 46.0;

/// İçinde bulunduğu klasör penceresi: hızı ve yan duvarları.
#[derive(Clone, Copy, Debug)]
pub(super) struct Room {
    v: f32,
    left: f32,
    right: f32,
}

impl Brain {
    /// İmlecin peşinde; imleç bu sırada her karede okunmalı.
    pub fn hunting(&self) -> bool {
        self.prey || matches!(self.state, State::Hunt { .. } | State::Hover)
    }

    /// İmleci yakalamak için ayakların varması gereken yer.
    fn spot(&self, world: &World, s: f32) -> Option<(f32, f32)> {
        let (cx, cy) = world.cursor;
        if !cx.is_finite() || !cy.is_finite() {
            return None;
        }
        let a = nearest_area(world, cx, cy)?;
        let x = clamp_inner(cx, a.left, a.right, BODY * s);
        Some((x, (cy + GRIP * s).max(a.top + TOP * s).min(a.bottom)))
    }

    /// Son yakalamadan sonra imleç yer değiştirdi mi.
    fn moved_on(&self, world: &World, s: f32) -> bool {
        self.prize
            .is_none_or(|p| (p.0 - world.cursor.0).hypot(p.1 - world.cursor.1) > FRESH * s)
    }

    /// Koşarak yetişilemeyecek kadar yüksekte bir imleç varsa peşinden havalanır.
    pub(super) fn take_off(&mut self, world: &World, s: f32) -> bool {
        if self.ball > 0.0 || !self.eager() || self.y - world.cursor.1 <= OUT_OF_REACH * s || !self.moved_on(world, s) {
            return false;
        }
        let Some((tx, ty)) = self.spot(world, s).filter(|p| self.y - p.1 > 60.0 * s) else {
            return false;
        };
        if self.rise != Rise::Rope {
            self.support = None;
            self.sleeping = false;
            self.prey = true;
            (self.airtime, self.hops) = (0.0, 0);
            let at = (self.x, self.y);
            self.enter(State::Hunt { vx: 0.0, vy: 0.0, from: at, to: at, hop: 1.0 }, HUNT_SECS);
            if (tx - self.x).abs() > 1.0 {
                self.face = (tx - self.x).signum();
            }
            return true;
        }
        let dx = tx - self.x;
        if dx.abs() > ROPE_SPAN * s {
            return false;
        }
        let mut dir = if dx.abs() > 1.0 { dx.signum() } else { self.face };
        if !on_screen(world, tx - dir * (HAND + BODY) * s, self.y) {
            dir = -dir;
        }
        let x = tx - dir * HAND * s;
        self.prey = true;
        let ty = ty - GRIP * s;
        if (x - self.x).abs() > 24.0 * s {
            self.enter(State::Reach { x, dir, tx, ty }, 3.0);
        } else {
            self.enter(State::Throw { dir, tx, ty }, THROW_SECS);
        }
        true
    }

    /// İpin ucu kaçan imleci bu hızla izler.
    pub(super) fn lead(&self, h: f32, world: &World, s: f32, at: (f32, f32), speed: f32) -> (f32, f32) {
        let Some((x, y)) = self.spot(world, s) else { return at };
        let (dx, dy) = (x - at.0, y - GRIP * s - at.1);
        let k = (speed * s * h / dx.hypot(dy).max(1e-3)).min(1.0);
        (at.0 + dx * k, at.1 + dy * k)
    }

    /// İmlece taktığı ipe tırmanır.
    pub(super) fn climb_to_prey(&mut self, h: f32, world: &World, s: f32, old: (f32, f32)) {
        let (tx, ty) = self.lead(h, world, s, old, 260.0);
        let gone = (world.cursor.0 - tx).hypot(world.cursor.1 - ty) > 520.0 * s;
        // `>=` olmadığı için sayı olmayan uzaklık da kaçmış sayılır.
        if gone || !world.cursor.0.is_finite() || !self.eager() || self.t >= self.dur {
            self.fall(0.0, 0.0, false);
            return;
        }
        self.state = State::Climb { id: PREY, tx, ty };
        self.x += (tx - self.face * HAND * s - self.x) * (h * 9.0).min(1.0);
        if let Some(r) = &mut self.rope {
            (r.x, r.top) = (tx, ty);
        }
        self.y -= 1.5 * CLIMB_SPEED * s * (1.0 - (self.t * PULLS * TAU).cos()) * h;
        if self.y <= ty + GRIP * s {
            self.seize(world);
        }
    }

    /// İmlece yetişti.
    fn seize(&mut self, world: &World) {
        self.prize = Some(world.cursor);
        if self.game > 0.0 {
            self.catches += 1;
            self.react(Reaction::Caught);
        } else {
            self.come = 0.0;
            self.react(Reaction::Hello);
        }
        self.enter(State::Hover, HOVER_SECS);
    }

    /// Havada bir adım: huyuna göre süzülür, bulutla gider veya basamaktan seker.
    pub(super) fn hunt(&mut self, h: f32, world: &World, s: f32, v: (f32, f32), from: (f32, f32), to: (f32, f32), hop: f32) {
        self.airtime += h;
        let goal = self.spot(world, s).filter(|_| self.eager() && self.ball <= 0.0 && self.airtime < HUNT_SECS);
        let Some(goal) = goal else {
            self.come_down(world, s);
            return;
        };
        let floor = floor_below(world, self.x, self.y - 1.0).unwrap_or(f32::INFINITY);
        if goal.1 >= floor - 30.0 * s && self.y >= floor - 150.0 * s && self.airtime > 0.6 {
            // İmleç yere indi; gerisini koşarak kovalar.
            self.fall(0.0, 0.0, false);
            return;
        }
        let (dx, dy) = (goal.0 - self.x, goal.1 - self.y);
        let (cx, cy) = world.cursor;
        let held = (cx - self.x).abs() < 46.0 * s && (60.0 * s..205.0 * s).contains(&(self.y - cy));
        if (held && self.airtime > 0.5) || dx.hypot(dy) < 22.0 * s {
            self.seize(world);
            return;
        }
        let pace = 0.75 + 0.25 * self.temper.run;
        if self.rise == Rise::Steps {
            let (mut from, mut to, mut hop) = (from, to, hop + h / STEP_SECS);
            if hop >= 1.0 {
                (from, hop) = (to, 0.0);
                let (dx, dy) = (goal.0 - from.0, goal.1 - from.1);
                let k = (STEP_SPAN * s / dx.hypot(dy).max(1e-3)).min(1.0);
                to = (from.0 + dx * k, from.1 + dy * k);
                self.hops += 1;
                if dx.abs() > 8.0 * s {
                    self.face = dx.signum();
                }
            }
            // Basamağa basınca bir an durur, sonra yaylanır.
            let g = ((hop - 0.16) / 0.84).clamp(0.0, 1.0);
            let arc = 4.0 * g * (1.0 - g) * (34.0 * s + (from.1 - to.1).max(0.0) * 0.30);
            self.x = from.0 + (to.0 - from.0) * smooth(g);
            self.y = from.1 + (to.1 - from.1) * g - arc;
            self.state = State::Hunt { vx: 0.0, vy: 0.0, from, to, hop };
            return;
        }
        let (top, pull) = if self.rise == Rise::Cloud { (340.0, 700.0) } else { (680.0, 1750.0) };
        let (top, pull) = (top * pace * s, pull * s);
        let far = dx.hypot(dy).max(1e-3);
        // Hedefe yaklaşırken yavaşlar, kalkışta yavaş başlar.
        let speed = top.min((2.0 * pull * 0.6 * far).sqrt()) * smooth(self.airtime / 0.55).max(0.12);
        let (ax, ay) = (dx / far * speed - v.0, dy / far * speed - v.1);
        let k = (pull * h / ax.hypot(ay).max(1e-3)).min(1.0);
        let (vx, vy) = (v.0 + ax * k, v.1 + ay * k);
        self.x += vx * h;
        self.y += vy * h;
        if vx.abs() > 40.0 * s {
            self.face = vx.signum();
        }
        self.state = State::Hunt { vx, vy, from, to, hop };
    }

    /// Yakaladıktan sonra havada durur; oyunda imleç kaçarsa peşini bırakmaz.
    pub(super) fn hover(&mut self, h: f32, world: &World, s: f32) {
        self.airtime += h;
        if self.rope.is_none() {
            self.y += (self.t * 5.0).cos() * 16.0 * s * h;
        }
        if self.t < self.dur {
            return;
        }
        if self.game > 0.0 && self.rope.is_none() {
            if self.moved_on(world, s) {
                let at = (self.x, self.y);
                (self.airtime, self.hops) = (0.5, 1);
                self.enter(State::Hunt { vx: 0.0, vy: 0.0, from: at, to: at, hop: 1.0 }, HUNT_SECS);
                return;
            }
            if self.t < 2.0 * HOVER_SECS {
                return;
            }
        }
        self.come_down(world, s);
    }

    /// Havadan altındaki ilk sağlam yere iner.
    fn come_down(&mut self, world: &World, s: f32) {
        self.prey = false;
        if let Some(r) = self.rope {
            match floor_below(world, self.x, self.y + 1.0) {
                Some(to) => self.enter(State::Slide { x: r.x, to }, 20.0),
                None => self.fall(0.0, 0.0, false),
            }
            return;
        }
        let below = world
            .surfaces
            .iter()
            .filter(|p| p.id >= 0 && valid(p) && p.y >= self.y)
            .filter(|p| {
                let ledge = if p.id == 0 { 0.0 } else { LEDGE * s };
                self.x >= p.left + ledge && self.x <= p.right - ledge
            })
            .filter(|p| p.id == 0 || stands(world, p.id, self.x, p.y, s))
            .min_by(|a, b| a.y.total_cmp(&b.y))
            .copied();
        match below {
            Some(p) if p.y - self.y > 70.0 * s => self.set_off(p.id, self.x, p.y, s),
            _ => self.fall(0.0, 0.0, false),
        }
    }

    /// Havadaki avın ve duruşun çizimi; ipte yoktur.
    pub(super) fn hunt_view(&self) -> Option<Ride> {
        let mut pads = [(0.0, 0.0, 0.0); 3];
        let t = self.airtime;
        let (k, glow) = match self.state {
            _ if self.rise == Rise::Rope => return None,
            State::Hunt { from, to, hop, .. } if self.rise == Rise::Steps => {
                let old = if self.hops > 1 { 1.0 - smooth((hop - 0.45) / 0.55) } else { 0.0 };
                let dip = if hop < 0.3 { (hop / 0.3 * std::f32::consts::PI).sin() * 5.0 * self.scale } else { 0.0 };
                pads[0] = (from.0, from.1 + dip, old);
                pads[1] = (to.0, to.1, smooth(hop / 0.8));
                (0.5, 1.0)
            }
            State::Hover if self.rise == Rise::Steps => {
                pads[0] = (self.x, self.y, 1.0);
                (0.5, 1.0)
            }
            State::Hunt { .. } | State::Hover if self.rise == Rise::Cloud => {
                // Yıldızlar bulutun çevresinde kesintisiz döner.
                (0.35 + (t * 0.11) % (1.0 / 3.0), smooth(t / 0.55))
            }
            State::Hunt { .. } => (0.3 + (t * 0.35) % 0.5, 1.0 - smooth(t / 0.9)),
            State::Hover => (0.9, 1.0),
            _ => return None,
        };
        Some(Ride { rise: self.rise, k, glow, pads })
    }

    /// Klasör penceresinin son hareketi; hızlı çekilirse karakter yerinde kalır, duvar ona gelir.
    pub fn room_moved(&mut self, dx: f32, dy: f32, dt: f32, walls: (f32, f32), scale: f32) {
        let s = finite(scale, 1.0).max(0.1);
        let v = if dt > 0.0 { finite(dx / dt, 0.0).clamp(-9000.0, 9000.0) } else { 0.0 };
        let old = self.room.map_or(0.0, |r| r.v);
        let v = old + (v - old) * (dt * 26.0).clamp(0.0, 1.0);
        self.room = Some(Room { v, left: walls.0, right: walls.1 });
        if matches!(self.state, State::Tumble { .. }) {
            self.shift(0.0, dy);
            return;
        }
        let loose = self.grounded()
            && !self.on_stage()
            && !self.roped()
            && !matches!(self.state, State::Crouch { .. } | State::Duck | State::Lurk | State::Peek);
        if loose && v.abs() > SHOVE * s {
            if self.sleeping {
                self.react(Reaction::Woken);
            }
            (self.sleeping, self.nap) = (false, false);
            (self.bumps, self.calm) = (0, 0.0);
            self.shift(0.0, dy);
            self.enter(State::Tumble { vx: 0.0 }, 9.0);
        } else {
            self.shift(dx, dy);
        }
    }

    /// Artık bir klasör penceresinde değil.
    pub fn room_gone(&mut self) {
        self.room = None;
    }

    /// Kayar, duvara çarpıp geri seker; pencere durulunca başı döner.
    pub(super) fn tumble(&mut self, h: f32, s: f32, vx: f32) {
        let Some(room) = self.room else {
            self.fall(0.0, 0.0, false);
            return;
        };
        let mut vx = vx + (room.v - vx) * (h * DRAG).min(1.0);
        self.x += vx * h;
        let (lo, hi) = (room.left + HALF * s, room.right - HALF * s);
        let side = if self.x < lo { -1.0 } else if self.x > hi { 1.0 } else { 0.0 };
        if side != 0.0 && lo < hi {
            self.x = self.x.clamp(lo, hi);
            // Duvarla gövdenin birbirine yaklaşma hızı.
            let hit = (vx - room.v) * side;
            if hit > 280.0 * s {
                self.bumps += 1;
                self.face = side;
                self.event = Some(Event::Bump { side, force: (hit / (2200.0 * s)).clamp(0.25, 1.0) });
            }
            vx = room.v - side * hit.max(0.0) * 0.38;
        }
        self.state = State::Tumble { vx };
        let still = room.v.abs() < 90.0 * s && (vx - room.v).abs() < 130.0 * s;
        self.calm = if still { self.calm + h } else { 0.0 };
        if self.calm < 0.25 && self.t < self.dur {
            return;
        }
        if self.bumps >= 2 {
            self.react(Reaction::Dizzy);
            self.enter(State::Dizzy, 2.6);
        } else {
            self.enter(State::Land, 0.3);
        }
    }

    /// Savrulurken pencereye göre hızı (kare birimi/sn).
    pub(super) fn slip(&self) -> f32 {
        match (self.state, self.room) {
            (State::Tumble { vx }, Some(r)) => (vx - r.v) / self.scale,
            _ => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Act;

    const DT: f32 = 1.0 / 60.0;

    fn world() -> World {
        World {
            areas: vec![Rect { left: 0.0, top: 0.0, right: 1920.0, bottom: 1040.0 }],
            surfaces: vec![Surface { id: 0, left: 0.0, right: 1920.0, y: 1040.0 }],
            cursor: (1200.0, 260.0),
            hour: 14,
            ..World::default()
        }
    }

    fn on_floor(w: &World, rise: Rise, x: f32) -> Brain {
        let mut b = Brain::new(5, x, 1000.0);
        b.rise = rise;
        b.climbs = true;
        for _ in 0..120 {
            b.tick(DT, w, &[], 1.0);
        }
        b.enter(State::Idle, f32::INFINITY);
        b
    }

    const WAYS: [Rise; 4] = [Rise::Rope, Rise::Glide, Rise::Steps, Rise::Cloud];

    #[test]
    fn everyone_reaches_a_high_cursor_in_their_own_way() {
        for rise in WAYS {
            for (x, y) in [(1200.0, 260.0), (30.0, 8.0), (1900.0, 500.0)] {
                let mut w = world();
                w.cursor = (x, y);
                let mut b = on_floor(&w, rise, 700.0);
                let mut p = b.tick(DT, &w, &[Input::Come], 1.0);
                let (mut met, mut own, mut old) = (None, false, (p.x, p.y));
                for i in 0..(24.0 / DT) as u32 {
                    p = b.tick(DT, &w, &[], 1.0);
                    // Işınlanmaz.
                    assert!((p.x - old.0).hypot(p.y - old.1) < 60.0, "{rise:?} {i}");
                    old = (p.x, p.y);
                    own |= match rise {
                        Rise::Rope => matches!(p.act, Act::Climb(_)) && p.rope.is_some(),
                        r => matches!(p.act, Act::Ride(a, _) if a == r) && p.ride.is_some(),
                    };
                    if p.reaction == Some(Reaction::Hello) {
                        met = Some((i, p.x, p.y));
                    }
                    if met.is_some_and(|m| i > m.0 + 60) && b.grounded() {
                        break;
                    }
                }
                let (_, mx, my) = met.unwrap_or_else(|| panic!("{rise:?} {x} {y}: yetişemedi"));
                assert!(own && (mx - x).abs() < 120.0 && (my - y - GRIP).abs() < 150.0, "{rise:?} {mx} {my}");
                assert!(b.grounded() && p.y == 1040.0 && !b.hunting(), "{rise:?} {:?}", b.state);
            }
        }
    }

    #[test]
    fn game_goes_on_in_the_air_and_one_place_counts_once() {
        for rise in WAYS {
            let mut w = world();
            let mut b = on_floor(&w, rise, 1100.0);
            let (mut caught, mut over) = (0, None);
            let mut input = Some(Input::Game);
            for i in 0..(40.0 / DT) as u32 {
                // İmleç altı saniyede bir yer değiştirir.
                w.cursor = [(1200.0, 260.0), (800.0, 420.0)][(i as f32 * DT / 6.0) as usize % 2];
                match b.tick(DT, &w, input.take().as_slice(), 1.0).reaction {
                    Some(Reaction::Caught) => caught += 1,
                    Some(Reaction::GameOver(n)) => over = Some(n),
                    _ => {}
                }
            }
            assert!((2..=6).contains(&caught) && over == Some(caught), "{rise:?} {caught} {over:?}");
            assert!(b.grounded() && !b.hunting(), "{rise:?}");
        }
    }

    #[test]
    fn lands_when_the_cursor_comes_down_or_it_is_grabbed() {
        for rise in WAYS {
            let mut w = world();
            let mut b = on_floor(&w, rise, 1000.0);
            b.tick(DT, &w, &[Input::Game], 1.0);
            for _ in 0..90 {
                b.tick(DT, &w, &[], 1.0);
            }
            assert!(b.hunting(), "{rise:?}");
            w.cursor = (300.0, 1000.0);
            for _ in 0..(10.0 / DT) as u32 {
                b.tick(DT, &w, &[], 1.0);
            }
            assert!(b.catches >= 1 && b.grounded(), "{rise:?} {} {:?}", b.catches, b.state);
            w.cursor = (1000.0, 200.0);
            for _ in 0..80 {
                b.tick(DT, &w, &[], 1.0);
            }
            b.tick(DT, &w, &[Input::Grab], 1.0);
            assert!(b.state == State::Held && !b.hunting(), "{rise:?}");
        }
    }

    #[test]
    fn comes_down_onto_the_window_below() {
        for rise in WAYS {
            for seed in 1..=12 {
                let mut w = World {
                    areas: vec![Rect { left: 0.0, top: 0.0, right: 1280.0, bottom: 800.0 }],
                    surfaces: vec![
                        Surface { id: 0, left: 0.0, right: 1280.0, y: 800.0 },
                        Surface { id: 7, left: 300.0, right: 785.0, y: 380.0 },
                    ],
                    cursor: (640.0, 150.0),
                    hour: 14,
                    ..World::default()
                };
                let mut b = Brain::new(seed, 700.0, 790.0);
                (b.rise, b.climbs) = (rise, true);
                for _ in 0..120 {
                    b.tick(DT, &w, &[], 1.0);
                }
                b.enter(State::Idle, f32::INFINITY);
                let mut input = Some(Input::Come);
                let met = (0..(20.0 / DT) as u32)
                    .any(|_| b.tick(DT, &w, input.take().as_slice(), 1.0).reaction == Some(Reaction::Hello));
                assert!(met, "{rise:?} {seed}: yetişemedi");
                w.cursor = (1200.0, 780.0);
                let landed = (0..(8.0 / DT) as u32).find_map(|_| {
                    let p = b.tick(DT, &w, &[], 1.0);
                    (b.grounded() && !b.hunting()).then_some(p.y)
                });
                // İple inen yere kadar kayar, öbürleri altındaki pencereye konar.
                let floor = if rise == Rise::Rope { 800.0 } else { 380.0 };
                assert_eq!(landed, Some(floor), "{rise:?} {seed} {:?}", b.state);
            }
        }
    }

    /// Pencereyi `at(t)` yoluyla oynatır; olayları ve son duruşu döndürür.
    fn shaken(secs: f32, at: impl Fn(f32) -> f32) -> (Vec<Event>, Vec<Reaction>, Brain) {
        let room = |x: f32| World {
            areas: vec![Rect { left: x, top: 200.0, right: x + 700.0, bottom: 700.0 }],
            surfaces: vec![Surface { id: 0, left: x, right: x + 700.0, y: 700.0 }],
            hour: 14,
            ..World::default()
        };
        let mut b = Brain::new(9, 950.0, 690.0);
        let mut old = 600.0;
        let (mut events, mut reactions) = (Vec::new(), Vec::new());
        for i in 0..((secs + 5.0) / DT) as u32 {
            let t = i as f32 * DT - 1.0;
            let x = 600.0 + at(t.clamp(0.0, secs));
            b.room_moved(x - old, 0.0, DT, (x, x + 700.0), 1.0);
            old = x;
            let p = b.tick(DT, &room(x), &[], 1.0);
            assert!(p.x >= x && p.x <= x + 700.0, "{t} {} {x}", p.x);
            assert!(t < -0.5 || p.y == 700.0, "{t} {}", p.y);
            events.extend(p.event);
            reactions.extend(p.reaction);
        }
        (events, reactions, b)
    }

    #[test]
    fn shaking_the_folder_throws_it_against_the_walls() {
        let (events, reactions, b) = shaken(2.4, |t| 320.0 * (t * TAU * 1.6).sin());
        let sides: Vec<f32> = events.iter().filter_map(|e| if let Event::Bump { side, .. } = e { Some(*side) } else { None }).collect();
        assert!(sides.contains(&-1.0) && sides.contains(&1.0) && sides.len() <= 24, "{sides:?}");
        assert!(reactions.contains(&Reaction::Dizzy) && b.bumps >= 2);
        // Yavaşça taşınan pencerede ayakta kalır.
        let (events, reactions, _) = shaken(3.0, |t| 260.0 * t / 3.0);
        assert!(events.is_empty() && !reactions.contains(&Reaction::Dizzy), "{events:?}");
    }
}
