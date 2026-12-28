//! Karakterin davranışı ve fiziği. Saf mantık; Windows çağrısı yoktur.

mod hunt;

use std::f32::consts::TAU;

use crate::motion::{ENTER_SECS, LEAVE_HEIGHT, LEAVE_SECS, back, smooth};
use crate::types::{
    Act, Anim, Errand, Event, Folder, IconSpot, Input, Nature, Pose, Reaction, Rect, Ride, Rise, Rope, Surface, Temper,
    Trick, World,
};

// Uzunluk ve hızlar scale = 1.0 içindir; kullanırken ölçekle çarpılır.
const GRAVITY: f32 = 2200.0;
const MAX_FALL: f32 = 2600.0;
const MAX_THROW: f32 = 2200.0;
const WALK_SPEED: f32 = 70.0;
const RUN_SPEED: f32 = 230.0;
/// Ekran kenarında bırakılan yarım gövde payı.
const BODY: f32 = 40.0;
/// Pencere kenarında bırakılan pay.
const LEDGE: f32 = 18.0;
/// Pencere üstünde durmak için gereken boşluk.
const HEADROOM: f32 = 150.0;
/// Simgenin üstünde durmak için yeten boşluk; şapkası biraz kesilse de bırakıldığı simgede durur.
const ICON_HEADROOM: f32 = 115.0;
/// Zemin görünmez olunca düşmeden önceki bekleme; ipucu kutusu gibi anlık örtüler düşürmesin.
const GRACE: f32 = 0.25;
/// Bir sıçrayışta aşılan en uzak yatay mesafe.
const LEAP_SPAN: f32 = 380.0;
/// Üstüne ulaşılamayan klasöre bu kadar altından girer.
const UNDER: f32 = 200.0;
/// İpsiz yolculukta kalkış hazırlığı (süzülme, bulut) ve bir sekişin süresi.
const GATHER_SECS: f32 = 0.42;
const FORM_SECS: f32 = 0.75;
const HOP_SECS: f32 = 0.50;
/// Bulutun kalınlığı: oturan karakter bu kadar yükselir.
const CLOUD: f32 = 26.0;
/// Uçarken tavandan sekme yüksekliği.
const CEILING: f32 = 100.0;
/// Tutulurken ayakların imlecin ne kadar altında kaldığı.
const GRAB_DROP: f32 = 170.0;
/// Yürürken çıkılıp inilebilen basamak.
const STEP: f32 = 40.0;
const MAX_RISE: f32 = 900.0;
const MAX_DROP: f32 = 900.0;
const MAX_DT: f32 = 0.25;
const SUBSTEP: f32 = 1.0 / 60.0;
/// Fırlatılınca bundan hızlı çarparsa başı döner.
const HARD_LANDING: f32 = 1900.0;
/// Bundan hızlı geçen imleç ürkütür (piksel/saniye).
const SCARY_SPEED: f32 = 4000.0;
const GAME_SECS: f32 = 30.0;
const BALL_SECS: f32 = 45.0;
const SEEK_SECS: f32 = 60.0;
/// Zıplarken yerçekimi hafifler; havada biraz asılı kalır.
const JUMP_GRAVITY: f32 = 0.62;
/// Tepeden sonra daha hızlı iner; ağırlığı böyle hissedilir.
const DROP_GRAVITY: f32 = 0.95;
/// Bundan yükseğe zıplamaz, iple tırmanır; bundan alçağa atlamaz, iple iner.
const HOP: f32 = 150.0;
const LONG_DROP: f32 = 260.0;
/// Elin gövde ortasına uzaklığı: ip buradan geçer.
const HAND: f32 = 54.0;
const CLIMB_SPEED: f32 = 215.0;
/// Saniyedeki kol çekişi.
const PULLS: f32 = 1.9;
const SLIDE_SPEED: f32 = 430.0;
const THROW_SECS: f32 = 0.6;
const DUCK_SECS: f32 = 0.45;
const PEEK_SECS: f32 = 1.7;
/// Peş peşe bu kadar tıklanınca kaçar.
const TOO_MANY_CLICKS: f32 = 3.5;

#[derive(Clone, Copy, Debug, PartialEq)]
enum After {
    Idle,
    Wave,
    Talk,
    Happy,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Idle,
    Think,
    Play,
    Talk,
    Wave,
    Land,
    Happy,
    Dizzy,
    Dash,
    /// Oyuncak bebeği çağırır, tutar, kaldırır.
    Doll,
    /// Simgeye doğru koşar.
    Go {
        dir: f32,
    },
    /// Klasöre girerken küçülür; sonra program onu taşıyana kadar görünmez.
    Enter(isize),
    Gone,
    /// Klasörden çıkma sahnesi.
    Leave(isize),
    Dance,
    /// Taşıdığını fırlatır.
    Toss,
    /// Topa vurur.
    Kick,
    /// Gelen topu ikiye keser.
    Cut,
    /// Havada imlecin peşinde; `from`, `to`: bastığı ve basacağı basamak, `hop`: sekişin payı.
    Hunt {
        vx: f32,
        vy: f32,
        from: (f32, f32),
        to: (f32, f32),
        hop: f32,
    },
    /// İmleci yakaladı: olduğu yükseklikte bir an durur.
    Hover,
    /// Sarsılan klasör penceresinde savruluyor; `vx`: ekrandaki hızı.
    Tumble {
        vx: f32,
    },
    /// Saklambaç: aşağı kayar, görünmeden yer değiştirir, başını uzatır.
    Duck,
    Lurk,
    Peek,
    Move {
        dir: f32,
        run: bool,
        turned: bool,
        drop: bool,
    },
    Chase {
        dir: f32,
    },
    Crouch {
        vx: f32,
        vy: f32,
        leave: bool,
    },
    /// İpin altına koşar; `x`: duracağı yer, (tx, ty): çıkacağı yer.
    Reach {
        x: f32,
        dir: f32,
        tx: f32,
        ty: f32,
    },
    Throw {
        dir: f32,
        tx: f32,
        ty: f32,
    },
    /// `id`: ipin takılı olduğu zemin.
    Climb {
        id: isize,
        tx: f32,
        ty: f32,
    },
    /// İple iner; `x`: ipin yeri, `to`: zemin.
    Slide {
        x: f32,
        to: f32,
    },
    /// İpsiz yolculuk; `id`: varılacak zemin, `hops`: basamak sayısı.
    Ride {
        id: isize,
        from: (f32, f32),
        to: (f32, f32),
        hops: f32,
    },
    SitDown,
    SitLoop,
    SitUp(After),
    /// `skip`: inilirken yok sayılacak eski zemin (id, y).
    Air {
        vx: f32,
        vy: f32,
        skip: Option<(isize, f32)>,
    },
    Held,
}

/// Üstünde durulan zemin; `left`/`right` pencerenin görünen parçalarının toplam sınırıdır.
#[derive(Clone, Copy, Debug)]
struct Support {
    id: isize,
    y: f32,
    left: f32,
    right: f32,
}

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed
        })
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// [0, 1)
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }

    fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }

    fn sign(&mut self) -> f32 {
        if self.chance(0.5) { 1.0 } else { -1.0 }
    }
}

pub struct Brain {
    rng: Rng,
    x: f32,
    y: f32,
    state: State,
    /// Bulunulan durumda geçen süre.
    t: f32,
    dur: f32,
    support: Option<Support>,
    talking: bool,
    /// Bu oturuş bir uyku mu.
    sleeping: bool,
    /// Kullanıcı uyuttu; gündüz de sürer.
    nap: bool,
    /// Meraklı kişilik: simgeleri ve pencereleri daha sık inceler.
    pub curious: bool,
    /// Disiplinli kişilik: az zıplar, dans etmez, ürkmez; boş kalınca hamle çalışır.
    pub stern: bool,
    /// Nazik kişilik: sık oturur, koşturmaz; seansı oturarak geçirir.
    pub graceful: bool,
    /// Neşeli kişilik: kendi kendine de dans eder.
    pub cheerful: bool,
    /// Uykulu kişilik: sık oturur, gündüz de kısa süre uyuklar.
    pub drowsy: bool,
    /// Yükseğe nasıl çıktığı.
    pub rise: Rise,
    /// Hareketlerinin temposu; huydan gelir.
    temper: Temper,
    /// Zeminin görünmediği süre.
    lost: f32,
    /// Son adımdaki ölçek; basamakların çizimi için.
    scale: f32,
    /// Menüden istenen gösteri, sırası gelince başlar.
    trick: Option<Trick>,
    /// İstenen dans müzik olmadan da sürer.
    solo: bool,
    /// Odak seansında yerinde bekler.
    pub focusing: bool,
    /// Çalışmada kalan hamle.
    drill: u32,
    goal: Option<(isize, Errand)>,
    goal_left: f32,
    /// Başının üstünde taşıdığı simge.
    holding: Option<isize>,
    hold_left: f32,
    /// Simgenin götürüleceği yer.
    drop_x: Option<f32>,
    /// Sıradaki havalanma isteyerek; yerçekimi zıplama eğrisine uyar.
    leap: bool,
    leaping: bool,
    rope: Option<Rope>,
    /// Karakterin zıplama karesi yok, yerine koşu kareleri kullanılır.
    pub stride: bool,
    /// Kendi tırmanma kareleri var.
    pub climbs: bool,
    /// Kendi dans kareleri var (`Anim::Dance`, 24 kare).
    pub dances: bool,
    /// Topa vurmaz, keser.
    pub cuts: bool,
    /// İmlece havadan gidiyor.
    prey: bool,
    /// Havada geçen süre ve sektiği basamak sayısı.
    airtime: f32,
    hops: u32,
    /// İmleci son yakaladığı yer.
    prize: Option<(f32, f32)>,
    room: Option<hunt::Room>,
    /// Duvara çarpma sayısı ve durulduktan sonra geçen süre.
    bumps: u32,
    calm: f32,
    /// İlerleme denetimi: uzun süre yerinde sayarsa görevi bırakır.
    stuck: f32,
    last_prog: (f32, f32),
    /// Kullanıcı onunla konuşuyor: yanından ayrılmaz.
    pub listening: bool,
    /// Son gittiği yön.
    face: f32,
    ball: f32,
    kicks: u32,
    kick_wait: f32,
    seek: f32,
    dance_wait: f32,
    carry_wait: f32,
    enter_wait: f32,
    event: Option<Event>,
    /// Ortaya çıkarken büyüme, 0..=1.
    appear: f32,
    swing: f32,
    swing_v: f32,
    drag_v: f32,
    reaction: Option<Reaction>,
    /// Son tıklamalar; zamanla azalır.
    clicks: f32,
    /// Kızıp kaçarken kalan süre; bu sırada tıklama durdurmaz.
    flee: f32,
    /// Elde sallanma: yön değişimi sayısı, zamanla azalır.
    shake: f32,
    shake_dir: f32,
    shake_x: f32,
    dizzy: bool,
    thrown: bool,
    cursor: Option<(f32, f32)>,
    cursor_age: f32,
    /// İmlecin yanında durduğu süre.
    near: f32,
    startle_wait: f32,
    hello_wait: f32,
    /// Çağrılma ve oyun için kalan süreler.
    come: f32,
    game: f32,
    catches: u32,
}

impl Brain {
    pub fn new(seed: u64, x: f32, y: f32) -> Self {
        Brain {
            rng: Rng::new(seed),
            x: finite(x, 0.0),
            y: finite(y, 0.0),
            state: State::Air {
                vx: 0.0,
                vy: 0.0,
                skip: None,
            },
            t: 0.0,
            dur: f32::INFINITY,
            support: None,
            talking: false,
            sleeping: false,
            nap: false,
            curious: false,
            stern: false,
            graceful: false,
            cheerful: false,
            drowsy: false,
            rise: Rise::Rope,
            temper: Temper::default(),
            lost: 0.0,
            scale: 1.0,
            trick: None,
            solo: false,
            focusing: false,
            drill: 0,
            goal: None,
            goal_left: 0.0,
            holding: None,
            hold_left: 0.0,
            drop_x: None,
            leap: false,
            leaping: false,
            rope: None,
            stride: false,
            climbs: false,
            dances: false,
            cuts: false,
            prey: false,
            airtime: 0.0,
            hops: 0,
            prize: None,
            room: None,
            bumps: 0,
            calm: 0.0,
            stuck: 0.0,
            last_prog: (finite(x, 0.0), finite(y, 0.0)),
            listening: false,
            face: 1.0,
            ball: 0.0,
            kicks: 0,
            kick_wait: 0.0,
            seek: 0.0,
            dance_wait: 0.0,
            carry_wait: 120.0,
            enter_wait: 180.0,
            event: None,
            appear: 1.0,
            swing: 0.0,
            swing_v: 0.0,
            drag_v: 0.0,
            reaction: None,
            clicks: 0.0,
            flee: 0.0,
            shake: 0.0,
            shake_dir: 0.0,
            shake_x: 0.0,
            dizzy: false,
            thrown: false,
            cursor: None,
            cursor_age: 0.0,
            near: 0.0,
            startle_wait: 10.0,
            hello_wait: 15.0,
            come: 0.0,
            game: 0.0,
            catches: 0,
        }
    }

    /// scale: 1.0 = 208 px yüksek kare. Hızlar ve mesafeler bununla çarpılır.
    pub fn tick(&mut self, dt: f32, world: &World, inputs: &[Input], scale: f32) -> Pose {
        let dt = finite(dt, 0.0).clamp(0.0, MAX_DT);
        let s = if scale.is_finite() && scale > 0.0 {
            scale.clamp(0.1, 10.0)
        } else {
            1.0
        };

        self.scale = s;
        for &input in inputs {
            self.handle(input, world, s);
        }

        self.watch_cursor(dt, world, s);

        if self.state == State::Held {
            let old = self.x;
            self.follow_cursor(world, s);
            self.feel_shake(dt, s);
            self.sway(self.x - old, dt, s);
            self.t += dt;
        } else if !world.areas.is_empty() || !world.surfaces.is_empty() {
            // Dünya bilgisi hiç yoksa olduğu yerde bekler.
            self.check_support(dt, world, s);
            let steps = (dt / SUBSTEP).ceil() as u32;
            for _ in 0..steps {
                self.step(dt / steps as f32, world, s);
            }
            self.rescue(world, s);
        }

        let mut pose = self.pose();
        pose.reaction = self.reaction.take();
        pose.event = self.event.take();
        pose
    }

    /// Verilen noktada küçükten büyüyerek ortaya çıkar.
    pub fn appear_at(&mut self, x: f32, y: f32) {
        self.x = finite(x, self.x);
        self.y = finite(y, self.y);
        self.appear = 0.0;
        self.goal = None;
        self.fall(0.0, 0.0, false);
    }

    /// Klasörün ağzından çıkma sahnesini başlatır; `y`: klasörün üst kenarı.
    pub fn leave_folder(&mut self, id: isize, x: f32, y: f32) {
        self.x = finite(x, self.x);
        self.y = finite(y, self.y);
        self.appear = 1.0;
        self.drop_tasks();
        self.support = None;
        self.enter(State::Leave(id), LEAVE_SECS);
    }

    /// Üstünde durduğu simge; yoksa 0.
    pub fn on_icon(&self) -> isize {
        self.support.map_or(0, |p| p.id.min(0))
    }

    pub fn playing_ball(&self) -> bool {
        self.ball > 0.0
    }

    /// Süren oyun ve hedefleri bırakır.
    fn drop_tasks(&mut self) {
        (self.come, self.game, self.ball, self.seek) = (0.0, 0.0, 0.0, 0.0);
        self.goal = None;
        (self.prey, self.prize) = (false, None);
    }

    /// Üstünde durduğu pencereyle birlikte kayar.
    pub fn shift(&mut self, dx: f32, dy: f32) {
        if self.state != State::Held {
            self.x += dx;
            self.y += dy;
            if let Some(p) = &mut self.support {
                p.y += dy;
            }
        }
    }

    /// Girmekte olduğu klasör.
    pub fn entering(&self) -> Option<isize> {
        match self.state {
            State::Enter(id) | State::Leave(id) => Some(id),
            _ => None,
        }
    }

    pub fn holding(&self) -> Option<isize> {
        self.holding
    }

    /// Taşıdığı simgeyi hemen bırakır (gizlenirken, çıkarken).
    pub fn let_go(&mut self) -> Option<isize> {
        self.drop_x = None;
        self.holding.take()
    }

    fn put_down(&mut self) {
        if let Some(id) = self.holding.take() {
            self.drop_x = None;
            self.event = Some(Event::Toss(id));
        }
    }

    /// Elde sarkaç gibi sallanır: ayaklar hareketin gerisinde kalır.
    fn sway(&mut self, dx: f32, dt: f32, s: f32) {
        if dt <= 0.0 {
            return;
        }
        let v = dx / dt / s;
        self.drag_v += (v - self.drag_v) * (dt * 12.0).min(1.0);
        let steps = (dt / SUBSTEP).ceil();
        for _ in 0..steps as u32 {
            let h = dt / steps;
            let target = (-self.drag_v / 1800.0).clamp(-0.5, 0.5);
            self.swing_v += ((target - self.swing) * 60.0 - self.swing_v * 4.0) * h;
            self.swing = (self.swing + self.swing_v * h).clamp(-0.6, 0.6);
        }
    }

    fn react(&mut self, r: Reaction) {
        self.reaction = Some(r);
    }

    /// Bir hedefi var: çağrıldı veya oyunda.
    fn eager(&self) -> bool {
        self.come > 0.0 || self.game > 0.0 || self.ball > 0.0
    }

    /// Peşinden koştuğu şeyin yeri.
    fn target(&self, world: &World) -> f32 {
        if self.ball > 0.0 {
            world.ball.map_or(self.x, |b| b.0)
        } else {
            world.cursor.0
        }
    }

    fn happy(&mut self) {
        self.enter(State::Happy, 1.6);
    }

    /// Hızla geçen imleçten ürker, yanında duran imlece selam verir.
    fn watch_cursor(&mut self, dt: f32, world: &World, s: f32) {
        self.startle_wait = (self.startle_wait - dt).max(0.0);
        self.hello_wait = (self.hello_wait - dt).max(0.0);
        self.clicks = (self.clicks - 0.6 * dt).max(0.0);
        self.flee = (self.flee - dt).max(0.0);
        self.cursor_age += dt;
        let (cx, cy) = world.cursor;
        if !cx.is_finite() || !cy.is_finite() {
            return;
        }
        let body = (self.x, self.y - 100.0 * s);
        let old = self.cursor.replace((cx, cy)).unwrap_or((cx, cy));
        let free = !self.talking && !self.eager() && !self.focusing;
        if old != (cx, cy) {
            // İmleç konumu saniyede on kez okunur; uzun duruştan sonraki ilk adım da öyle sayılır.
            let age = self.cursor_age.clamp(0.016, 0.1);
            self.cursor_age = 0.0;
            let speed = (cx - old.0).hypot(cy - old.1) / age;
            let calm = matches!(
                self.state,
                State::Idle | State::Think | State::Play | State::Move { .. }
            );
            if free
                && calm
                && !self.stern
                && self.startle_wait <= 0.0
                && speed > SCARY_SPEED * s.max(1.0)
                && segment_distance(old, (cx, cy), body) < 110.0 * s
            {
                self.startle_wait = 40.0;
                self.react(Reaction::Startled);
                let hop = State::Crouch {
                    vx: (cx - old.0).signum() * 120.0 * s,
                    vy: -420.0 * s,
                    leave: false,
                };
                self.enter(hop, 0.05);
                return;
            }
        }
        let close = (cx - body.0).abs() < 110.0 * s && (cy - body.1).abs() < 130.0 * s;
        if close && free && self.state == State::Idle {
            self.near += dt;
            if self.near > 1.2 && self.hello_wait <= 0.0 {
                self.hello_wait = 90.0;
                self.react(Reaction::Hello);
                self.wave();
            }
        } else {
            self.near = 0.0;
        }
    }

    fn feel_shake(&mut self, dt: f32, s: f32) {
        self.shake = (self.shake - 1.5 * dt).max(0.0);
        let dx = self.x - self.shake_x;
        if dx.abs() < 8.0 * s {
            return;
        }
        self.shake_x = self.x;
        if dx.signum() != self.shake_dir {
            self.shake_dir = dx.signum();
            self.shake += 1.0;
        }
        if self.shake > 5.0 && !self.dizzy {
            self.dizzy = true;
            self.react(Reaction::Dizzy);
        }
    }

    fn grounded(&self) -> bool {
        !matches!(
            self.state,
            State::Air { .. }
                | State::Held
                | State::Climb { .. }
                | State::Slide { .. }
                | State::Ride { .. }
                | State::Hunt { .. }
                | State::Hover
        )
    }

    /// Yükseğe çıkarken veya inerken; araya başka iş girmez.
    fn roped(&self) -> bool {
        matches!(
            self.state,
            State::Throw { .. }
                | State::Climb { .. }
                | State::Slide { .. }
                | State::Ride { .. }
                | State::Hunt { .. }
                | State::Hover
        )
    }

    /// Klasör sahnesinde; zemin aranmaz.
    fn on_stage(&self) -> bool {
        matches!(self.state, State::Enter(_) | State::Leave(_) | State::Gone)
    }

    fn enter(&mut self, state: State, dur: f32) {
        self.leap = false;
        self.face = match state {
            State::Move { dir, .. } | State::Go { dir } | State::Chase { dir } | State::Throw { dir, .. } if dir != 0.0 => dir,
            State::Crouch { vx, .. } | State::Air { vx, .. } if vx.abs() > 1.0 => vx.signum(),
            _ => self.face,
        };
        self.state = state;
        self.t = 0.0;
        self.dur = dur;
        self.stuck = 0.0;
        self.last_prog = (self.x, self.y);
    }

    fn idle(&mut self, min: f32, max: f32) {
        let d = self.rng.range(min, max) * self.temper.rest;
        self.enter(State::Idle, d);
    }

    fn talk(&mut self) {
        self.enter(State::Talk, f32::INFINITY);
    }

    fn wave(&mut self) {
        self.enter(State::Wave, 8.0 / 6.0);
    }

    fn fall(&mut self, vx: f32, vy: f32, leave: bool) {
        let skip = self
            .support
            .filter(|p| leave && p.id != 0)
            .map(|p| (p.id, p.y));
        self.support = None;
        self.sleeping = false;
        self.leaping = false;
        self.prey = false;
        self.enter(State::Air { vx, vy, skip }, f32::INFINITY);
    }

    fn handle(&mut self, input: Input, world: &World, s: f32) {
        match input {
            Input::Grab => {
                self.support = None;
                self.sleeping = false;
                self.shake = 0.0;
                self.shake_dir = 0.0;
                self.shake_x = finite(world.cursor.0, self.x);
                self.dizzy = false;
                self.react(Reaction::Held);
                if self.seek > 0.0 {
                    self.react(Reaction::Seen((SEEK_SECS - self.seek) as u32));
                }
                let ball = self.ball;
                self.drop_tasks();
                self.ball = ball;
                self.appear = 1.0;
                self.put_down();
                (self.swing, self.swing_v, self.drag_v) = (0.0, 0.0, 0.0);
                self.enter(State::Held, f32::INFINITY);
            }
            Input::Release { vx, vy } => {
                if self.state != State::Held {
                    return;
                }
                self.follow_cursor(world, s);
                // Ayaklar görev çubuğunun altında kaldıysa zemine çek.
                if let Some(a) = nearest_area(world, self.x, self.y) {
                    self.y = self.y.min(a.bottom);
                }
                let max = MAX_THROW * s;
                let vx = finite(vx, 0.0).clamp(-max, max);
                let vy = finite(vy, 0.0).clamp(-max, max);
                self.fall(vx, vy, false);
                self.thrown = true;
            }
            Input::Click => self.click(s),
            Input::Stroke => self.stroke(),
            Input::React(r) => self.outside(r),
            Input::Come => {
                self.drop_tasks();
                self.come = 25.0;
                self.wake_for_task();
            }
            Input::Game => {
                self.drop_tasks();
                self.game = GAME_SECS;
                self.catches = 0;
                self.react(Reaction::GameStart);
                self.wake_for_task();
            }
            Input::Ball => {
                self.drop_tasks();
                self.ball = BALL_SECS;
                (self.kicks, self.kick_wait) = (0, 0.6);
                self.react(Reaction::BallStart);
                self.wake_for_task();
            }
            Input::Seek => {
                self.drop_tasks();
                self.put_down();
                self.seek = SEEK_SECS;
                self.react(Reaction::SeekStart);
                self.wake_for_task();
            }
            Input::CarryTo(x) => {
                if self.holding.is_some() {
                    self.drop_x = Some(finite(x, self.x));
                }
            }
            Input::Nap => self.toggle_nap(),
            Input::Show(t) => {
                self.drop_tasks();
                self.put_down();
                self.trick = Some(t);
                self.wake_for_task();
            }
            Input::Errand(id, errand) => {
                self.drop_tasks();
                self.set_goal(id, errand);
                self.wake_for_task();
            }
            Input::DropInto(id) => {
                self.drop_tasks();
                self.go_in(id, world);
            }
            Input::TalkStart => {
                self.talking = true;
                match self.state {
                    State::SitDown | State::SitLoop => {
                        self.sleeping = false;
                        self.enter(State::SitUp(After::Talk), 0.5);
                    }
                    State::SitUp(_) => self.state = State::SitUp(After::Talk),
                    State::Crouch { .. }
                    | State::Air { .. }
                    | State::Held
                    | State::Enter(_)
                    | State::Leave(_)
                    | State::Duck
                    | State::Lurk
                    | State::Peek
                    | State::Throw { .. }
                    | State::Climb { .. }
                    | State::Slide { .. }
                    | State::Ride { .. }
                    | State::Hunt { .. }
                    | State::Hover
                    | State::Tumble { .. }
                    | State::Gone => {}
                    _ => self.talk(),
                }
            }
            Input::TalkEnd => {
                self.talking = false;
                match self.state {
                    State::Talk => self.idle(2.0, 5.0),
                    State::SitUp(After::Talk) => self.state = State::SitUp(After::Idle),
                    _ => {}
                }
            }
        }
    }

    fn set_goal(&mut self, id: isize, errand: Errand) {
        self.goal = Some((id, errand));
        self.goal_left = 40.0;
    }

    fn go_in(&mut self, id: isize, world: &World) {
        if let Some(i) = world.icons.iter().find(|i| i.id == id) {
            (self.x, self.y) = ((i.left + i.right) * 0.5, i.y);
        }
        self.support = None;
        self.put_down();
        self.enter_wait = 480.0;
        self.react(Reaction::GoIn);
        self.enter(State::Enter(id), ENTER_SECS);
    }

    /// Hedef simgeye yaklaşır veya vardıysa işini yapar. Hedef yoksa `false`.
    fn pursue(&mut self, world: &World, s: f32) -> bool {
        let Some((id, errand)) = self.goal else {
            return false;
        };
        let Some(spot) = world.icons.iter().find(|i| i.id == id) else {
            self.goal = None;
            return false;
        };
        let target = (spot.left + spot.right) * 0.5;
        if errand != Errand::Enter && !fits(world, spot, s) {
            // Üstünde durulacak yer yok; boşuna denemez.
            self.goal = None;
            return false;
        }
        if self.support.is_none_or(|p| p.id != id) {
            let dx = target - self.x;
            if self.support.is_some_and(|p| p.id == 0) && dx.abs() > (self.near_span() + 20.0) * s {
                self.enter(State::Go { dir: dx.signum() }, 20.0);
            } else {
                self.jump_to(world, target, spot.y, s);
            }
            return true;
        }
        self.goal = None;
        match errand {
            Errand::Look => {
                self.react(Reaction::Inspect);
                self.event = Some(Event::Look(id));
                if self.rng.chance(0.5) {
                    self.doll();
                } else {
                    let d = self.rng.range(3.0, 5.0);
                    self.enter(State::Think, d);
                }
            }
            Errand::Carry => {
                self.carry_wait = 600.0;
                self.holding = Some(id);
                self.hold_left = 16.0;
                self.drop_x = None;
                self.react(Reaction::Lift);
                self.event = Some(Event::PickUp(id));
                let center = nearest_area(world, self.x, self.y)
                    .map_or(self.x, |a| (a.left + a.right) * 0.5);
                let dir = if center < self.x { -1.0 } else { 1.0 };
                self.fall(dir * 170.0 * s, -420.0 * s, true);
                self.leaping = true;
            }
            Errand::Enter => self.go_in(id, world),
        }
        true
    }

    pub fn set_nature(&mut self, n: Nature) {
        self.curious = n == Nature::Curious;
        self.stern = n == Nature::Stern;
        self.graceful = n == Nature::Graceful;
        self.cheerful = n == Nature::Cheerful;
        self.drowsy = n == Nature::Drowsy;
        self.temper = n.temper();
        (self.drill, self.trick) = (0, None);
        if matches!(self.state, State::Ride { .. } | State::Hunt { .. } | State::Hover) {
            // Yolun yarısında karakter değişti: yeni gelen yere iner.
            self.fall(0.0, 0.0, false);
        }
        // Öncekinin dansı ve gösterisi yeni gelene kalmaz.
        self.solo = false;
        if matches!(self.state, State::Dance | State::Doll | State::Dash | State::Cut | State::Play | State::Move { .. }) {
            self.enter(State::Idle, 1.0);
        }
    }

    /// Hedefin altına bu kadar yaklaşınca çıkmaya başlar.
    fn near_span(&self) -> f32 {
        match self.rise {
            Rise::Rope => 200.0,
            Rise::Steps => 260.0,
            Rise::Cloud => 240.0,
            Rise::Glide => 460.0,
        }
    }

    fn doll(&mut self) {
        // Disiplinli olanlarda bu satır kısa sürer: yarıktan geçme veya yemek.
        let d = if self.stern { self.rng.range(3.5, 5.0) } else { self.rng.range(5.0, 9.0) };
        self.enter(State::Doll, d);
    }

    /// Kendi merakıyla bir simge seçer.
    fn choose(&mut self, world: &World, s: f32, errand: Errand) -> bool {
        let far = |x: f32, y: f32| {
            let (cx, cy) = world.cursor;
            !(cx - x).hypot(cy - y).le(&250.0)
        };
        let list: Vec<isize> = world
            .icons
            .iter()
            .filter(|i| errand != Errand::Enter || i.folder)
            // Kendi seçtiği simgede başı da görünmeli.
            .filter(|i| errand == Errand::Enter || has_headroom(world, (i.left + i.right) * 0.5, i.y, s))
            // Kullanıcının uzandığı simgeyi elinden almasın.
            .filter(|i| errand != Errand::Carry || far(i.left, i.y))
            .filter(|i| self.support.is_none_or(|p| p.id != i.id))
            .map(|i| i.id)
            .collect();
        if list.is_empty() {
            return false;
        }
        let id = list[(self.rng.next() % list.len() as u64) as usize];
        self.set_goal(id, errand);
        self.pursue(world, s)
    }

    /// Hedefe başlamak için oturuyorsa kalkar, boştaysa hemen karar verir.
    fn wake_for_task(&mut self) {
        match self.state {
            State::SitDown | State::SitLoop => {
                self.sleeping = false;
                self.enter(State::SitUp(After::Idle), 0.5);
            }
            State::SitUp(_)
            | State::Crouch { .. }
            | State::Air { .. }
            | State::Held
            | State::Enter(_)
            | State::Leave(_)
            | State::Throw { .. }
            | State::Climb { .. }
            | State::Slide { .. }
            | State::Ride { .. }
            | State::Hunt { .. }
            | State::Hover
            | State::Tumble { .. }
            | State::Gone => {}
            _ => self.enter(State::Idle, 0.2),
        }
    }

    fn toggle_nap(&mut self) {
        if !self.grounded() || self.roped() || self.on_stage() || matches!(self.state, State::Crouch { .. }) {
            return;
        }
        if self.sleeping {
            self.react(Reaction::Woken);
            self.wake_for_task();
            return;
        }
        self.drop_tasks();
        self.put_down();
        self.nap = true;
        self.sleeping = true;
        self.react(Reaction::Sleepy);
        if self.state != State::SitLoop {
            self.enter(State::SitDown, 0.5);
        } else {
            self.enter(State::SitLoop, 900.0);
        }
    }

    fn stroke(&mut self) {
        if self.game > 0.0 || self.roped() {
            return;
        }
        match self.state {
            State::Crouch { .. }
            | State::Air { .. }
            | State::Held
            | State::Dizzy
            | State::Enter(_)
            | State::Leave(_)
            | State::Duck
            | State::Lurk
            | State::Peek
            | State::Toss
            | State::Cut
            | State::Tumble { .. }
            | State::Gone => return,
            // Uykusunu bölmez.
            State::SitDown | State::SitLoop if self.sleeping => {}
            State::SitDown | State::SitLoop => self.enter(State::SitUp(After::Happy), 0.5),
            State::SitUp(_) => self.state = State::SitUp(After::Happy),
            State::Happy => self.dur = self.t + 1.4,
            State::Talk => {}
            _ => self.happy(),
        }
        self.react(Reaction::Love);
    }

    fn outside(&mut self, r: Reaction) {
        let still = matches!(
            self.state,
            State::Idle | State::Think | State::Play | State::Wave | State::Happy | State::Move { .. }
        );
        if r == Reaction::Treat {
            self.react(r);
            if still {
                self.happy();
                self.dur = 2.4;
            } else if matches!(self.state, State::SitDown | State::SitLoop) {
                self.sleeping = false;
                self.enter(State::SitUp(After::Happy), 0.5);
            }
            return;
        }
        if !still || self.talking || self.eager() {
            return;
        }
        self.react(r);
        match r {
            Reaction::Welcome | Reaction::Hello => self.wave(),
            Reaction::ChargeOn => self.happy(),
            _ => self.enter(State::Think, 3.0),
        }
    }

    fn click(&mut self, s: f32) {
        if self.flee > 0.0 || self.on_stage() || self.state == State::Duck {
            return;
        }
        if self.roped() {
            self.react(Reaction::Poke);
            return;
        }
        if matches!(self.state, State::Lurk | State::Peek) {
            // Saklambaçta bulundu.
            self.react(Reaction::Seen((SEEK_SECS - self.seek) as u32));
            self.seek = 0.0;
            self.pop_up(s);
            return;
        }
        self.clicks += 1.0;
        let free = !matches!(
            self.state,
            State::Talk
                | State::Crouch { .. }
                | State::Air { .. }
                | State::Held
        );
        if free && self.clicks > TOO_MANY_CLICKS {
            self.clicks = 0.0;
            self.sleeping = false;
            self.react(Reaction::Annoyed);
            if self.stern {
                // Kaçmaz, bir hamleyle uzaklaşır.
                self.face = self.rng.sign();
                self.enter(State::Dash, 1.4);
                return;
            }
            self.flee = 1.6;
            let flee = State::Move {
                dir: self.rng.sign(),
                run: true,
                turned: false,
                drop: false,
            };
            self.enter(flee, 1.6);
            return;
        }
        if free {
            self.react(if self.sleeping {
                Reaction::Woken
            } else {
                Reaction::Poke
            });
        }
        match self.state {
            State::Talk | State::Crouch { .. } | State::Air { .. } | State::Held => {}
            State::SitDown | State::SitLoop => {
                self.sleeping = false;
                self.enter(State::SitUp(After::Wave), 0.5);
            }
            State::SitUp(_) => self.state = State::SitUp(After::Wave),
            _ => {
                // Peş peşe tıklanırken zıplamaz; havadayken kızıp kaçamaz.
                if self.clicks < 1.5 && self.rng.chance(0.35) {
                    let hop = State::Crouch {
                        vx: 0.0,
                        vy: -520.0 * s,
                        leave: false,
                    };
                    self.enter(hop, 0.1);
                } else {
                    self.wave();
                }
            }
        }
    }

    /// Saklandığı yerden sıçrayarak çıkar.
    fn pop_up(&mut self, s: f32) {
        self.enter(State::Crouch { vx: 0.0, vy: -560.0 * s, leave: false }, 0.06);
        self.leap = true;
    }

    fn follow_cursor(&mut self, world: &World, s: f32) {
        let (cx, cy) = world.cursor;
        if cx.is_finite() && cy.is_finite() {
            self.x = cx;
            self.y = cy + GRAB_DROP * s;
        }
    }

    /// Durduğu pencere taşındıysa birlikte taşır; kaybolduysa veya örtüldüyse düşürür.
    fn check_support(&mut self, dt: f32, world: &World, s: f32) {
        if !self.grounded() || self.on_stage() {
            return;
        }
        let Some(old) = self.support else {
            self.fall(0.0, 0.0, false);
            return;
        };

        if old.id == 0 {
            if let Some(y) = floor_at(world, self.x, self.y, STEP * s) {
                self.y = y;
            } else if let Some(a) = nearest_area(world, self.x, self.y)
                && self.y >= a.bottom - 0.5
            {
                self.y = a.bottom;
            } else {
                self.fall(0.0, 0.0, false);
                return;
            }
            self.support = Some(Support { y: self.y, ..old });
            return;
        }

        let Some(new) = window_extent(world, old.id) else {
            self.lose(dt);
            return;
        };
        if old.id < 0 {
            let dl = new.left - old.left;
            let dr = new.right - old.right;
            let dy = new.y - old.y;
            let small_refresh = dl.abs() <= 6.0 && dr.abs() <= 6.0 && dy.abs() <= 6.0;
            let nx = if small_refresh {
                self.x.clamp(new.left, new.right)
            } else if (dl - dr).abs() < 1.5 {
                (self.x + dl).clamp(new.left, new.right)
            } else {
                self.x.clamp(new.left, new.right)
            };
            if !stands(world, new.id, nx, new.y, s) {
                self.fall(0.0, 0.0, false);
                return;
            }
            self.x = nx;
            self.y = new.y;
            self.support = Some(new);
            self.lost = 0.0;
            return;
        }
        let dy = new.y - old.y;
        let dl = new.left - old.left;
        let dr = new.right - old.right;
        // İki kenar birlikte kaydıysa pencere taşınmıştır; tek kenar değiştiyse
        // örtülme veya boyutlandırmadır. Ekran kenarında kırpılan pencerede öbür kenar izlenir.
        let dx = if (dl - dr).abs() < 1.5 {
            dl
        } else if dy.abs() > 0.5 && dl.abs() < 0.5 && at_screen_edge(world, old.left) {
            dr
        } else if dy.abs() > 0.5 && dr.abs() < 0.5 && at_screen_edge(world, old.right) {
            dl
        } else {
            0.0
        };
        // Pencere üstte durulamayacak yere gittiyse (ör. büyütme) eski yerinden düşer.
        if !stands(world, new.id, self.x + dx, new.y, s) {
            self.fall(0.0, 0.0, false);
            return;
        }
        self.x += dx;
        self.y = new.y;
        self.support = Some(new);
        if piece_at(world, old.id, self.x).is_none() {
            self.lose(dt);
        } else {
            self.lost = 0.0;
        }
    }

    /// Zemini görünmüyor: kısa süre bekler, geri gelmezse düşer.
    fn lose(&mut self, dt: f32) {
        self.lost += dt;
        if self.lost >= GRACE {
            self.lost = 0.0;
            self.fall(0.0, 0.0, false);
        }
    }

    fn step(&mut self, h: f32, world: &World, s: f32) {
        self.t += h;
        self.come = (self.come - h).max(0.0);
        self.appear = (self.appear + h / 0.35).min(1.0);
        self.carry_wait = (self.carry_wait - h).max(0.0);
        self.enter_wait = (self.enter_wait - h).max(0.0);
        self.hold_left = (self.hold_left - h).max(0.0);
        self.goal_left -= h;
        if self.goal_left <= 0.0 {
            self.goal = None;
        }
        if self.game > 0.0 {
            self.game -= h;
            if self.game <= 0.0 {
                self.game = 0.0;
                self.react(Reaction::GameOver(self.catches));
                if self.grounded() && !self.roped() && !matches!(self.state, State::Crouch { .. }) {
                    self.happy();
                }
            }
        }
        self.dance_wait = if world.music { (self.dance_wait - h).max(0.0) } else { self.dance_wait.min(2.0) };
        if self.ball > 0.0 {
            self.play_ball(h, world, s);
        }
        if self.seek > 0.0 {
            self.seek -= h;
            if self.seek <= 0.0 {
                self.seek = 0.0;
                self.react(Reaction::Unseen);
                if matches!(self.state, State::Duck | State::Lurk | State::Peek) {
                    self.pop_up(s);
                }
            }
        }
        self.reel(h, s);
        let tracked = matches!(
            self.state,
            State::Reach { .. }
                | State::Go { .. }
                | State::Chase { .. }
                | State::Climb { .. }
                | State::Slide { .. }
                | State::Ride { .. }
                | State::Hunt { .. }
        );
        if tracked {
            if (self.x - self.last_prog.0).hypot(self.y - self.last_prog.1) >= 6.0 * s {
                self.last_prog = (self.x, self.y);
                self.stuck = 0.0;
            } else {
                self.stuck += h;
                if self.stuck >= 1.8 {
                    self.stuck = 0.0;
                    self.goal = None;
                    self.rope = None;
                    if self.grounded() {
                        self.idle(1.0, 2.5);
                    } else {
                        self.fall(0.0, 0.0, false);
                    }
                    return;
                }
            }
        } else {
            self.stuck = 0.0;
            self.last_prog = (self.x, self.y);
        }
        let night = world.hour < 6;
        match self.state {
            State::Reach { x, dir, tx, ty } => {
                let dx = x - self.x;
                let speed = RUN_SPEED * self.temper.run * s;
                if dx.abs() <= speed * h * 1.5 {
                    self.x = x;
                    self.enter(State::Throw { dir, tx, ty }, THROW_SECS);
                } else if self.t >= self.dur || !self.advance(h, world, s, dx.signum(), speed) {
                    // Oraya yürünemiyor; bu işten vazgeçer.
                    self.goal = None;
                    self.prey = false;
                    self.idle(1.0, 3.0);
                }
            }
            State::Throw { dir, tx, ty } => {
                let (tx, ty) = if self.prey { self.lead(h, world, s, (tx, ty), 900.0) } else { (tx, ty) };
                self.state = State::Throw { dir, tx, ty };
                let reach = smooth((self.t / self.dur - 0.35) / 0.55);
                self.rope = Some(Rope { x: tx, top: ty, bottom: self.y, reach });
                if self.t >= self.dur && self.prey {
                    self.support = None;
                    self.enter(State::Climb { id: hunt::PREY, tx, ty }, 9.0);
                } else if self.t >= self.dur {
                    match edge_at(world, tx, ty) {
                        Some(p) => {
                            self.support = None;
                            self.enter(State::Climb { id: p.id, tx, ty }, 20.0);
                        }
                        None => self.idle(1.0, 2.0),
                    }
                }
            }
            State::Climb { id: hunt::PREY, tx, ty } => self.climb_to_prey(h, world, s, (tx, ty)),
            State::Climb { id, tx, .. } => self.climb(h, world, s, id, tx),
            State::Hunt { vx, vy, from, to, hop } => self.hunt(h, world, s, (vx, vy), from, to, hop),
            State::Hover => self.hover(h, world, s),
            State::Tumble { vx } => self.tumble(h, s, vx),
            State::Ride { id, from, to, hops } => self.ride(world, s, id, from, to, hops),
            State::Slide { x, to } => {
                let side = x - self.face * HAND * s;
                self.x += (side - self.x) * (h * 12.0).min(1.0);
                self.y += SLIDE_SPEED * s * smooth(self.t / 0.35) * h;
                if self.y >= to - 4.0 * s {
                    self.y = to - 1.0;
                    self.fall(0.0, 200.0 * s, false);
                }
            }
            State::Air { vx, vy, skip } => self.fly(h, world, s, vx, vy, skip),
            State::Move {
                dir,
                run,
                turned,
                drop,
            } => {
                self.walk(h, world, s, dir, run, turned, drop);
                if matches!(self.state, State::Move { .. }) && self.t >= self.dur {
                    if self.holding.is_some() {
                        self.enter(State::Idle, 0.2);
                    } else if self.cheerful && !night && self.rng.chance(0.35) {
                        // Yürüyüşünü küçük bir sevinç sıçrayışıyla bitirir.
                        self.enter(State::Crouch { vx: self.face * 60.0 * s, vy: -430.0 * s, leave: false }, 0.12);
                        self.leap = true;
                    } else {
                        self.rest(night);
                    }
                }
            }
            State::Chase { .. } => self.chase(h, world, s),
            State::Go { dir } => {
                let spot = self
                    .goal
                    .and_then(|(id, _)| world.icons.iter().find(|i| i.id == id));
                let near = spot.is_none_or(|i| {
                    ((i.left + i.right) * 0.5 - self.x).abs() <= self.near_span() * s
                });
                let speed = RUN_SPEED * self.temper.run * s;
                let stuck = near || !self.advance(h, world, s, dir, speed);
                if stuck && self.grounded() {
                    if let Some(i) = spot.filter(|_| near) {
                        self.jump_to(world, (i.left + i.right) * 0.5, i.y, s);
                    } else {
                        // Arada geçilemeyen bir yer var; uzaktan atlamaya kalkmaz.
                        self.goal = None;
                        self.idle(1.0, 3.0);
                    }
                }
            }
            State::Enter(id) => {
                if self.t >= self.dur {
                    self.event = Some(Event::Entered(id));
                    self.enter(State::Gone, 2.0);
                }
            }
            State::Leave(_) => {
                if self.t >= self.dur {
                    self.y -= LEAVE_HEIGHT * s;
                    self.react(Reaction::Back);
                    let mid = nearest_area(world, self.x, self.y).map_or(self.x, |a| (a.left + a.right) * 0.5);
                    self.fall(if mid < self.x { -190.0 } else { 190.0 } * s, -40.0 * s, false);
                    self.leaping = true;
                }
            }
            State::Crouch { vx, vy, leave } => {
                if self.t >= self.dur {
                    let leap = self.leap;
                    self.fall(vx, vy, leave);
                    self.leaping = leap;
                }
            }
            State::Dance => {
                if self.t >= self.dur || !(world.music || self.solo) {
                    if std::mem::take(&mut self.solo) {
                        self.react(Reaction::DanceEnd);
                    }
                    self.idle(1.0, 3.0);
                }
            }
            State::Toss => {
                if self.t >= self.dur * 0.42 {
                    self.put_down();
                }
                if self.t >= self.dur {
                    self.happy();
                }
            }
            State::Duck => {
                if self.t >= self.dur {
                    self.sneak(world, s);
                }
            }
            State::Lurk => {
                if self.t >= self.dur {
                    self.enter(State::Peek, PEEK_SECS);
                }
            }
            State::Peek => {
                if self.t >= self.dur {
                    self.sneak(world, s);
                }
            }
            State::SitDown => {
                if self.t >= self.dur {
                    let d = if self.sleeping && self.nap {
                        900.0
                    } else if self.sleeping && self.drowsy && !night {
                        // Gündüz kestirmesi; olağan huylar gündüz hemen uyanır.
                        self.rng.range(25.0, 75.0)
                    } else if self.sleeping {
                        self.rng.range(60.0, 240.0)
                    } else {
                        self.rng.range(12.0, 40.0)
                    };
                    self.enter(State::SitLoop, d);
                }
            }
            State::SitLoop => {
                if self.sleeping && !night && !self.nap && !self.drowsy {
                    self.dur = self.dur.min(self.t + 5.0);
                }
                if self.t >= self.dur {
                    self.sleeping = false;
                    self.enter(State::SitUp(After::Idle), 0.5);
                }
            }
            State::SitUp(after) => {
                if self.t >= self.dur {
                    match after {
                        _ if self.talking => self.talk(),
                        After::Wave => self.wave(),
                        After::Happy => self.happy(),
                        // Bir iş için kalktıysa oyalanmaz.
                        _ if self.eager() || self.seek > 0.0 || self.goal.is_some() => self.enter(State::Idle, 0.1),
                        After::Idle | After::Talk => self.idle(2.0, 6.0),
                    }
                }
            }
            State::Land | State::Dizzy => {
                if self.t >= self.dur {
                    if self.talking {
                        self.talk();
                    } else if self.eager() || self.goal.is_some() || self.holding.is_some() {
                        self.enter(State::Idle, 0.1);
                    } else {
                        self.idle(1.5, 4.0);
                    }
                }
            }
            State::Idle
            | State::Think
            | State::Play
            | State::Wave
            | State::Happy
            | State::Doll
            | State::Gone
            | State::Kick
            | State::Cut
            | State::Dash => {
                // Hamlenin ortasında ileri atılır.
                if self.state == State::Dash && (0.42..0.72).contains(&self.t) {
                    let dir = self.face;
                    self.advance(h, world, s, dir, 520.0 * s);
                }
                if self.state == State::Cut && self.t < 0.26 {
                    let dir = self.face;
                    self.advance(h, world, s, dir, 420.0 * s);
                }
                if self.t >= self.dur && self.grounded() {
                    self.decide(world, s);
                }
            }
            State::Talk | State::Held => {}
        }
    }

    /// Görünmeden başka bir kenarın arkasına geçer.
    fn sneak(&mut self, world: &World, s: f32) {
        let wait = self.rng.range(1.2, 3.4);
        let mut spots = Vec::new();
        for p in world.surfaces.iter().filter(|p| p.id >= 0 && valid(p)) {
            let (lo, hi) = (p.left + BODY * s, p.right - BODY * s);
            if lo >= hi {
                continue;
            }
            let x = self.rng.range(lo, hi);
            if on_screen(world, x - BODY * s, p.y - 1.0)
                && on_screen(world, x + BODY * s, p.y - 1.0)
                && (p.id == 0 || has_headroom(world, x, p.y, s))
            {
                spots.push((x, *p));
            }
        }
        if !spots.is_empty() {
            let (x, p) = spots[(self.rng.next() % spots.len() as u64) as usize];
            (self.x, self.y) = (x, p.y);
            self.support = if p.id == 0 {
                Some(Support { id: 0, y: p.y, left: p.left, right: p.right })
            } else {
                window_extent(world, p.id)
            };
        }
        self.enter(State::Lurk, wait);
    }

    /// Topa yetişince vurur; süre dolunca oyunu bitirir.
    fn play_ball(&mut self, h: f32, world: &World, s: f32) {
        self.ball -= h;
        self.kick_wait -= h;
        let Some((bx, by)) = world.ball.filter(|_| self.ball > 0.0) else {
            self.ball = 0.0;
            self.react(Reaction::BallOver(self.kicks));
            if self.grounded() && !self.roped() && !self.on_stage() && !matches!(self.state, State::Crouch { .. }) {
                self.happy();
            }
            return;
        };
        let ready = matches!(
            self.state,
            State::Idle | State::Chase { .. } | State::Move { .. } | State::Air { .. } | State::Land
        );
        let up = self.y - by;
        let (reach, high) = if self.cuts { (125.0, 240.0) } else { (62.0, 200.0) };
        if !ready
            || world.ball_held
            || self.kick_wait > 0.0
            || (bx - self.x).abs() > reach * s
            || !(-10.0 * s..high * s).contains(&up)
        {
            return;
        }
        if self.cuts {
            // Yeni top düşene kadar bekler.
            self.kick_wait = 1.6;
            self.kicks += 1;
            if (bx - self.x).abs() > 6.0 * s {
                self.face = (bx - self.x).signum();
            }
            self.event = Some(Event::Cut { dir: self.face });
            if self.grounded() {
                self.enter(State::Cut, 0.62);
            }
            return;
        }
        self.kick_wait = 0.5;
        self.kicks += 1;
        // Kenardaysa ortaya, değilse geldiği yöne vurur.
        let side = nearest_area(world, self.x, self.y)
            .map_or(0.0, |a| (self.x - (a.left + a.right) * 0.5) / (a.right - a.left).max(1.0));
        let dir = if side.abs() > 0.28 { -side.signum() } else { self.face };
        self.face = dir;
        let (vx, vy) = (dir * self.rng.range(380.0, 760.0), -self.rng.range(700.0, 1150.0));
        self.event = Some(Event::Kick { vx, vy });
        if self.grounded() {
            self.enter(State::Kick, 0.42);
        }
    }

    fn sit(&mut self, night: bool) {
        self.nap = false;
        self.sleeping = night && self.rng.chance(0.9);
        self.enter(State::SitDown, 0.5);
    }

    /// Hareketten sonra dinlenme.
    fn rest(&mut self, night: bool) {
        if self.talking {
            self.talk();
            return;
        }
        let r = self.rng.unit();
        if r < if night { 0.75 } else { 0.15 } {
            self.sit(night);
        } else if r > 0.85 {
            let d = self.rng.range(3.0, 6.0);
            self.enter(State::Think, d);
        } else {
            self.idle(3.0, 9.0);
        }
    }

    fn decide(&mut self, world: &World, s: f32) {
        if self.talking {
            self.talk();
            return;
        }
        if self.seek > 0.0 {
            self.enter(State::Duck, DUCK_SECS);
            return;
        }
        if self.eager() {
            let dx = self.target(world) - self.x;
            let near = self.come > 0.0 || self.ball > 0.0;
            if self.take_off(world, s) {
                return;
            }
            // Top bir pencerenin üstünde kaldıysa oraya tırmanır.
            if self.ball > 0.0
                && dx.abs() <= 60.0 * s
                && let Some((bx, by)) = world.ball.filter(|b| self.y - b.1 > 200.0 * s)
                && let Some(p) = world
                    .surfaces
                    .iter()
                    .filter(|p| valid(p) && bx >= p.left && bx <= p.right && p.y >= by && p.y < self.y - 60.0 * s)
                    .min_by(|a, b| a.y.total_cmp(&b.y))
            {
                let y = p.y;
                self.jump_to(world, bx, y, s);
                return;
            }
            // Oyunda aynı yerde duran imleç yeniden yakalanmış sayılmaz.
            if dx.is_finite() && (dx.abs() > 150.0 * s || (near && dx.abs() > 50.0 * s)) {
                self.enter(State::Chase { dir: dx.signum() }, 8.0);
            } else {
                if self.come > 0.0 {
                    self.come = 0.0;
                    self.react(Reaction::Hello);
                    self.wave();
                    return;
                }
                self.enter(State::Idle, 0.2);
            }
            return;
        }
        if self.holding.is_some() {
            let dx = self.drop_x.map_or(0.0, |x| x - self.x);
            if self.hold_left <= 0.0 || dx.abs() <= 260.0 * s {
                self.enter(State::Toss, 0.95);
                self.face = if dx < 0.0 { -1.0 } else { 1.0 };
            } else {
                let walk = State::Move {
                    dir: dx.signum(),
                    run: true,
                    turned: false,
                    drop: true,
                };
                let d = ((dx.abs() / s - 200.0) / RUN_SPEED).clamp(0.3, 3.0);
                self.enter(walk, d);
            }
            return;
        }
        if self.pursue(world, s) {
            return;
        }
        if self.listening {
            if self.rng.chance(0.3) {
                self.enter(State::Think, 1.5);
            } else {
                self.idle(0.8, 1.6);
            }
            return;
        }
        if let Some(t) = self.trick.take() {
            match t {
                Trick::Dance => {
                    self.react(Reaction::Dance);
                    self.solo = true;
                    self.enter(State::Dance, 12.0);
                }
                Trick::Drill => {
                    self.react(Reaction::Drill);
                    self.face = self.rng.sign();
                    self.drill = 5;
                    self.enter(State::Dash, 1.4);
                }
                Trick::Doll => {
                    self.react(Reaction::Doll);
                    self.doll();
                }
            }
            return;
        }
        if self.focusing && self.graceful {
            self.sit(false);
            return;
        }
        if self.focusing {
            self.drill = 0;
            if self.rng.chance(0.25) {
                self.enter(State::Think, 4.0);
            } else {
                self.idle(3.0, 6.0);
            }
            return;
        }
        if self.drill > 0 {
            self.drill -= 1;
            if self.drill == 0 {
                self.react(Reaction::Trained);
                self.idle(2.0, 4.0);
            } else {
                self.face = -self.face;
                self.enter(State::Dash, 1.4);
            }
            return;
        }
        if world.music && !self.stern && self.dance_wait <= 0.0 && !self.sleeping {
            self.dance_wait = self.rng.range(25.0, 70.0);
            self.react(Reaction::Music);
            let d = self.rng.range(9.0, 16.0);
            self.enter(State::Dance, d);
            return;
        }
        let night = world.hour < 6;
        let on_window = self.support.is_some_and(|p| p.id != 0);
        let jumps = self.jump_targets(world, s);
        let cursor_far = world.cursor.0.is_finite() && (world.cursor.0 - self.x).abs() > 150.0 * s;

        let nosy = self.curious;
        let folder = world.icons.iter().any(|i| i.folder);
        // Sıra: dur, otur, düşün, oyna, yürü, koş, kovala, zıpla, in, simge incele, taşı, klasöre gir.
        let weights: [f32; 12] = [
            if nosy { 22.0 } else { 34.0 },
            if night { 400.0 } else { 15.0 },
            12.0,
            10.0,
            20.0,
            7.0,
            match (cursor_far, nosy) {
                (false, _) => 0.0,
                (true, false) => 5.0,
                (true, true) => 8.0,
            },
            match (jumps.is_empty(), nosy) {
                (true, _) => 0.0,
                (false, false) => 9.0,
                (false, true) => 14.0,
            },
            if on_window { 8.0 } else { 0.0 },
            match (world.icons.is_empty(), nosy) {
                (true, _) => 0.0,
                (false, false) => 3.0,
                (false, true) => 20.0,
            },
            if nosy && world.can_carry && self.carry_wait <= 0.0 && !world.icons.is_empty() {
                8.0
            } else {
                0.0
            },
            if nosy && folder && self.enter_wait <= 0.0 { 6.0 } else { 0.0 },
        ];
        let on = |yes: bool, w: f32| if yes { w } else { 0.0 };
        let mut weights = if self.stern {
            // Durur, düşünür, çalışır; fareyi kovalamaz, simgeleri taşımaz.
            [
                40.0,
                if night { 400.0 } else { 6.0 },
                20.0,
                14.0,
                16.0,
                2.0,
                0.0,
                on(!jumps.is_empty(), 7.0),
                on(on_window, 8.0),
                on(!world.icons.is_empty(), 6.0),
                0.0,
                0.0,
            ]
        } else if nosy {
            // Merakı sürer ama acele etmez: oturur, izler, az koşar.
            [
                28.0,
                if night { 400.0 } else { 20.0 },
                16.0,
                8.0,
                18.0,
                1.5,
                on(cursor_far, 3.0),
                on(!jumps.is_empty(), 8.0),
                on(on_window, 8.0),
                on(!world.icons.is_empty(), 16.0),
                on(world.can_carry && self.carry_wait <= 0.0 && !world.icons.is_empty(), 7.0),
                on(folder && self.enter_wait <= 0.0, 6.0),
            ]
        } else if self.cheerful {
            // Yerinde duramaz: koşar, seker, döner.
            [
                14.0,
                if night { 400.0 } else { 5.0 },
                5.0,
                22.0,
                20.0,
                16.0,
                on(cursor_far, 9.0),
                on(!jumps.is_empty(), 20.0),
                on(on_window, 9.0),
                on(!world.icons.is_empty(), 9.0),
                0.0,
                0.0,
            ]
        } else if self.drowsy {
            // Çoğu zaman oturur; kalkarsa ağır ağır yürür.
            [
                30.0,
                if night { 400.0 } else { 58.0 },
                14.0,
                4.0,
                14.0,
                0.0,
                0.0,
                on(!jumps.is_empty(), 4.0),
                on(on_window, 7.0),
                on(!world.icons.is_empty(), 4.0),
                0.0,
                0.0,
            ]
        } else if self.graceful {
            // Sakin gezer, sık oturur; başkasının eşyasına dokunmaz.
            [
                36.0,
                if night { 400.0 } else { 24.0 },
                16.0,
                12.0,
                22.0,
                1.0,
                on(cursor_far, 1.0),
                on(!jumps.is_empty(), 5.0),
                on(on_window, 8.0),
                on(!world.icons.is_empty(), 4.0),
                0.0,
                0.0,
            ]
        } else {
            weights
        };
        let on_icon = self.support.is_some_and(|p| p.id < 0);
        if on_icon {
            // Simgenin üstü yürünecek kadar geniş değil; dolanmak yerine iner.
            weights[8] += weights[4] + weights[5];
            (weights[4], weights[5]) = (0.0, 0.0);
        }
        let mut pick = self.rng.unit() * weights.iter().sum::<f32>();
        let mut choice = 0;
        for (i, w) in weights.iter().enumerate() {
            if pick < *w {
                choice = i;
                break;
            }
            pick -= w;
        }

        match choice {
            0 if self.drowsy && self.rng.chance(0.15) => {
                self.react(Reaction::Sleepy);
                let d = self.rng.range(4.0, 8.0);
                self.enter(State::Think, d);
            }
            1 if self.drowsy && self.rng.chance(0.78) => {
                self.sit(night);
                self.sleeping = true;
                self.react(Reaction::Sleepy);
            }
            1 => self.sit(night),
            2 if self.rng.chance(if self.stern { 0.25 } else { 0.45 }) => self.doll(),
            2 => {
                let d = self.rng.range(3.0, 6.0);
                if nosy && self.rng.chance(0.4) {
                    self.react(Reaction::Curious);
                }
                self.enter(State::Think, d);
            }
            3 if self.stern => {
                self.face = self.rng.sign();
                self.drill = 3 + (self.rng.unit() * 3.0) as u32;
                self.enter(State::Dash, 1.4);
            }
            3 if self.cheerful && self.rng.chance(0.70) => {
                self.solo = true;
                let d = self.rng.range(6.0, 11.0);
                self.enter(State::Dance, d);
            }
            3 if self.rng.chance(0.4) => {
                self.face = self.rng.sign();
                self.enter(State::Dash, 1.4);
            }
            3 => {
                let d = self.rng.range(4.0, 8.0);
                self.enter(State::Play, d);
            }
            4 | 5 => {
                let run = choice == 5;
                let d = if run {
                    self.rng.range(1.0, 2.5)
                } else {
                    self.rng.range(2.0, 6.0)
                };
                let dir = self.rng.sign();
                self.enter(
                    State::Move {
                        dir,
                        run,
                        turned: false,
                        drop: false,
                    },
                    d,
                );
            }
            6 => {
                let dir = (world.cursor.0 - self.x).signum();
                self.enter(State::Chase { dir }, 8.0);
            }
            7 => {
                let i = (self.rng.next() % jumps.len() as u64) as usize;
                let (tx, ty) = jumps[i];
                self.jump_to(world, tx, ty, s);
            }
            8 if on_icon || self.rise != Rise::Rope => {
                let dir = self.rng.sign();
                self.descend(world, self.x + dir * 200.0 * s, s);
            }
            8 => {
                let dir = self.rng.sign();
                self.enter(
                    State::Move {
                        dir,
                        run: false,
                        turned: false,
                        drop: true,
                    },
                    12.0,
                );
            }
            9 if self.choose(world, s, Errand::Look) => {}
            10 if self.choose(world, s, Errand::Carry) => {}
            11 if self.choose(world, s, Errand::Enter) => {}
            _ => self.idle(3.0, 9.0),
        }
    }

    /// Zıplanarak ulaşılabilecek iniş noktaları.
    fn jump_targets(&mut self, world: &World, s: f32) -> Vec<(f32, f32)> {
        let mut out = Vec::new();
        let origin = self
            .support
            .filter(|p| p.id != 0)
            .and_then(|p| piece_at(world, p.id, self.x));
        for surf in world.surfaces.iter().filter(|p| valid(p)) {
            let rise = self.y - surf.y;
            if rise.abs() < 30.0 * s || rise > MAX_RISE * s || rise < -MAX_DROP * s {
                continue;
            }
            let ledge = ledge_for(surf.id, s);
            let (lo, hi) = (surf.left + ledge, surf.right - ledge);
            if lo > hi {
                continue;
            }
            let mut tx = (self.x + self.rng.range(-250.0, 250.0) * s).clamp(lo, hi);
            let Some(a) = nearest_area(world, tx, surf.y) else {
                continue;
            };
            tx = clamp_inner(tx, a.left, a.right, BODY * s);
            let reachable = tx >= lo && tx <= hi && (tx - self.x).abs() <= 400.0 * s;
            let visible = if surf.id == 0 {
                on_screen(world, tx, surf.y)
            } else {
                stands(world, surf.id, tx, surf.y, s)
            };
            // Aşağı inerken kendi penceresinin içinden geçmesin.
            let through = rise < 0.0 && origin.is_some_and(|o| tx >= o.left && tx <= o.right);
            if reachable && visible && !through {
                out.push((tx, surf.y));
            }
        }
        out
    }

    /// Oraya nasıl gideceğini seçer: yakınsa zıplar, yüksekse huyuna göre çıkar, uzaksa önce iner.
    fn jump_to(&mut self, world: &World, tx: f32, ty: f32, s: f32) {
        let (rise, dx) = (self.y - ty, tx - self.x);
        let hop = (-LONG_DROP * s..=HOP * s).contains(&rise);
        let glide_gap = self.rise == Rise::Glide && (rise.abs() > 45.0 * s || dx.abs() > 240.0 * s);
        if self.rise != Rise::Rope && (!hop || dx.abs() > LEAP_SPAN * s || glide_gap) {
            let span = if self.rise == Rise::Glide { 1100.0 } else { 420.0 };
            match edge_at(world, tx, ty) {
                Some(p) if dx.abs() <= span * s => self.set_off(p.id, tx, ty, s),
                _ => self.descend(world, tx, s),
            }
            return;
        }
        if rise > HOP * s {
            let mut dir = if dx.abs() > 1.0 { dx.signum() } else { self.face };
            if !on_screen(world, tx - dir * (HAND + BODY) * s, self.y) {
                dir = -dir;
            }
            let x = tx - dir * HAND * s;
            let floor = self.support.is_some_and(|p| p.id == 0);
            let walk = self
                .support
                .and_then(|p| piece_at(world, p.id, self.x))
                .is_some_and(|p| {
                    let ledge = ledge_for(p.id, s);
                    x > p.left + ledge && x < p.right - ledge
                });
            if floor || walk {
                self.enter(State::Reach { x, dir, tx, ty }, 10.0);
            } else if (x - self.x).abs() <= 110.0 * s {
                // Dar yerde yürüyemez; ipi durduğu yerden atar.
                self.enter(State::Throw { dir, tx, ty }, THROW_SECS);
            } else {
                self.descend(world, tx, s);
            }
            return;
        }
        if dx.abs() > LEAP_SPAN * s && rise >= -LONG_DROP * s {
            self.descend(world, tx, s);
            return;
        }
        if rise < -LONG_DROP * s
            && let Some(to) = floor_below(world, self.x, self.y + 1.0)
        {
            if !on_screen(world, self.x - self.face * (HAND + BODY) * s, self.y) {
                self.face = -self.face;
            }
            self.support = None;
            self.rope = Some(Rope { x: self.x, top: self.y, bottom: to, reach: 1.0 });
            self.enter(State::Slide { x: self.x, to }, 20.0);
            return;
        }
        let (vx, vy) = self.launch(world, tx, ty, s);
        self.enter(State::Crouch { vx, vy, leave: true }, 0.18);
        self.leap = true;
    }

    /// Bulunduğu yerden zemine iner; `toward`: ineceği taraf.
    fn descend(&mut self, world: &World, toward: f32, s: f32) {
        let ground = self.support.is_none_or(|p| p.id == 0);
        let mut dir = if toward < self.x { -1.0 } else { 1.0 };
        if !on_screen(world, self.x + dir * (110.0 + BODY) * s, self.y) {
            dir = -dir;
        }
        let x = self.x + dir * 110.0 * s;
        let to = if on_screen(world, x, self.y) { floor_below(world, x, self.y + 1.0).map(|y| (x, y)) } else { None };
        let Some(to) = to.filter(|_| !ground) else {
            self.goal = None;
            if ground {
                self.idle(1.0, 3.0);
            } else {
                self.fall(0.0, 0.0, true);
            }
            return;
        };
        if to.1 - self.y <= LONG_DROP * s {
            let (vx, vy) = self.launch(world, to.0, to.1, s);
            self.enter(State::Crouch { vx, vy, leave: true }, 0.18);
            self.leap = true;
        } else if self.rise != Rise::Rope {
            self.set_off(0, to.0, to.1, s);
        } else {
            self.jump_to(world, self.x, floor_below(world, self.x, self.y + 1.0).unwrap_or(to.1), s);
        }
    }

    /// İpsiz yolculuğu başlatır.
    fn set_off(&mut self, id: isize, tx: f32, ty: f32, s: f32) {
        let from = (self.x, self.y);
        let (dx, dy) = ((tx - from.0).abs() / s, (ty - from.1).abs() / s);
        let len = dx.hypot(dy);
        let (hops, secs) = match self.rise {
            Rise::Steps => {
                let n = (dy / 150.0).max(dx / 170.0).ceil().clamp(2.0, 12.0);
                (n, n * HOP_SECS)
            }
            Rise::Cloud => (0.0, FORM_SECS * 2.0 + (len / 210.0).clamp(1.4, 7.0)),
            _ => (0.0, GATHER_SECS + (len / 430.0).clamp(1.0, 2.9)),
        };
        if (tx - from.0).abs() > 1.0 {
            self.face = (tx - from.0).signum();
        }
        self.support = None;
        self.sleeping = false;
        if id != 0 && self.reaction.is_none() {
            self.react(Reaction::Rise);
        }
        self.enter(State::Ride { id, from, to: (tx, ty), hops }, secs);
    }

    /// Yolculuğun bir adımı. Varılacak yer taşınırsa izler, kaybolursa düşer.
    fn ride(&mut self, world: &World, s: f32, id: isize, from: (f32, f32), to: (f32, f32), hops: f32) {
        let k = (self.t / self.dur).clamp(0.0, 1.0);
        let into = matches!(self.goal, Some((g, Errand::Enter)) if g == id);
        let to = if id == 0 {
            floor_at(world, to.0, to.1, STEP * s).map(|y| (to.0, y))
        } else {
            window_extent(world, id).and_then(|p| {
                let x = clamp_inner(to.0, p.left, p.right, ledge_for(id, s));
                let p = piece_at(world, id, x)?;
                if stands(world, id, x, p.y, s) {
                    Some((x, p.y))
                } else {
                    // Üstünde yer olmayan klasöre altından girer.
                    into.then_some((x, p.y + UNDER * s))
                }
            })
        };
        let Some(to) = to else {
            self.fall(0.0, 0.0, false);
            return;
        };
        self.state = State::Ride { id, from, to, hops };
        let top = nearest_area(world, to.0, to.1).map_or(f32::MIN, |a| a.top + CEILING * s);
        (self.x, self.y) = self.way(k, from, to, hops, top, s);
        if k < 1.0 {
            return;
        }
        if id != 0 && piece_at(world, id, to.0).is_none_or(|p| (p.y - to.1).abs() > 1.0) {
            self.go_in(id, world);
            return;
        }
        self.support = if id == 0 {
            Some(Support { id: 0, y: to.1, left: to.0, right: to.0 })
        } else {
            window_extent(world, id)
        };
        (self.thrown, self.dizzy) = (false, false);
        if self.rise == Rise::Cloud {
            self.enter(State::SitUp(After::Idle), 0.5);
        } else {
            self.enter(State::Land, 0.3);
        }
    }

    /// Yolun `k` anındaki yeri. Hepsi başta ve sonda yavaşlar; varışa üstten konar.
    fn way(&self, k: f32, from: (f32, f32), to: (f32, f32), hops: f32, top: f32, s: f32) -> (f32, f32) {
        let (dx, up) = (to.0 - from.0, from.1 - to.1);
        let bezier = |u: f32, p1: (f32, f32), p2: (f32, f32), p0: (f32, f32), p3: (f32, f32)| {
            let v = 1.0 - u;
            let (a, b, c, d) = (v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u);
            (a * p0.0 + b * p1.0 + c * p2.0 + d * p3.0, a * p0.1 + b * p1.1 + c * p2.1 + d * p3.1)
        };
        // Yol ekranın üstünden taşmasın; varış daha yukarıdaysa ona uyar.
        let low = |y: f32| y.max(top.min(to.1).min(from.1));
        match self.rise {
            Rise::Steps => {
                let u = k * hops;
                let i = u.floor().min(hops - 1.0);
                let f = u - i;
                let (a, b) = (pad(i, hops, from, to, s), pad(i + 1.0, hops, from, to, s));
                // Basamağa basınca bir an durur, sonra yaylanır.
                let g = ((f - 0.16) / 0.84).clamp(0.0, 1.0);
                let arc = 4.0 * g * (1.0 - g) * (34.0 * s + (a.1 - b.1).max(0.0) * 0.30);
                (a.0 + (b.0 - a.0) * smooth(g), low(a.1 + (b.1 - a.1) * g - arc))
            }
            Rise::Cloud => {
                let edge = FORM_SECS / self.dur;
                let lift = CLOUD * s * smooth(k / edge).min(smooth((1.0 - k) / edge));
                let u = smooth((k - edge) / (1.0 - 2.0 * edge));
                let (p1, p2) = if up >= 0.0 {
                    ((from.0, from.1 - 0.62 * up), (to.0 - 0.1 * dx, low(to.1 - 34.0 * s)))
                } else {
                    ((from.0 + 0.8 * dx, from.1), (to.0, from.1 - 0.45 * up))
                };
                let (x, y) = bezier(u, p1, p2, from, to);
                // Hafifçe salınır; uçlarda salınım söner.
                let sway = (4.0 * u * (1.0 - u)).min(1.0);
                (x + (self.t * 1.7).sin() * 8.0 * s * sway, y - lift + (self.t * 2.7).sin() * 3.0 * s * sway)
            }
            _ => {
                let edge = GATHER_SECS / self.dur;
                let lift = 16.0 * s;
                let q = ((k - edge) / (1.0 - edge)).clamp(0.0, 1.0);
                let start = (from.0, from.1 - lift * smooth(k / edge));
                if q <= 0.0 {
                    return start;
                }
                let (p1, p2) = if up >= 0.0 {
                    ((from.0 + 0.06 * dx, low(from.1 - (0.58 * up).max(110.0 * s))), (to.0 - 0.20 * dx, low(to.1 - 84.0 * s)))
                } else {
                    ((from.0 + 0.55 * dx, low(from.1 - 70.0 * s)), (to.0 - 0.12 * dx, low(to.1 - 190.0 * s)))
                };
                // Eğrinin parametresi yola eşit dağılmaz; geçilen uzunluğa göre bulunur.
                const N: usize = 24;
                let at = |i: usize| bezier(i as f32 / N as f32, p1, p2, start, to);
                let mut sum = [0.0; N + 1];
                for i in 1..=N {
                    let (a, b) = (at(i - 1), at(i));
                    sum[i] = sum[i - 1] + (b.0 - a.0).hypot(b.1 - a.1);
                }
                let want = cruise(q) * sum[N];
                let i = sum.iter().position(|d| *d >= want).unwrap_or(N).max(1);
                let part = (want - sum[i - 1]) / (sum[i] - sum[i - 1]).max(1e-3);
                bezier((i as f32 - 1.0 + part.clamp(0.0, 1.0)) / N as f32, p1, p2, start, to)
            }
        }
    }

    /// Çizim için yolculuğun o anı.
    fn ride_view(&self) -> Option<Ride> {
        let State::Ride { from, to, hops, .. } = self.state else { return self.hunt_view() };
        let k = (self.t / self.dur).clamp(0.0, 1.0);
        let mut pads = [(0.0, 0.0, 0.0); 3];
        let glow = match self.rise {
            Rise::Steps => {
                let u = k * hops;
                let i = u.floor();
                // Bastığı, sıradaki ve sönmekte olan basamak. İlk ve son yer gerçek zemindir.
                for (slot, n) in pads.iter_mut().zip([i, i + 1.0, i - 1.0]) {
                    if n >= 1.0 && n < hops {
                        let age = u - n;
                        let light = if age < 0.0 { smooth(1.0 + age) } else { 1.0 - smooth((age - 0.5) / 1.2) };
                        let (x, y) = pad(n, hops, from, to, self.scale);
                        // Basılınca biraz çöker.
                        let dip = if (0.0..0.3).contains(&age) { (age / 0.3 * std::f32::consts::PI).sin() * 5.0 * self.scale } else { 0.0 };
                        *slot = (x, y + dip, light);
                    }
                }
                1.0
            }
            Rise::Cloud => {
                let edge = FORM_SECS / self.dur;
                smooth(k / edge).min(smooth((1.0 - k) / (edge * 0.7)))
            }
            _ => {
                let edge = GATHER_SECS / self.dur;
                smooth(k / edge) * (1.0 - smooth((k - edge) / (1.4 * edge)))
            }
        };
        Some(Ride { rise: self.rise, k, glow, pads })
    }

    /// (tx, ty) noktasına konduran ilk hız.
    fn launch(&self, world: &World, tx: f32, ty: f32, s: f32) -> (f32, f32) {
        let (up, down) = (GRAVITY * JUMP_GRAVITY * s, GRAVITY * DROP_GRAVITY * s);
        let rise = self.y - ty;
        let mut apex = rise.max(0.0) + 46.0 * s;
        if let Some(a) = nearest_area(world, tx, ty) {
            let max_apex = (self.y - (a.top + CEILING * s * 0.6)).max(rise.max(0.0));
            apex = apex.min(max_apex);
        }
        let time = ((2.0 * apex / up).sqrt() + (2.0 * (apex - rise).max(0.0) / down).sqrt()).max(0.05);
        ((tx - self.x) / time, -(2.0 * up * apex).sqrt())
    }

    /// Kol kol yükselir; kenara gelince üstüne atlar. Zemin kayarsa izler, kaybolursa düşer.
    fn climb(&mut self, h: f32, world: &World, s: f32, id: isize, tx: f32) {
        let into = matches!(self.goal, Some((g, Errand::Enter)) if g == id);
        let Some(p) = piece_at(world, id, tx).filter(|p| into || stands(world, id, tx, p.y, s)) else {
            self.fall(0.0, 0.0, false);
            return;
        };
        let under = !stands(world, id, tx, p.y, s);
        self.state = State::Climb { id, tx, ty: p.y };
        // Dar yerden başladıysa ipin yanına kayar.
        let side = tx - self.face * HAND * s;
        self.x += (side - self.x) * (h * 9.0).min(1.0);
        if let Some(r) = &mut self.rope {
            r.top = p.y;
        }
        self.y -= CLIMB_SPEED * s * (1.0 - (self.t * PULLS * TAU).cos()) * h;
        if under {
            // Üstünde durulacak yer olmayan klasöre altından girer.
            if self.y <= p.y + UNDER * s {
                self.go_in(id, world);
            } else if self.t >= self.dur {
                self.fall(0.0, 0.0, false);
            }
        } else if self.y <= p.y + 100.0 * s {
            let (vx, vy) = self.launch(world, tx, p.y, s);
            self.fall(vx, vy, false);
            self.leaping = true;
        } else if self.t >= self.dur {
            self.fall(0.0, 0.0, false);
        }
    }

    /// İşi biten ipi yukarı toplar.
    fn reel(&mut self, h: f32, s: f32) {
        if self.roped() {
            return;
        }
        self.rope = self.rope.and_then(|mut r| {
            r.reach = 1.0;
            r.bottom -= 2600.0 * s * h;
            (r.bottom > r.top).then_some(r)
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn walk(
        &mut self,
        h: f32,
        world: &World,
        s: f32,
        dir: f32,
        run: bool,
        turned: bool,
        drop: bool,
    ) {
        let speed = if run { RUN_SPEED * self.temper.run } else { WALK_SPEED * self.temper.walk } * s;
        if self.advance(h, world, s, dir, speed) {
            return;
        }
        // Zeminin ucuna gelindi.
        let on_window = self.support.is_some_and(|p| p.id != 0);
        if on_window && (drop || self.rng.chance(0.2)) {
            // Ekran dışına atlamasın.
            if on_screen(world, self.x + dir * (BODY + 30.0) * s, self.y) {
                if self.rise == Rise::Rope {
                    self.fall(dir * 110.0 * s, -200.0 * s, true);
                } else {
                    self.descend(world, self.x + dir * 200.0 * s, s);
                }
                return;
            }
        }
        if turned {
            self.idle(2.0, 6.0);
        } else {
            self.state = State::Move {
                dir: -dir,
                run,
                turned: true,
                drop,
            };
        }
    }

    /// Bir adım ilerler; zeminin ucundaysa hareket etmeden `false` döner.
    fn advance(&mut self, h: f32, world: &World, s: f32, dir: f32, speed: f32) -> bool {
        let Some(sup) = self.support else {
            return false;
        };
        let nx = self.x + dir * speed * h;

        if sup.id != 0 {
            let probe = nx + dir * ledge_for(sup.id, s);
            let Some(piece) = piece_at(world, sup.id, self.x) else {
                return false;
            };
            let inside = if dir > 0.0 {
                probe <= piece.right
            } else {
                probe >= piece.left
            };
            if inside && on_screen(world, nx + dir * BODY * s, self.y) {
                self.x = nx;
                return true;
            }
            return false;
        }

        let probe = nx + dir * BODY * s;
        let step = STEP * s;
        let ahead = floor_below(world, probe, self.y - step);
        let Some(ahead_y) = ahead else {
            return false;
        };
        // Alçak monitöre ancak görünür kalacaksa geçilir.
        if ahead_y > self.y + step && !on_screen(world, probe, self.y - HEADROOM * s) {
            return false;
        }
        self.x = nx;
        if let Some(y) = floor_at(world, nx, self.y, step) {
            self.y = y;
            self.support = Some(Support { y, ..sup });
        } else if floor_below(world, nx, self.y).is_some() {
            self.fall(dir * speed, 0.0, false);
        }
        true
    }

    fn chase(&mut self, h: f32, world: &World, s: f32) {
        if self.take_off(world, s) {
            return;
        }
        let dx = self.target(world) - self.x;
        if !dx.is_finite() {
            self.idle(2.0, 5.0);
        } else if dx.abs() <= 50.0 * s && self.ball > 0.0 {
            self.enter(State::Idle, 0.12);
        } else if dx.abs() <= 50.0 * s {
            if self.game > 0.0 {
                self.catches += 1;
                self.react(Reaction::Caught);
            } else if self.come > 0.0 {
                self.come = 0.0;
                self.react(Reaction::Hello);
            }
            self.wave();
        } else if self.t >= self.dur && !self.eager() {
            let d = self.rng.range(3.0, 5.0);
            self.enter(State::Think, d);
        } else {
            let dir = dx.signum();
            self.state = State::Chase { dir };
            let speed = if self.game > 0.0 || self.ball > 0.0 { 1.4 } else { self.temper.run } * RUN_SPEED * s;
            if self.advance(h, world, s, dir, speed) {
                return;
            }
            if !self.eager() {
                self.idle(2.0, 5.0);
            } else if self.support.is_some_and(|p| p.id != 0)
                && on_screen(world, self.x + dir * (BODY + 30.0) * s, self.y)
            {
                // Hedef pencerenin dışında: kenardan atlar.
                self.fall(dir * 110.0 * s, -200.0 * s, true);
            } else {
                self.enter(State::Idle, 0.5);
            }
        }
    }

    fn fly(
        &mut self,
        h: f32,
        world: &World,
        s: f32,
        mut vx: f32,
        mut vy: f32,
        skip: Option<(isize, f32)>,
    ) {
        let g = GRAVITY
            * s
            * match (self.leaping, vy < 0.0) {
                (false, _) => 1.0,
                (true, true) => JUMP_GRAVITY,
                (true, false) => DROP_GRAVITY,
            };
        let py = self.y;
        let mut ny = py + vy * h + 0.5 * g * h * h;
        vy = (vy + g * h).min(MAX_FALL * s);
        ny = ny.min(py + MAX_FALL * s * h);
        let mut nx = self.x + vx * h;

        // İsteyerek zıplarken kenardaki simgeye de konabilsin.
        let (edge, ceiling) = if self.leaping { (6.0, 50.0) } else { (BODY, CEILING) };
        // Monitör kenarlarından hafifçe seker (yalnız daha dışarı gidiyorsa).
        if vx != 0.0 && !world.areas.is_empty() {
            let out = !on_screen(world, nx + vx.signum() * edge * s, py);
            let moving_out = nearest_area(world, self.x, py)
                .is_none_or(|a| (vx < 0.0 && nx < a.left + edge * s) || (vx > 0.0 && nx > a.right - edge * s));
            if out && moving_out {
                vx = -vx * 0.4;
                nx = self.x;
            }
        }
        if vy < 0.0 && !world.areas.is_empty() && !on_screen(world, nx, ny - ceiling * s) {
            vy = -vy * 0.3;
            ny = py;
        }
        self.x = nx;

        // Yalnız inerken ve yol boyunca taranarak konulur; hızlı düşüş içinden geçmez.
        if ny >= py
            && let Some((sup, lx)) = landing(world, nx, py, ny, s, skip)
        {
            let impact = vy;
            self.x = lx;
            self.y = sup.y;
            self.support = Some(sup);
            let hurt = self.dizzy || (self.thrown && impact > HARD_LANDING * s);
            self.dizzy = false;
            let dropped = std::mem::take(&mut self.thrown);
            if dropped && !hurt && !self.talking {
                self.react(Reaction::Dropped);
            }
            if hurt {
                self.react(Reaction::Dizzy);
                self.enter(State::Dizzy, 2.6);
            } else if impact > 120.0 * s {
                self.enter(State::Land, 0.3);
            } else if self.talking {
                self.talk();
            } else {
                self.idle(1.0, 4.0);
            }
            return;
        }
        self.y = ny;
        self.state = State::Air { vx, vy, skip };
    }

    /// Ekran dışında kaldıysa en yakın çalışma alanına geri koyar.
    fn rescue(&mut self, world: &World, s: f32) {
        if on_screen(world, self.x, self.y) {
            return;
        }
        let Some(a) = nearest_area(world, self.x, self.y) else {
            return;
        };
        self.x = clamp_inner(self.x, a.left, a.right, BODY * s);
        self.y = self.y.max(a.top).min(a.bottom);
        if let State::Air { skip, .. } = self.state {
            self.state = State::Air {
                vx: 0.0,
                vy: 0.0,
                skip,
            };
        }
    }

    fn pose(&self) -> Pose {
        let cycle = |anim: Anim, fps: f32| (anim, (self.t * fps) as usize % anim.frames());
        let step = |fps: f32| ((self.t * fps) as usize).min(2);
        let once = |fps: f32, n: usize| ((self.t * fps) as usize).min(n - 1);
        let run_anim = |dir: f32| {
            if dir > 0.0 {
                Anim::RunRight
            } else {
                Anim::RunLeft
            }
        };
        // Zıplama karesi olmayan karakter havada koşu adımında durur.
        let leap = |jump: usize, step: usize| {
            if self.stride { (run_anim(self.face), step) } else { (Anim::Jump, jump) }
        };
        let (anim, frame) = match self.state {
            State::Reach { x, .. } => cycle(run_anim(x - self.x), 13.0),
            State::Throw { .. } if self.climbs => (Anim::Dash, (self.t / self.dur * 6.0).clamp(0.0, 5.0) as usize),
            State::Throw { dir, .. } => (run_anim(dir), if self.t < self.dur * 0.35 { 2 } else { 0 }),
            State::Climb { .. } | State::Slide { .. } if self.climbs => {
                let anim = if self.face > 0.0 { Anim::ClimbRight } else { Anim::ClimbLeft };
                let sliding = matches!(self.state, State::Slide { .. });
                (anim, if sliding { 2 } else { (self.t * PULLS * 4.0) as usize % 8 })
            }
            State::Climb { .. } => {
                let pull = self.t * PULLS;
                let arm = if pull as usize % 2 == 0 { 0 } else { 4 };
                (run_anim(self.face), if pull.fract() > 0.72 { arm + 2 } else { arm })
            }
            State::Slide { .. } => (run_anim(self.face), 2),
            State::Ride { hops, .. } if self.climbs => {
                let anim = if self.face > 0.0 { Anim::ClimbRight } else { Anim::ClimbLeft };
                let k = (self.t / self.dur).clamp(0.0, 1.0);
                let frame = if k < 0.16 {
                    usize::from(k >= 0.08)
                } else if k < 0.86 {
                    match self.rise {
                        Rise::Steps => 2 + (((k * hops).fract() * 4.0) as usize).min(3),
                        Rise::Cloud => 2 + (self.t * 4.5) as usize % 4,
                        _ => 2 + (self.t * 7.0) as usize % 4,
                    }
                } else {
                    6 + usize::from(k >= 0.93)
                };
                (anim, frame)
            }
            State::Ride { hops, .. } => {
                let k = (self.t / self.dur).clamp(0.0, 1.0);
                match self.rise {
                    Rise::Steps => match (k * hops).fract() {
                        f if f < 0.16 => leap(0, 2),
                        f if f < 0.45 => leap(1, 0),
                        f if f < 0.70 => leap(2, 1),
                        _ => leap(3, 4),
                    },
                    // Oturur; yol boyunca uyuklar.
                    Rise::Cloud if self.t < 0.5 => (Anim::Sit, step(6.0)),
                    Rise::Cloud => (Anim::Sit, 3 + (self.t * 1.5) as usize % 5),
                    _ if self.t < GATHER_SECS * 0.7 || k > 0.9 => (Anim::Idle, 0),
                    _ => (run_anim(self.face), if (self.t * 3.0) as usize % 2 == 0 { 2 } else { 6 }),
                }
            }
            State::Hover if self.rope.is_some() && self.climbs => {
                (if self.face > 0.0 { Anim::ClimbRight } else { Anim::ClimbLeft }, 2)
            }
            State::Hover if self.rope.is_some() => (run_anim(self.face), 2),
            State::Hover => cycle(Anim::Wave, 6.0),
            State::Hunt { hop, .. } if self.climbs => {
                let anim = if self.face > 0.0 { Anim::ClimbRight } else { Anim::ClimbLeft };
                let frame = match self.rise {
                    Rise::Steps => 2 + ((hop * 4.0) as usize).min(3),
                    Rise::Cloud => 2 + (self.t * 4.5) as usize % 4,
                    _ => 2 + (self.t * 7.0) as usize % 4,
                };
                (anim, frame)
            }
            State::Hunt { hop, .. } => match self.rise {
                Rise::Steps => match hop {
                    f if f < 0.16 => leap(0, 2),
                    f if f < 0.45 => leap(1, 0),
                    f if f < 0.70 => leap(2, 1),
                    _ => leap(3, 4),
                },
                Rise::Cloud if self.t < 0.5 => (Anim::Sit, step(6.0)),
                Rise::Cloud => (Anim::Sit, 3 + (self.t * 1.5) as usize % 5),
                _ if self.airtime < GATHER_SECS * 0.5 => (Anim::Idle, 0),
                _ => (run_anim(self.face), if (self.t * 3.0) as usize % 2 == 0 { 2 } else { 6 }),
            },
            // Savrulurken ayaklarıyla dengesini arar.
            State::Tumble { .. } if self.slip().abs() > 620.0 => leap(3, 4),
            State::Tumble { .. } => cycle(run_anim(-self.slip()), 15.0),
            State::Cut => (Anim::Dash, (2 + (self.t * 11.0) as usize).min(7)),
            State::Idle if self.drowsy => (Anim::Idle, doze(self.t)),
            State::Idle => cycle(Anim::Idle, 4.0),
            State::Think => cycle(Anim::Think, 4.0),
            State::Play => cycle(Anim::Play, 7.0),
            State::Talk => cycle(Anim::Talk, 7.0),
            State::Wave => cycle(Anim::Wave, 6.0),
            State::Leave(_) => match self.t {
                t if t < 1.15 => (Anim::Idle, 0),
                t if t < 1.45 => (Anim::RunLeft, 2),
                t if t < 1.75 => (Anim::RunRight, 2),
                _ => leap(1, 0),
            },
            State::Dance if self.dances => cycle(Anim::Dance, 6.0),
            State::Dance => match (self.t / 2.0) as usize % 4 {
                0 => cycle(Anim::Wave, 6.0),
                1 => cycle(run_anim(if self.t % 1.0 < 0.5 { 1.0 } else { -1.0 }), 11.0),
                2 => cycle(Anim::Play, 8.0),
                _ => cycle(Anim::Wave, 8.0),
            },
            State::Toss if self.t < self.dur * 0.42 => leap(0, 2),
            State::Toss => leap(1, 0),
            State::Kick => (run_anim(self.face), 1),
            State::Duck => leap(0, 2),
            State::Lurk => (Anim::Idle, 0),
            State::Peek => match self.t {
                t if t < 0.55 => (Anim::Idle, 0),
                t if t < 0.9 => (Anim::RunLeft, 2),
                t if t < 1.25 => (Anim::RunRight, 2),
                _ => (Anim::Idle, 0),
            },
            State::Land if self.stride => (Anim::Idle, 0),
            State::Land => (Anim::Jump, 4),
            State::Happy => cycle(Anim::Wave, 5.0),
            State::Dizzy => (Anim::Sit, 3 + (self.t * 2.0) as usize % 5),
            State::Dash => (Anim::Dash, once(7.0, 8)),
            // Çağırma 0-4, tutma 5-12 (döngü), kaldırma 13-15.
            State::Doll => {
                let left = ((self.dur - self.t) * 8.0).max(0.0) as usize;
                let frame = match (self.t * 8.0) as usize {
                    i @ 0..=4 => i,
                    _ if left < 3 => 15 - left,
                    i => 5 + (i - 5) / 2 % 8,
                };
                (Anim::Doll, frame)
            }
            State::Go { dir } => cycle(run_anim(dir), 13.0 * self.temper.run),
            State::Enter(_) if self.t < 0.4 => leap(0, 2),
            State::Enter(_) if self.t < 0.68 => leap(1, 0),
            State::Enter(_) => leap(3, 4),
            State::Gone => (Anim::Jump, 2),
            State::Move { dir, run, .. } => {
                cycle(run_anim(dir), if run { 13.0 * self.temper.run } else { 7.0 * self.temper.walk })
            }
            State::Chase { dir } => cycle(run_anim(dir), 13.0),
            State::Crouch { .. } => leap(0, 2),
            State::SitDown => (Anim::Sit, step(6.0)),
            State::SitLoop => {
                let fps = if self.sleeping { 1.5 } else { 3.0 };
                (Anim::Sit, 3 + (self.t * fps) as usize % 5)
            }
            State::SitUp(_) => (Anim::Sit, 2 - step(6.0)),
            State::Air { vy, .. } => {
                if vy < -250.0 {
                    leap(1, 0)
                } else if vy <= 250.0 {
                    leap(2, 1)
                } else {
                    leap(3, 4)
                }
            }
            // Sürüklenirken bacakları çırpar; dururken bakınır, arada yine çırpınır.
            State::Held if self.drag_v.abs() > 60.0 => cycle(run_anim(self.drag_v), 12.0),
            State::Held => match self.t % 4.0 {
                k if k < 1.0 => cycle(Anim::RunRight, 10.0),
                k if k < 2.0 => cycle(Anim::RunLeft, 10.0),
                _ => cycle(Anim::Wave, 5.0),
            },
        };
        let calm = matches!(self.state, State::Idle | State::Think | State::Talk)
            || (self.state == State::SitLoop && !self.sleeping);
        let act = match self.state {
            State::Move { run: false, .. } => Act::Walk,
            State::Move { .. } | State::Go { .. } | State::Chase { .. } => Act::Run,
            State::Crouch { .. } => Act::Crouch(self.t / self.dur),
            State::Air { .. } => Act::Air,
            State::Held => Act::Held,
            State::Dash | State::Kick => Act::Lunge(self.t / self.dur),
            State::Toss => Act::Toss(self.t / self.dur),
            State::Dance => Act::Dance,
            State::Reach { .. } => Act::Run,
            State::Throw { .. } => Act::Throw(self.t / self.dur),
            State::Climb { .. } => Act::Climb((self.t * PULLS).fract()),
            State::Slide { .. } => Act::Climb(0.0),
            State::Hover if self.rope.is_some() => Act::Climb(0.0),
            State::Hunt { hop, .. } if self.rise == Rise::Steps => Act::Ride(self.rise, hop),
            State::Hover if self.rise == Rise::Steps => Act::Ride(self.rise, 0.5),
            State::Hunt { .. } | State::Hover => Act::Ride(self.rise, self.hunt_view().map_or(0.5, |r| r.k)),
            State::Tumble { .. } => Act::Tumble(self.slip()),
            State::Cut => Act::Lunge(0.26 + 0.74 * self.t / self.dur),
            State::Ride { hops, .. } => {
                let k = (self.t / self.dur).clamp(0.0, 1.0);
                Act::Ride(self.rise, if self.rise == Rise::Steps { (k * hops).fract() } else { k })
            }
            State::SitLoop if self.sleeping => Act::Sleep,
            _ => Act::Stand,
        };
        Pose {
            act,
            dir: self.face,
            sink: match self.state {
                State::Duck => smooth(self.t / self.dur),
                State::Lurk => 1.0,
                State::Peek => {
                    let up = back(self.t / 0.3) * (1.0 - smooth((self.t - self.dur + 0.22) / 0.22));
                    (1.0 - 0.52 * up).clamp(0.0, 1.0)
                }
                _ => 0.0,
            },
            folder: match self.state {
                State::Enter(icon) => Some(Folder { icon, t: self.t, leaving: false }),
                State::Leave(icon) => Some(Folder { icon, t: self.t, leaving: true }),
                _ => None,
            },
            rope: self.rope,
            ride: self.ride_view(),
            x: self.x,
            y: self.y,
            anim,
            frame,
            sleeping: self.sleeping && self.state == State::SitLoop,
            can_talk: calm,
            reaction: None,
            event: None,
            tilt: if self.state == State::Held {
                self.swing + (self.t * 3.5).sin() * 0.07
            } else {
                0.0
            },
            size: match self.state {
                State::Gone => 0.0,
                _ => self.appear,
            },
        }
    }
}

fn finite(v: f32, or: f32) -> f32 {
    if v.is_finite() { v } else { or }
}

/// `p` noktasının a-b doğru parçasına uzaklığı.
fn segment_distance(a: (f32, f32), b: (f32, f32), p: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx * dx + dy * dy;
    let t = if len > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (a.0 + dx * t - p.0).hypot(a.1 + dy * t - p.1)
}

fn valid(s: &Surface) -> bool {
    s.left.is_finite() && s.right.is_finite() && s.y.is_finite() && s.left <= s.right
}

fn contains(a: &Rect, x: f32, y: f32) -> bool {
    x >= a.left - 0.5 && x <= a.right + 0.5 && y >= a.top - 0.5 && y <= a.bottom + 0.5
}

fn on_screen(world: &World, x: f32, y: f32) -> bool {
    world.areas.iter().any(|a| contains(a, x, y))
}

fn nearest_area(world: &World, x: f32, y: f32) -> Option<Rect> {
    let dist = |a: &Rect| {
        let dx = (a.left - x).max(x - a.right).max(0.0);
        let dy = (a.top - y).max(y - a.bottom).max(0.0);
        dx * dx + dy * dy
    };
    world
        .areas
        .iter()
        .filter(|a| {
            a.left.is_finite() && a.top.is_finite() && a.right.is_finite() && a.bottom.is_finite()
        })
        .filter(|a| a.left <= a.right && a.top <= a.bottom)
        .min_by(|a, b| dist(a).total_cmp(&dist(b)))
        .copied()
}

fn clamp_inner(v: f32, lo: f32, hi: f32, margin: f32) -> f32 {
    let m = margin.min((hi - lo) * 0.5).max(0.0);
    v.max(lo + m).min(hi - m)
}

fn at_screen_edge(world: &World, x: f32) -> bool {
    world
        .areas
        .iter()
        .any(|a| (a.left - x).abs() < 1.5 || (a.right - x).abs() < 1.5)
}

fn has_headroom(world: &World, x: f32, y: f32, s: f32) -> bool {
    on_screen(world, x, y) && on_screen(world, x, y - HEADROOM * s)
}

fn ledge_for(id: isize, s: f32) -> f32 {
    if id < 0 { 4.0 * s } else { LEDGE * s }
}

/// Bu zeminde durulabilir mi; simgede daha az boşluk yeter.
fn stands(world: &World, id: isize, x: f32, y: f32, s: f32) -> bool {
    let room = if id < 0 { ICON_HEADROOM } else { HEADROOM };
    on_screen(world, x, y) && on_screen(world, x, y - room * s)
}

/// Simgenin üstünde karaktere yer var mı.
pub fn fits(world: &World, i: &IconSpot, s: f32) -> bool {
    stands(world, i.id, (i.left + i.right) * 0.5, i.y, s)
}

/// Hızlanır, sabit gider, daha uzun yavaşlar; 0..=1 yolun payı.
fn cruise(q: f32) -> f32 {
    const UP: f32 = 0.25;
    const DOWN: f32 = 0.40;
    let v = 1.0 / (1.0 - (UP + DOWN) * 0.5);
    match q.clamp(0.0, 1.0) {
        q if q < UP => v * q * q / (2.0 * UP),
        q if q < 1.0 - DOWN => v * (q - UP * 0.5),
        q => 1.0 - v * (1.0 - q) * (1.0 - q) / (2.0 * DOWN),
    }
}

/// `n`. basamağın yeri; basamaklar yolun iki yanına sırayla dizilir.
fn pad(n: f32, hops: f32, from: (f32, f32), to: (f32, f32), s: f32) -> (f32, f32) {
    let k = (n / hops).clamp(0.0, 1.0);
    let side = if n <= 0.0 || n >= hops { 0.0 } else if n as i32 % 2 == 0 { 26.0 } else { -26.0 };
    (from.0 + (to.0 - from.0) * k + side * s, from.1 + (to.1 - from.1) * k)
}

/// İpin takılacağı kenar.
fn edge_at(world: &World, x: f32, y: f32) -> Option<Surface> {
    world
        .surfaces
        .iter()
        .filter(|p| valid(p) && x >= p.left && x <= p.right && (p.y - y).abs() < 12.0)
        .min_by(|a, b| (a.y - y).abs().total_cmp(&(b.y - y).abs()))
        .copied()
}

/// `y` çevresinde `step` içinde kalan ekran zemini.
fn floor_at(world: &World, x: f32, y: f32, step: f32) -> Option<f32> {
    world
        .surfaces
        .iter()
        .filter(|p| p.id == 0 && valid(p) && x >= p.left && x <= p.right)
        .map(|p| p.y)
        .filter(|sy| (sy - y).abs() <= step)
        .min_by(|a, b| (a - y).abs().total_cmp(&(b - y).abs()))
}

/// `from` hizasındaki veya altındaki ilk ekran zemini.
fn floor_below(world: &World, x: f32, from: f32) -> Option<f32> {
    world
        .surfaces
        .iter()
        .filter(|p| p.id == 0 && valid(p) && x >= p.left && x <= p.right && p.y >= from)
        .map(|p| p.y)
        .min_by(f32::total_cmp)
}

fn window_extent(world: &World, id: isize) -> Option<Support> {
    world
        .surfaces
        .iter()
        .filter(|p| p.id == id && valid(p))
        .fold(None, |acc: Option<Support>, p| {
            Some(match acc {
                None => Support {
                    id,
                    y: p.y,
                    left: p.left,
                    right: p.right,
                },
                Some(e) => Support {
                    left: e.left.min(p.left),
                    right: e.right.max(p.right),
                    ..e
                },
            })
        })
}

fn piece_at(world: &World, id: isize, x: f32) -> Option<Surface> {
    world
        .surfaces
        .iter()
        .find(|p| p.id == id && valid(p) && x >= p.left - 1.0 && x <= p.right + 1.0)
        .copied()
}

/// `from`dan `to`ya inerken ilk karşılaşılan zemin ve hizalanmış iniş x'i.
fn landing(
    world: &World,
    x: f32,
    from: f32,
    to: f32,
    s: f32,
    skip: Option<(isize, f32)>,
) -> Option<(Support, f32)> {
    let crossed = |y: f32| y >= from - 0.5 && y <= to;
    let surface = world
        .surfaces
        .iter()
        .filter_map(|p| {
            if !valid(p) || !crossed(p.y) {
                return None;
            }
            if skip.is_some_and(|(id, y)| p.id == id && (p.y - y).abs() < 2.0) {
                return None;
            }
            let forg = if p.id < 0 { 8.0 * s } else { 0.0 };
            if x < p.left - forg || x > p.right + forg {
                return None;
            }
            let exact = x >= p.left && x <= p.right;
            let lx = if p.id < 0 {
                clamp_inner(x, p.left, p.right, 2.0)
            } else {
                x
            };
            if p.id != 0 && !stands(world, p.id, lx, p.y, s) {
                return None;
            }
            Some((p, lx, !exact))
        })
        .min_by(|a, b| a.0.y.total_cmp(&b.0.y).then_with(|| a.2.cmp(&b.2)));
    // Zemin bildirilmemişse çalışma alanının tabanı zemin sayılır.
    let bottom = world
        .areas
        .iter()
        .filter(|a| x >= a.left && x <= a.right && crossed(a.bottom))
        .map(|a| a.bottom)
        .min_by(f32::total_cmp);
    match (surface, bottom) {
        (Some((p, lx, _)), b) if b.is_none_or(|b| p.y <= b) => {
            if p.id == 0 {
                Some((
                    Support {
                        id: 0,
                        y: p.y,
                        left: p.left,
                        right: p.right,
                    },
                    lx,
                ))
            } else {
                window_extent(world, p.id).map(|sup| (sup, lx))
            }
        }
        (_, Some(b)) => Some((
            Support {
                id: 0,
                y: b,
                left: x,
                right: x,
            },
            x,
        )),
        _ => None,
    }
}

/// Ayakta uyuklama: durur, gözleri kapanır, dalar, irkilip kendine gelir.
fn doze(t: f32) -> usize {
    match t % 7.0 {
        t if t < 2.4 => 0,
        t if t < 2.9 => 1,
        t if t < 5.3 => 2 + ((t - 2.9) / 0.8) as usize % 2,
        t if t < 5.6 => 4,
        t if t < 6.2 => 5,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 30.0;

    fn area(left: f32, top: f32, right: f32, bottom: f32) -> Rect {
        Rect {
            left,
            top,
            right,
            bottom,
        }
    }

    fn surf(id: isize, left: f32, right: f32, y: f32) -> Surface {
        Surface { id, left, right, y }
    }

    fn world() -> World {
        World {
            areas: vec![area(0.0, 0.0, 1920.0, 1040.0)],
            surfaces: vec![surf(0, 0.0, 1920.0, 1040.0)],
            cursor: (100.0, 100.0),
            hour: 14,
            ..World::default()
        }
    }

    fn with_window() -> World {
        let mut w = world();
        w.surfaces.push(surf(7, 600.0, 1200.0, 600.0));
        w
    }

    fn run(b: &mut Brain, w: &World, secs: f32) -> Pose {
        let mut p = b.tick(0.0, w, &[], 1.0);
        for _ in 0..(secs / DT).ceil() as u32 {
            p = b.tick(DT, w, &[], 1.0);
        }
        p
    }

    /// Verilen noktanın altına indirir ve hareketsiz bekletir.
    fn settled(w: &World, x: f32, y: f32) -> Brain {
        let mut b = Brain::new(1, x, y);
        for _ in 0..300 {
            b.tick(DT, w, &[], 1.0);
            if b.grounded() {
                break;
            }
        }
        assert!(b.grounded());
        b.enter(State::Idle, f32::INFINITY);
        b
    }

    #[test]
    fn lands_on_floor_with_recovery_frame() {
        let w = world();
        let mut b = Brain::new(3, 500.0, 200.0);
        let mut recovered = false;
        for _ in 0..60 {
            let p = b.tick(DT, &w, &[], 1.0);
            if p.y == 1040.0 {
                recovered = p.anim == Anim::Jump && p.frame == 4;
                break;
            }
            assert_eq!(p.anim, Anim::Jump);
            assert!(!p.can_talk);
        }
        assert!(recovered);
        assert_eq!(run(&mut b, &w, 0.5).y, 1040.0);
    }

    #[test]
    fn fast_fall_does_not_tunnel() {
        let w = with_window();
        let mut b = Brain::new(3, 900.0, 200.0);
        b.state = State::Air {
            vx: 0.0,
            vy: 1.0e6,
            skip: None,
        };
        for _ in 0..10 {
            b.tick(10.0, &w, &[], 1.0);
        }
        assert_eq!(b.support.map(|s| s.id), Some(7));
        assert_eq!(b.y, 600.0);
    }

    #[test]
    fn follows_moving_window() {
        let mut w = with_window();
        let mut b = settled(&w, 700.0, 500.0);
        w.surfaces[1] = surf(7, 750.0, 1350.0, 520.0);
        let p = b.tick(DT, &w, &[], 1.0);
        assert_eq!((p.x, p.y), (850.0, 520.0));
        assert!(b.grounded());
    }

    #[test]
    fn follows_window_clipped_at_screen_edge() {
        let mut w = world();
        w.surfaces.push(surf(7, 0.0, 500.0, 600.0));
        let mut b = settled(&w, 300.0, 500.0);
        w.surfaces[1] = surf(7, 0.0, 460.0, 590.0);
        let p = b.tick(DT, &w, &[], 1.0);
        assert_eq!((p.x, p.y), (260.0, 590.0));
    }

    #[test]
    fn falls_when_covered_but_not_when_other_part_covered() {
        let mut w = with_window();
        let mut b = settled(&w, 700.0, 500.0);
        w.surfaces[1] = surf(7, 600.0, 900.0, 600.0);
        assert_eq!(b.tick(DT, &w, &[], 1.0).x, 700.0);
        assert!(b.grounded());
        // Bir an örtülünce (ipucu kutusu gibi) düşmez, örtü kalırsa düşer.
        w.surfaces[1] = surf(7, 800.0, 900.0, 600.0);
        run(&mut b, &w, GRACE * 0.6);
        assert!(b.grounded());
        w.surfaces[1] = surf(7, 600.0, 900.0, 600.0);
        run(&mut b, &w, 1.0);
        assert!(b.grounded() && b.y == 600.0);
        w.surfaces[1] = surf(7, 800.0, 900.0, 600.0);
        run(&mut b, &w, GRACE + 0.05);
        assert!(!b.grounded());
        assert_eq!(run(&mut b, &w, 1.0).y, 1040.0);
    }

    #[test]
    fn falls_when_window_closes_or_maximizes() {
        let mut w = with_window();
        let mut b = settled(&w, 700.0, 500.0);
        w.surfaces.pop();
        run(&mut b, &w, GRACE + 0.05);
        assert!(!b.grounded());
        assert_eq!(run(&mut b, &w, 1.0).y, 1040.0);

        let mut w = with_window();
        let mut b = settled(&w, 700.0, 500.0);
        w.surfaces[1] = surf(7, 0.0, 1920.0, 0.0);
        b.tick(DT, &w, &[], 1.0);
        assert!(!b.grounded());
        assert_eq!(run(&mut b, &w, 1.5).y, 1040.0);
    }

    #[test]
    fn jump_reaches_window() {
        let w = with_window();
        let mut b = settled(&w, 500.0, 900.0);
        b.jump_to(&w, 700.0, 600.0, 1.0);
        let p = run(&mut b, &w, 6.0);
        assert_eq!(p.y, 600.0);
        assert!((p.x - 700.0).abs() < 12.0, "{}", p.x);
    }

    #[test]
    fn jump_height_is_limited() {
        let mut w = world();
        // Üstünde duracak yer kalmayan pencere hedef olmaz.
        w.surfaces.push(surf(7, 600.0, 1200.0, 100.0));
        let mut b = settled(&w, 700.0, 900.0);
        assert!(b.jump_targets(&w, 1.0).is_empty());
        w.surfaces[1].y = 800.0;
        assert!(!b.jump_targets(&w, 1.0).is_empty());
    }

    #[test]
    fn grab_and_release() {
        let mut w = world();
        let mut b = settled(&w, 500.0, 900.0);
        w.cursor = (800.0, 300.0);
        let p = b.tick(DT, &w, &[Input::Grab], 1.0);
        assert_eq!((p.x, p.y), (800.0, 470.0));
        w.cursor = (810.0, 1035.0);
        let p = b.tick(DT, &w, &[], 1.0);
        assert_eq!(p.y, 1205.0);

        w.cursor = (800.0, 300.0);
        b.tick(DT, &w, &[], 1.0);
        let throw = Input::Release {
            vx: f32::INFINITY,
            vy: -1.0e9,
        };
        b.tick(DT, &w, &[throw], 1.0);
        b.tick(DT, &w, &[Input::Grab], 1.0);
        let throw = Input::Release {
            vx: 1.0e9,
            vy: -1.0e9,
        };
        let mut bounced = false;
        let mut p = b.tick(DT, &w, &[throw], 1.0);
        for _ in 0..200 {
            let old = p.x;
            p = b.tick(DT, &w, &[], 1.0);
            bounced |= p.x < old;
            assert!(
                p.x >= 0.0 && p.x <= 1920.0 && p.y >= 0.0 && p.y <= 1040.0,
                "{p:?}"
            );
        }
        assert!(bounced);
        assert_eq!(p.y, 1040.0);
    }

    #[test]
    fn release_below_taskbar_lands_on_floor() {
        let mut w = world();
        let mut b = settled(&w, 500.0, 900.0);
        w.cursor = (800.0, 1070.0);
        b.tick(DT, &w, &[Input::Grab], 1.0);
        let p = b.tick(DT, &w, &[Input::Release { vx: 0.0, vy: 0.0 }], 1.0);
        assert_eq!(p.y, 1040.0);
        assert!(b.grounded());
    }

    #[test]
    fn talking_stays_put() {
        let w = world();
        let mut b = settled(&w, 500.0, 900.0);
        b.enter(
            State::Move {
                dir: 1.0,
                run: false,
                turned: false,
                drop: false,
            },
            10.0,
        );
        let start = b.tick(DT, &w, &[Input::TalkStart], 1.0);
        assert_eq!(start.anim, Anim::Talk);
        for _ in 0..600 {
            let p = b.tick(DT, &w, &[], 1.0);
            assert_eq!((p.x, p.anim), (start.x, Anim::Talk));
        }
        let p = b.tick(DT, &w, &[Input::TalkEnd], 1.0);
        assert_eq!(p.anim, Anim::Idle);
    }

    #[test]
    fn talking_from_sleep_stands_up_first() {
        let mut w = world();
        w.hour = 2;
        let mut b = settled(&w, 500.0, 900.0);
        b.sit(true);
        b.sleeping = true;
        let p = run(&mut b, &w, 2.0);
        assert!(p.sleeping && !p.can_talk);
        assert!(p.anim == Anim::Sit && p.frame >= 3);
        let p = b.tick(DT, &w, &[Input::TalkStart], 1.0);
        assert!(!p.sleeping && p.anim == Anim::Sit && p.frame <= 2);
        assert_eq!(run(&mut b, &w, 0.7).anim, Anim::Talk);
    }

    #[test]
    fn click_reacts() {
        let w = world();
        for seed in 1..20 {
            let mut b = settled(&w, 500.0, 900.0);
            b.rng = Rng::new(seed);
            let p = b.tick(DT, &w, &[Input::Click], 1.0);
            assert!(matches!(p.anim, Anim::Wave | Anim::Jump));
        }
    }

    /// `secs` boyunca görülen tepkiler.
    fn reactions(b: &mut Brain, w: &World, first: Input, secs: f32) -> Vec<Reaction> {
        let mut out: Vec<Reaction> = b.tick(DT, w, &[first], 1.0).reaction.into_iter().collect();
        for _ in 0..(secs / DT) as u32 {
            out.extend(b.tick(DT, w, &[], 1.0).reaction);
        }
        out
    }

    #[test]
    fn stroking_pleases_but_does_not_wake() {
        let w = world();
        let mut b = settled(&w, 500.0, 900.0);
        let p = b.tick(DT, &w, &[Input::Stroke], 1.0);
        assert_eq!((p.reaction, p.anim), (Some(Reaction::Love), Anim::Wave));

        let mut b = settled(&w, 500.0, 900.0);
        assert_eq!(b.tick(DT, &w, &[Input::Nap], 1.0).reaction, Some(Reaction::Sleepy));
        assert!(run(&mut b, &w, 60.0).sleeping, "gündüz de uyur");
        let p = b.tick(DT, &w, &[Input::Stroke], 1.0);
        assert!(p.sleeping && p.reaction == Some(Reaction::Love));
        let p = b.tick(DT, &w, &[Input::Click], 1.0);
        assert!(!p.sleeping && p.reaction == Some(Reaction::Woken));
    }

    #[test]
    fn rapid_clicks_make_it_run_away() {
        let w = world();
        let mut b = settled(&w, 900.0, 900.0);
        let mut got = Vec::new();
        for _ in 0..12 {
            got.extend(reactions(&mut b, &w, Input::Click, 0.2));
        }
        assert_eq!(got[0], Reaction::Poke);
        assert!(got.contains(&Reaction::Annoyed), "{got:?}");
        // Kaçarken gelen tık onu durdurmaz.
        let mut b = settled(&w, 900.0, 900.0);
        b.clicks = 3.0;
        let start = b.tick(DT, &w, &[Input::Click], 1.0);
        assert_eq!(start.reaction, Some(Reaction::Annoyed));
        let mut p = start;
        for _ in 0..30 {
            p = b.tick(DT, &w, &[Input::Click], 1.0);
        }
        assert!((p.x - start.x).abs() > 150.0, "{p:?}");
        // Ara sıra tıklamak kızdırmaz.
        let mut b = settled(&w, 900.0, 900.0);
        for _ in 0..12 {
            assert!(!reactions(&mut b, &w, Input::Click, 3.0).contains(&Reaction::Annoyed));
        }
    }

    #[test]
    fn shaking_and_hard_throw_make_it_dizzy() {
        let mut w = world();
        let mut b = settled(&w, 500.0, 900.0);
        w.cursor = (500.0, 400.0);
        b.tick(DT, &w, &[Input::Grab], 1.0);
        let mut dizzy = 0;
        for i in 0..40 {
            w.cursor.0 = if i / 3 % 2 == 0 { 560.0 } else { 440.0 };
            dizzy += u32::from(b.tick(DT, &w, &[], 1.0).reaction == Some(Reaction::Dizzy));
        }
        assert_eq!(dizzy, 1);
        let drop = Input::Release { vx: 0.0, vy: 0.0 };
        assert!(reactions(&mut b, &w, drop, 1.0).contains(&Reaction::Dizzy));
        assert_eq!(b.state, State::Dizzy);

        // Yavaşça bırakmak sersemletmez, yere çarpmak sersemletir.
        for (vy, want) in [(0.0, false), (2200.0, true)] {
            let mut b = settled(&w, 500.0, 900.0);
            w.cursor = (500.0, 600.0);
            b.tick(DT, &w, &[Input::Grab], 1.0);
            let got = reactions(&mut b, &w, Input::Release { vx: 0.0, vy }, 1.0);
            assert_eq!(got.contains(&Reaction::Dizzy), want);
        }
    }

    #[test]
    fn fast_cursor_startles_once() {
        let mut w = world();
        w.cursor = (100.0, 940.0);
        let mut b = settled(&w, 500.0, 900.0);
        run(&mut b, &w, 0.1);
        b.startle_wait = 0.0;
        b.state = State::Idle;
        w.cursor = (900.0, 940.0);
        assert_eq!(b.tick(DT, &w, &[], 1.0).reaction, Some(Reaction::Startled));
        run(&mut b, &w, 2.0);
        w.cursor = (100.0, 940.0);
        assert_ne!(b.tick(DT, &w, &[], 1.0).reaction, Some(Reaction::Startled));
    }

    #[test]
    fn comes_down_from_window_when_called() {
        let mut w = with_window();
        w.cursor = (200.0, 900.0);
        let mut b = settled(&w, 900.0, 500.0);
        let got = reactions(&mut b, &w, Input::Come, 20.0);
        assert!(got.contains(&Reaction::Hello), "{got:?}");
        assert_eq!(b.come, 0.0);
    }

    #[test]
    fn a_new_character_does_not_finish_the_old_dance() {
        let w = world();
        let mut b = settled(&w, 900.0, 900.0);
        b.set_nature(Nature::Cheerful);
        b.dances = true;
        b.tick(DT, &w, &[Input::Show(Trick::Dance)], 1.0);
        assert_eq!(run(&mut b, &w, 2.0).act, Act::Dance);
        b.set_nature(Nature::Stern);
        b.dances = false;
        let p = b.tick(DT, &w, &[], 1.0);
        assert!(p.can_talk && p.act == Act::Stand, "{p:?}");
        assert_eq!(b.tick(DT, &w, &[Input::TalkStart], 1.0).anim, Anim::Talk);
    }

    #[test]
    fn comes_down_after_being_woken_on_a_window() {
        let mut w = world();
        w.areas = vec![Rect { left: 0.0, top: 0.0, right: 1280.0, bottom: 800.0 }];
        w.surfaces = vec![surf(0, 0.0, 1280.0, 800.0), surf(7, 300.0, 786.0, 380.0)];
        for n in [Nature::Curious, Nature::Cheerful, Nature::Drowsy, Nature::Stern] {
            for s in [0.5, 0.7, 1.0] {
                let mut b = settled(&w, 640.0, 300.0);
                b.set_nature(n);
                b.rise = way_of(n);
                b.dances = n == Nature::Cheerful;
                w.cursor = (1200.0, 780.0);
                b.tick(DT, &w, &[Input::Nap], s);
                (0..(3.0 / DT) as u32).for_each(|_| _ = b.tick(DT, &w, &[], s));
                b.tick(DT, &w, &[Input::Nap], s);
                (0..(1.0 / DT) as u32).for_each(|_| _ = b.tick(DT, &w, &[], s));
                b.tick(DT, &w, &[Input::Come], s);
                let from = b.x;
                let mut far = 0.0f32;
                for _ in 0..(10.0 / DT) as u32 {
                    b.tick(DT, &w, &[], s);
                    far = far.max((b.x - from).abs());
                }
                assert!(far > 200.0, "{n:?} {s}: {far} {:?}", b.state);
            }
        }
    }

    fn with_icon() -> World {
        let mut w = world();
        w.icons.push(crate::types::IconSpot { id: -5, left: 20.0, right: 96.0, y: 300.0, folder: true });
        w.surfaces.push(surf(-5, 20.0, 96.0, 300.0));
        w.cursor = (1500.0, 100.0);
        w
    }

    /// `secs` boyunca gelen olaylar.
    fn events(b: &mut Brain, w: &World, first: Input, secs: f32) -> Vec<Event> {
        let mut out: Vec<Event> = b.tick(DT, w, &[first], 1.0).event.into_iter().collect();
        for _ in 0..(secs / DT) as u32 {
            out.extend(b.tick(DT, w, &[], 1.0).event);
        }
        out
    }

    /// İlk olaya kadar oynatır.
    fn first_event(b: &mut Brain, w: &World, input: Input) -> Option<Event> {
        let first = b.tick(DT, w, &[input], 1.0).event;
        first.or_else(|| (0..(14.0 / DT) as u32).find_map(|_| b.tick(DT, w, &[], 1.0).event))
    }

    #[test]
    fn walks_to_a_distant_icon_and_does_its_errand() {
        let w = with_icon();
        for (errand, want) in [
            (Errand::Look, Event::Look(-5)),
            (Errand::Carry, Event::PickUp(-5)),
            (Errand::Enter, Event::Entered(-5)),
        ] {
            let mut b = settled(&w, 1500.0, 900.0);
            let got = events(&mut b, &w, Input::Errand(-5, errand), 14.0);
            assert_eq!(got.first(), Some(&want), "{:?}", (b.x, b.y, b.state));
        }
    }

    #[test]
    fn carried_icon_is_always_put_down() {
        let mut w = with_icon();
        let mut b = settled(&w, 200.0, 900.0);
        assert_eq!((first_event(&mut b, &w, Input::Errand(-5, Errand::Carry)), b.holding()), (Some(Event::PickUp(-5)), Some(-5)));
        // Elindeyken simge artık üstünde durulacak yer değildir.
        w.surfaces.pop();
        assert_eq!(events(&mut b, &w, Input::TalkEnd, 20.0).first(), Some(&Event::Toss(-5)));
        assert_eq!(b.holding(), None);

        b.holding = Some(-5);
        let p = b.tick(DT, &w, &[Input::Grab], 1.0);
        assert_eq!(p.event, Some(Event::Toss(-5)));
    }

    #[test]
    fn stern_one_trains_and_keeps_its_poise() {
        let mut w = with_icon();
        (w.can_carry, w.music) = (true, true);
        let (mut trained, mut lunges) = (0, 0);
        for seed in 1..5 {
            let mut b = Brain::new(seed, 900.0, 900.0);
            b.stern = true;
            for _ in 0..12_000 {
                let p = b.tick(0.1, &w, &[], 1.0);
                assert_ne!(p.act, Act::Dance);
                assert!(!matches!(p.event, Some(Event::PickUp(_))));
                assert!(!matches!(p.reaction, Some(Reaction::Startled | Reaction::Music)));
                trained += usize::from(p.reaction == Some(Reaction::Trained));
                lunges += usize::from(matches!(p.act, Act::Lunge(_)));
            }
        }
        assert!(trained > 4 && lunges > trained, "{trained} {lunges}");
    }

    #[test]
    fn tricks_start_on_request() {
        let w = with_icon();
        for (t, r, act) in [
            (Trick::Dance, Reaction::Dance, Some(Act::Dance)),
            (Trick::Drill, Reaction::Drill, None),
            (Trick::Doll, Reaction::Doll, None),
        ] {
            let mut b = Brain::new(4, 900.0, 900.0);
            for _ in 0..200 {
                b.tick(DT, &w, &[], 1.0);
            }
            let mut input = vec![Input::Show(t)];
            let (mut said, mut acted) = (0, false);
            for _ in 0..600 {
                let p = b.tick(DT, &w, &std::mem::take(&mut input), 1.0);
                said += usize::from(p.reaction == Some(r));
                acted |= act.is_none_or(|a| p.act == a);
            }
            assert!(said == 1 && acted, "{t:?} {said} {acted}");
        }
    }

    #[test]
    fn graceful_one_sits_through_tea() {
        let w = with_icon();
        let mut b = Brain::new(6, 900.0, 900.0);
        b.set_nature(Nature::Graceful);
        b.focusing = true;
        for _ in 0..600 {
            b.tick(0.05, &w, &[], 1.0);
        }
        let seated = (0..2000).filter(|_| b.tick(0.05, &w, &[], 1.0).anim == Anim::Sit).count();
        assert!(seated > 1700, "{seated}");
    }

    #[test]
    fn dozing_on_foot_takes_its_time() {
        let frames: Vec<usize> = (0..700).map(|i| doze(i as f32 * 0.01)).collect();
        assert!(frames.iter().all(|f| *f < Anim::Idle.frames()));
        let mut order = frames.clone();
        order.dedup();
        assert_eq!(order, [0, 1, 2, 3, 2, 4, 5, 0]);
        let shut = frames.iter().filter(|f| matches!(f, 2 | 3)).count();
        assert!((200..300).contains(&shut), "{shut}");
    }

    #[test]
    fn drowsy_one_naps_by_day_and_wakes_again() {
        let w = with_icon();
        let mut b = Brain::new(8, 900.0, 900.0);
        b.set_nature(Nature::Drowsy);
        let (mut asleep, mut woke, mut before) = (0, 0, false);
        for _ in 0..40_000 {
            let now = b.tick(0.05, &w, &[], 1.0).sleeping;
            asleep += i32::from(now);
            woke += i32::from(before && !now);
            before = now;
        }
        assert!(woke >= 2 && (400..28_000).contains(&asleep), "{asleep} {woke}");
    }

    #[test]
    fn focusing_one_stays_put() {
        let w = with_icon();
        let mut b = Brain::new(3, 900.0, 900.0);
        b.stern = true;
        for _ in 0..300 {
            b.tick(DT, &w, &[], 1.0);
        }
        b.focusing = true;
        // Elindeki işi bitirmesine izin verilir.
        for _ in 0..600 {
            b.tick(0.05, &w, &[], 1.0);
        }
        let x = b.tick(0.05, &w, &[], 1.0).x;
        for _ in 0..4000 {
            assert!((b.tick(0.05, &w, &[], 1.0).x - x).abs() < 1.0);
        }
    }

    #[test]
    fn curious_one_explores_on_its_own() {
        let mut w = with_icon();
        w.can_carry = true;
        let count = |curious: bool| {
            let (mut look, mut rest) = (0, 0);
            for seed in 1..7 {
                let mut b = Brain::new(seed, 900.0, 900.0);
                b.curious = curious;
                for _ in 0..18_000 {
                    match b.tick(0.1, &w, &[], 1.0).event {
                        Some(Event::Look(_)) => look += 1,
                        Some(_) => rest += 1,
                        None => {}
                    }
                }
            }
            (look, rest)
        };
        let (calm, nosy) = (count(false), count(true));
        assert_eq!(calm.1, 0);
        assert!(nosy.0 > calm.0 * 2 && nosy.1 > 0, "{calm:?} {nosy:?}");
        // İzin yoksa simge taşımaz.
        w.can_carry = false;
        let mut b = Brain::new(3, 900.0, 900.0);
        (b.curious, b.carry_wait) = (true, 0.0);
        for _ in 0..18_000 {
            assert!(!matches!(b.tick(0.1, &w, &[], 1.0).event, Some(Event::PickUp(_))));
        }
    }

    #[test]
    fn climbs_a_rope_to_high_places() {
        let mut w = world();
        w.cursor = (1500.0, 100.0);
        w.icons.push(crate::types::IconSpot { id: -8, left: 22.0, right: 72.0, y: 250.0, folder: true });
        w.surfaces.push(surf(-8, 22.0, 72.0, 250.0));
        let mut b = settled(&w, 200.0, 1000.0);
        b.tick(DT, &w, &[Input::Errand(-8, Errand::Enter)], 1.0);
        let (mut climbed, mut last_y) = (0, 1040.0);
        for _ in 0..(14.0 / DT) as u32 {
            let p = b.tick(DT, &w, &[], 1.0);
            if let Act::Climb(_) = p.act {
                climbed += 1;
                // İpte hep yukarı gider ve ip elinin hizasındadır.
                assert!(p.y <= last_y + 0.1);
                let r = p.rope.unwrap();
                assert!(((r.x - p.x).abs() - HAND).abs() < 1.0 && r.top == 250.0, "{p:?}");
            }
            last_y = p.y;
            if let Some(Event::Entered(id)) = p.event {
                assert!(id == -8 && climbed > 40, "{climbed}");
                assert!(b.rope.is_none());
                return;
            }
        }
        panic!("klasöre giremedi: {:?}", b.state);
    }

    #[test]
    fn slides_down_a_rope_and_falls_if_the_window_goes() {
        let mut w = with_window();
        let mut b = settled(&w, 700.0, 500.0);
        b.jump_to(&w, 300.0, 1040.0, 1.0);
        assert!(matches!(b.state, State::Slide { .. }));
        let p = run(&mut b, &w, 3.0);
        assert!(p.y == 1040.0 && p.rope.is_none(), "{p:?}");

        // Tırmanırken pencere kapanırsa düşer.
        b.jump_to(&w, 700.0, 600.0, 1.0);
        for _ in 0..(8.0 / DT) as u32 {
            let p = b.tick(DT, &w, &[], 1.0);
            if matches!(p.act, Act::Climb(_)) && p.y < 900.0 {
                break;
            }
        }
        assert!(matches!(b.state, State::Climb { .. }));
        w.surfaces.pop();
        b.tick(DT, &w, &[], 1.0);
        assert!(matches!(b.state, State::Air { .. }));
        assert_eq!(run(&mut b, &w, 2.0).y, 1040.0);
    }

    #[test]
    fn leaves_folder_with_a_jump() {
        let w = with_icon();
        let mut b = settled(&w, 900.0, 900.0);
        b.leave_folder(-5, 58.0, 300.0);
        assert!(b.tick(DT, &w, &[], 1.0).folder.is_some_and(|f| f.leaving));
        let got = reactions(&mut b, &w, Input::TalkEnd, 5.0);
        assert!(got.contains(&Reaction::Back) && b.grounded(), "{got:?}");
    }

    #[test]
    fn dances_only_to_music() {
        let mut w = world();
        let mut b = settled(&w, 900.0, 900.0);
        let danced = |b: &mut Brain, w: &World| {
            (0..1200).filter(|_| b.tick(DT, w, &[], 1.0).act == Act::Dance).count()
        };
        b.idle(0.1, 0.2);
        assert_eq!(danced(&mut b, &w), 0);
        w.music = true;
        assert!(danced(&mut b, &w) > 150);
        w.music = false;
        b.tick(DT, &w, &[], 1.0);
        assert_eq!(danced(&mut b, &w), 0);
    }

    #[test]
    fn plays_with_the_ball_until_time_is_up() {
        let mut w = world();
        let mut b = settled(&w, 300.0, 900.0);
        let mut ball = crate::toys::Ball::new(900.0, 500.0, 22.0);
        w.ball = Some((ball.x, ball.y));
        let mut kicks = 0;
        let mut over = None;
        let mut input = Some(Input::Ball);
        for _ in 0..(60.0 / DT) as u32 {
            let p = b.tick(DT, &w, input.take().as_slice(), 1.0);
            if let Some(Event::Kick { vx, vy }) = p.event {
                kicks += 1;
                ball.throw(vx, vy);
            }
            if let Some(Reaction::BallOver(n)) = p.reaction {
                over = Some(n);
                break;
            }
            ball.step(DT, &w);
            w.ball = Some((ball.x, ball.y));
        }
        assert!(kicks >= 8 && over == Some(kicks), "{kicks} {over:?}");
    }

    #[test]
    fn hide_and_seek_hides_moves_and_can_be_found() {
        let w = with_window();
        let mut b = settled(&w, 300.0, 900.0);
        let mut places = std::collections::BTreeSet::new();
        let (mut peeked, mut got) = (false, Vec::new());
        got.extend(b.tick(DT, &w, &[Input::Seek], 1.0).reaction);
        for _ in 0..(70.0 / DT) as u32 {
            let p = b.tick(DT, &w, &[], 1.0);
            got.extend(p.reaction);
            if p.sink > 0.99 {
                places.insert(p.x as i32);
            }
            peeked |= (0.3..0.6).contains(&p.sink) && b.state == State::Peek;
        }
        assert!(places.len() > 8 && peeked, "{places:?}");
        assert!(got.starts_with(&[Reaction::SeekStart, Reaction::Unseen]), "{got:?}");

        b.tick(DT, &w, &[Input::Seek], 1.0);
        for _ in 0..600 {
            b.tick(DT, &w, &[], 1.0);
            if b.state == State::Peek {
                break;
            }
        }
        let p = b.tick(DT, &w, &[Input::Click], 1.0);
        assert!(matches!(p.reaction, Some(Reaction::Seen(_))) && p.sink == 0.0, "{p:?}");
    }

    #[test]
    fn carries_toward_the_target_then_tosses() {
        let w = with_icon();
        let mut b = settled(&w, 200.0, 900.0);
        assert_eq!(first_event(&mut b, &w, Input::Errand(-5, Errand::Carry)), Some(Event::PickUp(-5)));
        b.tick(DT, &w, &[Input::CarryTo(1500.0)], 1.0);
        for _ in 0..(12.0 / DT) as u32 {
            let p = b.tick(DT, &w, &[], 1.0);
            if p.event == Some(Event::Toss(-5)) {
                assert!((p.x - 1500.0).abs() < 300.0 && matches!(p.act, Act::Toss(_)), "{p:?}");
                return;
            }
        }
        panic!("fırlatmadı");
    }

    #[test]
    fn held_character_keeps_moving() {
        let mut w = world();
        let mut b = settled(&w, 500.0, 900.0);
        b.tick(DT, &w, &[Input::Grab], 1.0);
        let mut still = std::collections::HashSet::new();
        for _ in 0..120 {
            let p = b.tick(DT, &w, &[], 1.0);
            still.insert((p.anim, p.frame));
        }
        assert!(still.len() > 10, "{still:?}");
        // Sağa çekilirken ayaklar solda kalır.
        for _ in 0..10 {
            w.cursor.0 += 40.0;
            b.tick(DT, &w, &[], 1.0);
        }
        assert!(b.pose().tilt < -0.15, "{}", b.pose().tilt);
    }

    #[test]
    fn appears_small_then_grows() {
        let w = world();
        let mut b = settled(&w, 500.0, 900.0);
        b.appear_at(700.0, 400.0);
        assert!(b.tick(DT, &w, &[], 1.0).size < 0.3);
        assert_eq!(run(&mut b, &w, 1.0).size, 1.0);
    }

    #[test]
    fn game_counts_catches_and_ends() {
        let mut w = world();
        let mut b = settled(&w, 900.0, 900.0);
        let mut got = vec![b.tick(DT, &w, &[Input::Game], 1.0).reaction];
        for i in 0..(35.0 / DT) as u32 {
            w.cursor.0 = if i / 240 % 2 == 0 { 300.0 } else { 1500.0 };
            got.push(b.tick(DT, &w, &[], 1.0).reaction);
        }
        let caught = got.iter().filter(|r| **r == Some(Reaction::Caught)).count() as u32;
        assert!(got[0] == Some(Reaction::GameStart) && caught >= 2, "{caught}");
        assert!(got.contains(&Some(Reaction::GameOver(caught))));
        // Hareketsiz imleç tek kez yakalanır.
        w.cursor.0 = 300.0;
        let mut b = settled(&w, 900.0, 900.0);
        let got = reactions(&mut b, &w, Input::Game, 35.0);
        assert!(got.contains(&Reaction::GameOver(1)), "{got:?}");
    }

    #[test]
    fn catches_cursor_and_waves() {
        let mut w = world();
        w.cursor = (900.0, 300.0);
        let mut b = settled(&w, 500.0, 900.0);
        b.enter(State::Chase { dir: 1.0 }, 8.0);
        for _ in 0..90 {
            let p = b.tick(DT, &w, &[], 1.0);
            if p.anim == Anim::Wave {
                assert!((p.x - 900.0).abs() <= 50.0);
                return;
            }
            assert_eq!(p.anim, Anim::RunRight);
        }
        panic!("imlece yetişemedi");
    }

    #[test]
    fn crosses_monitors_and_turns_at_true_end() {
        let mut w = world();
        w.areas.push(area(1920.0, 0.0, 3840.0, 1040.0));
        w.surfaces.push(surf(0, 1920.0, 3840.0, 1040.0));
        let mut b = settled(&w, 1800.0, 900.0);
        b.enter(
            State::Move {
                dir: 1.0,
                run: true,
                turned: false,
                drop: false,
            },
            1000.0,
        );
        let mut p = run(&mut b, &w, 2.0);
        assert!(p.x > 1960.0 && p.y == 1040.0);
        for _ in 0..600 {
            p = b.tick(DT, &w, &[], 1.0);
            assert!(p.x <= 3840.0 - BODY + 0.1);
            if p.anim == Anim::RunLeft {
                return;
            }
        }
        panic!("uçta dönmedi: {p:?}");
    }

    #[test]
    fn steps_down_to_lower_monitor_but_not_up() {
        let mut w = world();
        w.areas.push(area(1920.0, 0.0, 3840.0, 1300.0));
        w.surfaces.push(surf(0, 1920.0, 3840.0, 1300.0));
        let mut b = settled(&w, 1800.0, 900.0);
        b.enter(
            State::Move {
                dir: 1.0,
                run: true,
                turned: false,
                drop: false,
            },
            1000.0,
        );
        let mut p = b.tick(DT, &w, &[], 1.0);
        for _ in 0..90 {
            p = b.tick(DT, &w, &[], 1.0);
        }
        assert_eq!(p.y, 1300.0);
        b.enter(
            State::Move {
                dir: -1.0,
                run: true,
                turned: false,
                drop: false,
            },
            1000.0,
        );
        for _ in 0..600 {
            p = b.tick(DT, &w, &[], 1.0);
            assert!(p.x >= 1920.0, "{p:?}");
        }
    }

    #[test]
    fn missing_floor_and_offscreen_are_recovered() {
        let mut w = world();
        w.surfaces.clear();
        let mut b = Brain::new(5, -5000.0, 9000.0);
        let p = run(&mut b, &w, 3.0);
        assert!(on_screen(&w, p.x, p.y));
        assert_eq!(p.y, 1040.0);
    }

    #[test]
    fn bad_numbers_do_not_spread() {
        let mut w = world();
        w.cursor = (f32::NAN, f32::NAN);
        w.surfaces.push(surf(9, f32::NAN, f32::NAN, f32::NAN));
        let mut b = Brain::new(0, f32::NAN, f32::INFINITY);
        for dt in [f32::NAN, f32::INFINITY, -1.0, 0.0, 1.0e9, DT] {
            let p = b.tick(dt, &w, &[Input::Grab], f32::NAN);
            assert!(p.x.is_finite() && p.y.is_finite());
            let p = b.tick(
                dt,
                &w,
                &[Input::Release {
                    vx: f32::NAN,
                    vy: f32::NAN,
                }],
                0.0,
            );
            assert!(p.x.is_finite() && p.y.is_finite());
        }
    }

    #[test]
    fn mostly_calm_by_day_and_sleeps_at_night() {
        let mut w = with_window();
        w.surfaces.push(surf(8, 100.0, 500.0, 800.0));
        for hour in [14, 3] {
            w.hour = hour;
            let (mut moving, mut asleep, mut total) = (0u32, 0u32, 0u32);
            let mut seen = std::collections::HashSet::new();
            for seed in 1..9 {
                let mut b = Brain::new(seed, 900.0, 900.0);
                for i in 0..40_000u32 {
                    w.cursor = ((i / 300 * 137 % 1900) as f32, 500.0);
                    let p = b.tick(0.1, &w, &[], 1.0);
                    total += 1;
                    seen.insert(p.anim);
                    asleep += p.sleeping as u32;
                    moving += matches!(p.anim, Anim::RunLeft | Anim::RunRight | Anim::Jump) as u32;
                }
            }
            let ratio = |n: u32| n as f32 / total as f32;
            assert!(ratio(moving) < 0.25, "hareket {}", ratio(moving));
            if hour == 3 {
                assert!(ratio(asleep) > 0.6, "uyku {}", ratio(asleep));
            } else {
                assert_eq!(asleep, 0);
                // Konuşma girdisi olmadığı için Talk dışındaki her şey görülür.
                assert_eq!(seen.len(), 10, "{seen:?}");
            }
        }
    }

    #[test]
    fn random_simulation_stays_on_screen() {
        let areas = vec![
            area(0.0, 0.0, 1920.0, 1040.0),
            area(1920.0, 200.0, 3200.0, 1224.0),
            area(-1280.0, -100.0, 0.0, 620.0),
        ];
        for seed in 1..25u64 {
            let mut r = Rng::new(seed * 7919);
            let scale = [0.5, 1.0, 1.5, 2.0][(seed % 4) as usize];
            let mut w = World {
                areas: areas.clone(),
                surfaces: Vec::new(),
                cursor: (100.0, 100.0),
                hour: (seed % 24) as u8,
                can_carry: true,
                music: seed % 3 == 0,
                ball: (seed % 4 == 1).then_some((900.0, 1000.0)),
                ..World::default()
            };
            let floors: Vec<Surface> = areas
                .iter()
                .map(|a| surf(0, a.left, a.right, a.bottom))
                .collect();
            let mut windows: Vec<Surface> = Vec::new();
            let mut b = Brain::new(seed, r.range(-3000.0, 5000.0), r.range(-2000.0, 3000.0));
            b.set_nature(NATURES[seed as usize % NATURES.len()]);
            b.rise = way_of(NATURES[seed as usize / 2 % NATURES.len()]);
            b.focusing = seed % 7 == 0;
            (b.carry_wait, b.enter_wait) = (0.0, 0.0);
            for _ in 0..20_000 {
                if r.chance(0.01) {
                    if windows.len() > 4 || (r.chance(0.3) && !windows.is_empty()) {
                        windows.remove(r.next() as usize % windows.len());
                    } else {
                        let left = r.range(-1400.0, 3000.0);
                        let id = 1 + (r.next() % 1000) as isize;
                        windows.push(surf(
                            id,
                            left,
                            left + r.range(10.0, 900.0),
                            r.range(-50.0, 1200.0),
                        ));
                    }
                }
                if r.chance(0.02) && !windows.is_empty() {
                    let i = r.next() as usize % windows.len();
                    let (dx, dy) = (r.range(-300.0, 300.0), r.range(-200.0, 200.0));
                    windows[i].left += dx;
                    windows[i].right += dx;
                    windows[i].y += dy;
                }
                if r.chance(0.01) {
                    let a = areas[r.next() as usize % areas.len()];
                    w.cursor = (r.range(a.left, a.right), r.range(a.top, a.bottom));
                }
                w.surfaces.clone_from(&floors);
                w.surfaces.extend_from_slice(&windows);
                if r.chance(0.01) {
                    let id = -1 - (r.next() % 5) as isize;
                    w.icons.retain(|i| i.id != id);
                    let left = r.range(0.0, 3000.0);
                    let y = r.range(150.0, 1000.0);
                    w.icons.push(crate::types::IconSpot { id, left, right: left + 76.0, y, folder: id < -2 });
                }
                let held = b.holding();
                w.surfaces.extend(
                    w.icons
                        .iter()
                        .filter(|i| Some(i.id) != held)
                        .map(|i| surf(i.id, i.left, i.right, i.y)),
                );

                let input = match r.next() % 400 {
                    0 => Some(Input::Grab),
                    1..=4 => Some(Input::Release {
                        vx: r.range(-9000.0, 9000.0),
                        vy: r.range(-9000.0, 9000.0),
                    }),
                    5 => Some(Input::Click),
                    6 => Some(Input::TalkStart),
                    7 | 8 => Some(Input::TalkEnd),
                    9 => Some(Input::Stroke),
                    10 => Some(Input::Come),
                    11 => Some(Input::Game),
                    12 => Some(Input::Nap),
                    13 => Some(Input::React(Reaction::Treat)),
                    14 => Some(Input::React(Reaction::Curious)),
                    15 => Some(Input::Errand(-1 - (r.next() % 5) as isize, Errand::Look)),
                    16 => Some(Input::Errand(-1 - (r.next() % 5) as isize, Errand::Carry)),
                    17 => Some(Input::Errand(-1 - (r.next() % 5) as isize, Errand::Enter)),
                    18 => Some(Input::DropInto(-3)),
                    19 => Some(Input::Ball),
                    20 | 21 => Some(Input::Seek),
                    22 => Some(Input::CarryTo(r.range(-500.0, 4000.0))),
                    23 => Some(Input::Show(Trick::Dance)),
                    24 => Some(Input::Show(Trick::Drill)),
                    25 => Some(Input::Show(Trick::Doll)),
                    _ => None,
                };
                let dt = if r.chance(0.005) {
                    r.range(1.0, 100.0)
                } else {
                    r.range(0.001, 0.1)
                };
                let p = b.tick(dt, &w, input.as_slice(), scale);

                assert!(p.x.is_finite() && p.y.is_finite(), "{p:?}");
                assert!(p.frame < p.anim.frames(), "{p:?}");
                assert!((0.0..=1.0).contains(&p.size) && p.tilt.abs() < 0.7, "{p:?}");
                assert!((0.0..=1.0).contains(&p.sink), "{p:?}");
                if let Some(r) = p.rope {
                    assert!(r.top.is_finite() && r.bottom.is_finite() && (0.0..=1.0).contains(&r.reach), "{p:?}");
                }
                if b.state != State::Held {
                    assert!(on_screen(&w, p.x, p.y), "tohum {seed}: {p:?} {:?}", b.state);
                }
                if p.can_talk {
                    assert!(b.grounded() && !p.sleeping);
                }
            }
        }
    }

    /// Gerçek ölçülerde kalabalık masaüstü: soldan sütun sütun dizili simgeler ve iki pencere.
    fn crowded(columns: usize, windows: bool) -> World {
        let mut w = world();
        w.areas = vec![area(0.0, 0.0, 1920.0, 1032.0)];
        w.surfaces = vec![surf(0, 0.0, 1920.0, 1032.0)];
        w.can_carry = true;
        if windows {
            w.surfaces.push(surf(7, 900.0, 1500.0, 420.0));
            w.surfaces.push(surf(8, 620.0, 1100.0, 700.0));
        }
        for c in 0..columns {
            for r in 0..8 {
                let (x, y) = (17.0 + c as f32 * 95.0, 2.0 + r as f32 * 122.0);
                let id = -(1 + (c * 8 + r) as isize);
                let spot = crate::types::IconSpot { id, left: x + 3.0, right: x + 57.0, y: y + 11.0, folder: r % 3 == 0 };
                w.surfaces.push(surf(id, spot.left, spot.right, spot.y));
                w.icons.push(spot);
            }
        }
        w
    }

    /// Testlerde her çıkış biçimi denensin.
    fn way_of(n: Nature) -> Rise {
        match n {
            Nature::Stern => Rise::Glide,
            Nature::Cheerful => Rise::Steps,
            Nature::Drowsy => Rise::Cloud,
            _ => Rise::Rope,
        }
    }

    const NATURES: [Nature; 6] =
        [Nature::Plain, Nature::Curious, Nature::Stern, Nature::Graceful, Nature::Cheerful, Nature::Drowsy];

    /// Yüksekteki simgeye herkes kendi biçiminde, sıçramadan (kesintisiz) çıkar.
    #[test]
    fn everyone_goes_up_in_their_own_way() {
        for s in [0.69_f32, 0.94, 1.25] {
            let w = crowded(5, false);
            for n in [Nature::Curious, Nature::Stern, Nature::Cheerful, Nature::Drowsy] {
                // Üçüncü sütunun dördüncü sırası.
                let spot = w.icons[2 * 8 + 3];
                let mut b = settled(&w, 700.0, 900.0);
                b.set_nature(n);
                b.rise = way_of(n);
                b.tick(DT, &w, &[Input::Errand(spot.id, Errand::Look)], s);
                let (mut rides, mut old, mut there) = (0, (b.x, b.y), false);
                for _ in 0..(30.0 / DT) as u32 {
                    let p = b.tick(DT, &w, &[], s);
                    let step = (p.x - old.0).hypot(p.y - old.1);
                    old = (p.x, p.y);
                    assert!(step < 34.0 * s, "{n:?} {s}: {step} piksellik kopma, {:?}", b.state);
                    match p.act {
                        Act::Ride(r, k) => {
                            assert!(r == way_of(n) && (0.0..=1.0).contains(&k) && p.ride.is_some() && p.rope.is_none());
                            rides += 1;
                        }
                        Act::Climb(_) => {
                            assert_eq!(way_of(n), Rise::Rope);
                            rides += 1;
                        }
                        _ => {}
                    }
                    if p.event == Some(Event::Look(spot.id)) {
                        there = true;
                        break;
                    }
                }
                assert!(there && rides > 40, "{n:?} {s}: {rides} {:?}", b.state);
                assert!((b.y - spot.y).abs() < 1.0 && b.x > spot.left && b.x < spot.right);
            }
        }
    }

    /// Süzülürken hız birden değişmez, ekranın üstünden taşmaz, hedefe üstten konar.
    #[test]
    fn gliding_is_smooth() {
        let w = crowded(5, true);
        for (x, y, id) in [(1300.0, 1032.0, 2), (700.0, 1032.0, 3)] {
            let spot = w.icons[8 * 4 + id];
            let mut b = settled(&w, x, y - 10.0);
            b.set_nature(Nature::Stern);
            b.rise = Rise::Glide;
            b.jump_to(&w, (spot.left + spot.right) * 0.5, spot.y, 1.0);
            assert!(matches!(b.state, State::Ride { .. }));
            let (mut old, mut v, mut above) = ((b.x, b.y), (0.0, 0.0), false);
            while matches!(b.state, State::Ride { .. }) {
                let p = b.tick(DT, &w, &[], 1.0);
                if !matches!(b.state, State::Ride { .. }) {
                    break;
                }
                let now = ((p.x - old.0) / DT, (p.y - old.1) / DT);
                assert!((now.0 - v.0).hypot(now.1 - v.1) < 130.0, "ani hız değişimi {v:?} {now:?}");
                (old, v) = ((p.x, p.y), now);
                above |= p.y < spot.y - 4.0;
                assert!(on_screen(&w, p.x, p.y));
            }
            assert!(above && v.0.hypot(v.1) < 260.0, "konarken hızı {v:?}");
            assert_eq!(b.y, spot.y);
        }
    }

    #[test]
    fn riding_stops_when_grabbed_or_the_target_goes() {
        for n in [Nature::Stern, Nature::Cheerful, Nature::Drowsy] {
            let mut w = with_window();
            let mut b = settled(&w, 640.0, 1000.0);
            b.set_nature(n);
            b.rise = way_of(n);
            b.jump_to(&w, 700.0, 600.0, 1.0);
            run(&mut b, &w, 0.9);
            assert!(matches!(b.state, State::Ride { .. }) && b.y < 1040.0, "{n:?}");
            // Pencere taşınırsa izler.
            w.surfaces[1] = surf(7, 640.0, 1240.0, 560.0);
            for _ in 0..(12.0 / DT) as u32 {
                b.tick(DT, &w, &[], 1.0);
                if !matches!(b.state, State::Ride { .. }) {
                    break;
                }
            }
            assert_eq!(b.y, 560.0, "{n:?} {:?}", b.state);

            let mut b = settled(&w, 640.0, 1000.0);
            b.set_nature(n);
            b.rise = way_of(n);
            b.jump_to(&w, 700.0, 560.0, 1.0);
            run(&mut b, &w, 0.9);
            b.tick(DT, &w, &[Input::Grab], 1.0);
            assert_eq!(b.state, State::Held);
            b.tick(DT, &w, &[Input::Release { vx: 0.0, vy: 0.0 }], 1.0);
            b.jump_to(&w, 700.0, 560.0, 1.0);
            w.surfaces.pop();
            run(&mut b, &w, 3.0);
            assert_eq!(b.y, 1040.0);
        }
    }

    /// Ekranın en üstündeki simgede yer yoktur: orayı seçmez, ama istenirse klasöre altından girer.
    #[test]
    fn top_row_is_not_chosen_but_folders_there_can_be_entered() {
        let w = crowded(3, false);
        let top = w.icons[0];
        assert!(top.folder && !fits(&w, &top, 1.0) && fits(&w, &w.icons[2], 1.0));
        for n in NATURES {
            let mut b = settled(&w, 600.0, 1000.0);
            b.set_nature(n);
            b.rise = way_of(n);
            b.tick(DT, &w, &[Input::Errand(top.id, Errand::Look)], 1.0);
            run(&mut b, &w, 1.0);
            assert!(b.goal.is_none(), "{n:?}");

            let mut b = settled(&w, 600.0, 1000.0);
            b.set_nature(n);
            b.rise = way_of(n);
            b.tick(DT, &w, &[Input::Errand(top.id, Errand::Enter)], 1.0);
            let inside = (0..(30.0 / DT) as u32).any(|_| b.tick(DT, &w, &[], 1.0).event == Some(Event::Entered(top.id)));
            assert!(inside, "{n:?} {:?}", b.state);
        }
    }

    /// Bırakıldığı simgenin üstünde durur (en üst sıra dışında).
    #[test]
    fn stands_on_the_icon_it_is_dropped_on() {
        let mut w = crowded(4, false);
        for s in [0.69_f32, 0.94] {
            for i in 1..w.icons.len() {
                if i % 8 == 0 {
                    continue;
                }
                let spot = w.icons[i];
                w.cursor = ((spot.left + spot.right) * 0.5, spot.y - 20.0 - GRAB_DROP * s);
                let mut b = settled(&w, 900.0, 1000.0);
                b.tick(DT, &w, &[Input::Grab], s);
                b.tick(DT, &w, &[Input::Release { vx: 0.0, vy: 0.0 }], s);
                for _ in 0..30 {
                    b.tick(DT, &w, &[], s);
                }
                assert_eq!(b.support.map(|p| p.id), Some(spot.id), "{i}. simge, ölçek {s}");
            }
        }
    }

    /// Uzaktaki simgeye pencerenin tepesinden atlamaz; önce iner, yürür, sonra çıkar.
    #[test]
    fn comes_down_first_when_the_icon_is_far() {
        let w = crowded(1, true);
        for n in [Nature::Curious, Nature::Cheerful, Nature::Drowsy] {
            let mut b = settled(&w, 1300.0, 400.0);
            b.set_nature(n);
            b.rise = way_of(n);
            assert_eq!(b.y, 420.0);
            b.tick(DT, &w, &[Input::Errand(w.icons[4].id, Errand::Look)], 1.0);
            let (mut floor, mut done) = (false, false);
            for _ in 0..(45.0 / DT) as u32 {
                let p = b.tick(DT, &w, &[], 1.0);
                assert!(!matches!(b.state, State::Crouch { vx, .. } if vx.abs() > 700.0));
                floor |= b.support.is_some_and(|p| p.id == 0);
                done |= p.event == Some(Event::Look(w.icons[4].id));
            }
            assert!(floor && done, "{n:?} {floor} {done}");
        }
    }

    /// Neşeli olan en çok, uykulu olan en az hareket eder; uykulu olan gündüz de uyuklar.
    #[test]
    fn natures_have_their_own_pace() {
        let w = crowded(3, true);
        let share = |n: Nature| {
            let (mut moving, mut asleep, mut total) = (0, 0, 0);
            for seed in 1..7 {
                let mut b = Brain::new(seed, 1200.0, 900.0);
                b.set_nature(n);
                b.rise = way_of(n);
                b.carry_wait = 1e9;
                b.enter_wait = 1e9;
                for _ in 0..24_000 {
                    let p = b.tick(0.05, &w, &[], 0.94);
                    moving += i32::from(!matches!(p.act, Act::Stand | Act::Sleep));
                    asleep += i32::from(p.sleeping);
                    total += 1;
                }
            }
            (moving as f32 / total as f32, asleep as f32 / total as f32)
        };
        let [chill, stern, lively, sleepy] = [Nature::Curious, Nature::Stern, Nature::Cheerful, Nature::Drowsy].map(share);
        println!("hareket: meraklı {chill:?}, ciddi {stern:?}, neşeli {lively:?}, uykulu {sleepy:?}");
        assert!(lively.0 > chill.0 * 1.4 && lively.0 > stern.0 && sleepy.0 < chill.0 * 0.85);
        assert!(sleepy.1 > 0.12 && chill.1 == 0.0 && lively.1 == 0.0, "{chill:?} {stern:?} {lively:?} {sleepy:?}");
    }

    #[test]
    fn stands_on_top_row_desktop_icon() {
        let mut w = world();
        // Üst sıradaki simge: HEADROOM (150) sığmaz ama ICON_HEADROOM (115) sığar.
        let spot = crate::types::IconSpot { id: -9, left: 40.0, right: 92.0, y: 122.0, folder: false };
        w.icons.push(spot);
        w.surfaces.push(surf(-9, spot.left, spot.right, spot.y));
        assert!(fits(&w, &spot, 1.0));
        let mut b = settled(&w, 120.0, 900.0);
        b.y = spot.y + 120.0;
        let targets = b.jump_targets(&w, 1.0);
        assert!(targets.iter().any(|&(_, y)| (y - spot.y).abs() < 0.1), "{targets:?}");

        // ±8px yatay tolerans ile inişte simgenin içine oturur.
        let mut b = Brain::new(2, spot.right + 6.0, spot.y - 40.0);
        b.state = State::Air { vx: 0.0, vy: 200.0, skip: None };
        for _ in 0..30 {
            b.tick(DT, &w, &[], 1.0);
            if b.grounded() {
                break;
            }
        }
        assert_eq!(b.support.map(|s| s.id), Some(-9));
        assert!(b.x >= spot.left + 2.0 && b.x <= spot.right - 2.0, "{}", b.x);

        // Küçük simge yenilenmesinde (<=6px) düşmeden içeride tutulur.
        b.x = spot.right - 1.0;
        w.surfaces[1] = surf(-9, spot.left - 4.0, spot.right - 4.0, spot.y + 2.0);
        b.tick(DT, &w, &[], 1.0);
        assert_eq!(b.support.map(|s| s.id), Some(-9));
        assert_eq!(b.x, spot.right - 4.0);
        assert_eq!(b.y, spot.y + 2.0);
    }

    #[test]
    fn stuck_watchdog_recovers_cleanly() {
        // Yerdeyken ilerleyemeyen Go durumu -> Idle + goal temizlenir.
        let mut w = with_icon();
        let mut b = settled(&w, 1500.0, 900.0);
        b.set_goal(-5, Errand::Look);
        b.enter(State::Go { dir: -1.0 }, 20.0);
        b.stuck = 1.75;
        b.last_prog = (b.x, b.y);
        b.step(0.1, &w, 1.0);
        assert_eq!(b.state, State::Idle);
        assert!(b.goal.is_none());

        // Havadayken takılı kalan Climb durumu -> Air + rope temizlenir.
        w.surfaces.push(surf(7, 600.0, 1200.0, 600.0));
        let mut b = Brain::new(3, 700.0, 800.0);
        b.support = None;
        b.rope = Some(Rope { x: 754.0, top: 600.0, bottom: 800.0, reach: 1.0 });
        b.enter(State::Climb { id: 7, tx: 754.0, ty: 600.0 }, 20.0);
        b.stuck = 1.75;
        b.last_prog = (b.x, b.y);
        b.step(0.1, &w, 1.0);
        assert!(matches!(b.state, State::Air { .. }));
        assert!(b.rope.is_none());
    }

    #[test]
    fn custom_dance_and_flight_use_dedicated_frames() {
        let mut b = Brain::new(4, 500.0, 900.0);
        b.dances = true;
        b.enter(State::Dance, 10.0);
        let mut dance_frames = std::collections::BTreeSet::new();
        for i in 0..48 {
            b.t = i as f32 / 6.0;
            let p = b.pose();
            assert_eq!(p.anim, Anim::Dance);
            dance_frames.insert(p.frame);
        }
        assert_eq!(dance_frames.len(), 24);

        b.climbs = true;
        for rise in [Rise::Glide, Rise::Steps, Rise::Cloud] {
            b.rise = rise;
            b.face = -1.0;
            b.enter(State::Ride { id: 7, from: (500.0, 900.0), to: (300.0, 500.0), hops: 3.0 }, 2.0);
            b.t = 0.05;
            assert!(matches!((b.pose().anim, b.pose().frame), (Anim::ClimbLeft, 0 | 1)));
            b.face = 1.0;
            b.t = 1.0;
            assert!(matches!((b.pose().anim, b.pose().frame), (Anim::ClimbRight, 2..=5)));
            b.t = 1.9;
            assert!(matches!((b.pose().anim, b.pose().frame), (Anim::ClimbRight, 6 | 7)));
        }
    }

    /// Takılmaların sayımı: cargo test --release --lib olcum_takilma -- --ignored --nocapture
    #[test]
    #[ignore]
    fn olcum_takilma() {
        for (name, columns, windows) in [("5 sütun simge", 5, false), ("5 sütun + pencereler", 5, true), ("12 sütun", 12, false)] {
            for s in [0.69_f32, 0.94, 1.25] {
                let w = crowded(columns, windows);
                let (mut goals, mut done, mut drops, mut giant, mut flips, mut quit) = (0, 0, 0, 0, 0, 0);
                let (mut rows, mut stuck) = ([0; 8], 0.0_f32);
                for seed in 1..9 {
                    let mut b = Brain::new(seed, 1200.0, 900.0);
                    b.set_nature(NATURES[seed as usize % NATURES.len()]);
                    (b.carry_wait, b.enter_wait) = (1e9, 1e9);
                    let mut goal: Option<isize> = None;
                    let (mut before, mut face, mut still) = (b.state, b.face, 0.0);
                    let mut flip_at = -9.0_f32;
                    for i in 0..60_000 {
                        let p = b.tick(DT, &w, &[], s);
                        let now = b.goal.map(|g| g.0);
                        if now.is_some() && now != goal {
                            goals += 1;
                        }
                        if let Some(id) = goal
                            && now.is_none()
                        {
                            if b.support.is_some_and(|p| p.id == id) {
                                done += 1;
                            } else {
                                rows[(-id - 1) as usize % 8] += 1;
                            }
                        }
                        goal = now;
                        drops += i32::from(matches!(before, State::Climb { .. }) && matches!(b.state, State::Air { .. }) && !b.leaping);
                        quit += i32::from(matches!(before, State::Reach { .. }) && b.state == State::Idle);
                        giant += i32::from(!matches!(before, State::Crouch { .. }) && matches!(b.state, State::Crouch { vx, .. } if vx.abs() > 700.0 * s));
                        let t = i as f32 * DT;
                        if b.face != face {
                            flips += i32::from(t - flip_at < 0.35);
                            (face, flip_at) = (b.face, t);
                        }
                        still = if b.support.is_some_and(|p| p.id < 0) && p.anim != Anim::Sit { still + DT } else { 0.0 };
                        stuck = stuck.max(still);
                        before = b.state;
                    }
                }
                println!("{name}, ölçek {s}: hedef {goals}, ulaştı {done}, ipten düştü {drops}, yarıda bıraktı {quit}, dev sıçrama {giant}, titreme {flips}, simgede en uzun {stuck:.0} sn, ulaşılamayan sıralar {rows:?}");
            }
        }
    }
}
