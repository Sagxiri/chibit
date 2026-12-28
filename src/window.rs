//! Karakterin katmanlı penceresi, fare etkileşimi, menü ve tepsi simgesi.

use std::collections::VecDeque;

use crate::chat::Provider;
use crate::types::{Input, Nature, Reaction, Trick};

#[cfg(windows)]
mod win;
#[cfg(windows)]
pub use win::*;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;

pub enum UiEvent {
    Input(Input),
    DragTo { x: i32, y: i32 },
    Menu(MenuCmd),
    /// Sağ tıklandı. `true`: tepsi simgesinden.
    OpenPanel(bool),
    /// Tepsi simgesine sol tıklandı.
    Tray,
    /// Program ikinci kez açıldı: çalışan kopya kendini gösterir.
    Show,
}

pub enum MenuCmd {
    ToggleQuiet,
    ToggleHidden,
    SetSize(u8),
    /// `MenuState::characters` içindeki sıra.
    SetCharacter(usize),
    ToggleAutostart,
    /// Tepsi simgesi hep görünsün.
    TogglePin,
    SayNow,
    /// Karaktere doğrudan iletilen istek.
    Do(Input),
    /// Bir klasöre gir; içerideyse çık.
    Folder,
    CarryIcon,
    RestoreIcons,
    ToggleTouch,
    /// Odak veya çay seansını başlat ya da bitir.
    Focus,
    /// Kombin, dize veya öğüt söylet.
    Tell,
    /// Sohbetin bağlanacağı araç.
    Chat(Provider),
    Quit,
}

pub struct MenuState {
    pub quiet: bool,
    pub hidden: bool,
    /// 0 küçük, 1 orta, 2 büyük
    pub size: u8,
    pub autostart: bool,
    /// Tepsi simgesi hep görünüyor mu; sistem ayarlatmıyorsa boş.
    pub pinned: Option<bool>,
    pub characters: Vec<String>,
    pub character: usize,
    pub touch_icons: bool,
    /// Oyuncak düğmeleri ve vurgu rengi buna göre değişir.
    pub nature: Nature,
    /// Karakterin kendi gösterisinin adı; varsa düğmesi olur.
    pub show: Option<String>,
    pub focusing: bool,
    /// Şu an bir klasörün içinde.
    pub inside: bool,
    pub chat: Provider,
}

/// Bundan fazla hareket sürükleme sayılır (piksel).
const DRAG_THRESHOLD: i32 = 4;
const VELOCITY_WINDOW_MS: u32 = 80;
const MAX_SPEED: f32 = 6000.0;

/// Paneli açar (deneme için).
const CMD_PANEL: usize = 30;
const CMD_SHOW: usize = 31;
const CMD_SAY: usize = 1;
pub const CMD_QUIET: usize = 2;
pub const CMD_HIDE: usize = 3;
pub const CMD_AUTOSTART: usize = 4;
pub const CMD_QUIT: usize = 5;
pub const CMD_COME: usize = 6;
pub const CMD_GAME: usize = 7;
pub const CMD_TREAT: usize = 8;
pub const CMD_NAP: usize = 9;
pub const CMD_FOLDER: usize = 20;
pub const CMD_CARRY: usize = 21;
pub const CMD_RESTORE: usize = 22;
pub const CMD_TOUCH: usize = 23;
pub const CMD_BALL: usize = 24;
pub const CMD_SEEK: usize = 25;
pub const CMD_FOCUS: usize = 26;
pub const CMD_TELL: usize = 27;
pub const CMD_DANCE: usize = 28;
pub const CMD_DRILL: usize = 29;
pub const CMD_DOLL: usize = 32;
pub const CMD_PIN: usize = 33;
/// Sırası `Provider::ALL` ile aynı.
pub const CMD_CHAT: usize = 40;
pub const CMD_SIZE: usize = 10;
pub const CMD_CHARACTER: usize = 100;
const MAX_CHARACTERS: usize = 50;

#[derive(Clone, Copy, Debug)]
struct Sample {
    t: u32,
    x: i32,
    y: i32,
}

struct Press {
    start: (i32, i32),
    dragging: bool,
    samples: VecDeque<Sample>,
}

/// Okşama algısı: kısa sürede en az üç yön değişimi.
struct Hover {
    x: i32,
    t: u32,
    dir: i32,
    turns: u32,
}

const STROKE_STEP: i32 = 8;
const STROKE_PAUSE_MS: u32 = 700;
const STROKE_TURNS: u32 = 3;

/// Pencere yordamıyla paylaşılan durum.
#[derive(Default)]
struct Shared {
    events: Vec<UiEvent>,
    press: Option<Press>,
    hover: Option<Hover>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Layer {
    /// Her şeyin üstünde; tıklama altına geçer.
    Above,
    /// Her şeyin üstünde; fareyle tutulabilir.
    Touchable,
    /// Bütün pencerelerin altında, masaüstünün hemen üstünde.
    Desktop,
}

/// Menü satırının karşılığı.
pub fn command(id: usize) -> Option<MenuCmd> {
    match id {
        CMD_SAY => Some(MenuCmd::SayNow),
        CMD_COME => Some(MenuCmd::Do(Input::Come)),
        CMD_GAME => Some(MenuCmd::Do(Input::Game)),
        CMD_BALL => Some(MenuCmd::Do(Input::Ball)),
        CMD_SEEK => Some(MenuCmd::Do(Input::Seek)),
        CMD_TREAT => Some(MenuCmd::Do(Input::React(Reaction::Treat))),
        CMD_NAP => Some(MenuCmd::Do(Input::Nap)),
        CMD_FOLDER => Some(MenuCmd::Folder),
        CMD_CARRY => Some(MenuCmd::CarryIcon),
        CMD_RESTORE => Some(MenuCmd::RestoreIcons),
        CMD_TOUCH => Some(MenuCmd::ToggleTouch),
        CMD_FOCUS => Some(MenuCmd::Focus),
        CMD_TELL => Some(MenuCmd::Tell),
        CMD_DANCE => Some(MenuCmd::Do(Input::Show(Trick::Dance))),
        CMD_DRILL => Some(MenuCmd::Do(Input::Show(Trick::Drill))),
        CMD_DOLL => Some(MenuCmd::Do(Input::Show(Trick::Doll))),
        CMD_QUIET => Some(MenuCmd::ToggleQuiet),
        CMD_HIDE => Some(MenuCmd::ToggleHidden),
        CMD_AUTOSTART => Some(MenuCmd::ToggleAutostart),
        CMD_PIN => Some(MenuCmd::TogglePin),
        CMD_QUIT => Some(MenuCmd::Quit),
        i if (CMD_SIZE..CMD_SIZE + 3).contains(&i) => {
            Some(MenuCmd::SetSize((i - CMD_SIZE) as u8))
        }
        i if (CMD_CHAT..CMD_CHAT + Provider::ALL.len()).contains(&i) => {
            Some(MenuCmd::Chat(Provider::ALL[i - CMD_CHAT]))
        }
        i if (CMD_CHARACTER..CMD_CHARACTER + MAX_CHARACTERS).contains(&i) => {
            Some(MenuCmd::SetCharacter(i - CMD_CHARACTER))
        }
        _ => None,
    }
}

/// Son ~80 ms'deki hareketten hız (piksel/saniye). `samples` zamana göre sıralı.
fn release_velocity(samples: &VecDeque<Sample>, up: Sample) -> (f32, f32) {
    let age = |s: &Sample| up.t.wrapping_sub(s.t);
    let Some(first) = samples.front() else {
        return (0.0, 0.0);
    };
    // Pencerenin başındaki konum: 80 ms öncesindeki son örnek.
    let before = samples.iter().rev().find(|s| age(s) >= VELOCITY_WINDOW_MS);
    let (mut x, mut y) = (first.x as f32, first.y as f32);
    let mut dt = age(first).min(VELOCITY_WINDOW_MS);
    if let Some(b) = before {
        (x, y) = (b.x as f32, b.y as f32);
        dt = VELOCITY_WINDOW_MS;
        let after = samples.iter().find(|s| age(s) < VELOCITY_WINDOW_MS);
        // Aradaki boşluk kısaysa doğrusal ara değer; uzunsa fare duruyordu.
        if let Some(a) = after {
            let gap = a.t.wrapping_sub(b.t);
            if gap > 0 && gap <= 40 {
                let k = (age(b) - VELOCITY_WINDOW_MS) as f32 / gap as f32;
                x += (a.x - b.x) as f32 * k;
                y += (a.y - b.y) as f32 * k;
            }
        }
    }
    let secs = dt.max(8) as f32 / 1000.0;
    let speed = |d: f32| (d / secs).clamp(-MAX_SPEED, MAX_SPEED);
    (speed(up.x as f32 - x), speed(up.y as f32 - y))
}

impl Shared {
    fn button_down(&mut self, at: Sample) {
        self.hover = None;
        self.press = Some(Press {
            start: (at.x, at.y),
            dragging: false,
            samples: VecDeque::from([at]),
        });
    }

    fn mouse_move(&mut self, at: Sample) {
        let Some(p) = &mut self.press else {
            self.hover_move(at);
            return;
        };
        if !p.dragging {
            let moved = (at.x - p.start.0).abs().max((at.y - p.start.1).abs());
            if moved <= DRAG_THRESHOLD {
                return;
            }
            p.dragging = true;
            self.events.push(UiEvent::Input(Input::Grab));
        }
        p.samples.push_back(at);
        // Pencere başını hesaplamak için eski bir örnek kalmalı.
        while p.samples.len() > 2 && at.t.wrapping_sub(p.samples[1].t) >= VELOCITY_WINDOW_MS {
            p.samples.pop_front();
        }
        self.events.push(UiEvent::DragTo { x: at.x, y: at.y });
    }

    fn hover_move(&mut self, at: Sample) {
        let fresh = Hover { x: at.x, t: at.t, dir: 0, turns: 0 };
        let h = match &mut self.hover {
            Some(h) if at.t.wrapping_sub(h.t) <= STROKE_PAUSE_MS => h,
            _ => {
                self.hover = Some(fresh);
                return;
            }
        };
        let dx = at.x - h.x;
        if dx.abs() < STROKE_STEP {
            return;
        }
        let turned = h.dir != 0 && dx.signum() != h.dir;
        h.dir = dx.signum();
        h.x = at.x;
        h.t = at.t;
        if turned {
            h.turns += 1;
            if h.turns >= STROKE_TURNS {
                self.events.push(UiEvent::Input(Input::Stroke));
            }
        }
    }

    fn button_up(&mut self, at: Sample) {
        let Some(p) = self.press.take() else { return };
        self.events.push(UiEvent::Input(if p.dragging {
            let (vx, vy) = release_velocity(&p.samples, at);
            Input::Release { vx, vy }
        } else {
            Input::Click
        }));
    }

    /// Fare yakalaması elimizden alındı: sürükleme hızsız biter, tık sayılmaz.
    fn cancel(&mut self) {
        if self.press.take().is_some_and(|p| p.dragging) {
            self.events
                .push(UiEvent::Input(Input::Release { vx: 0.0, vy: 0.0 }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(t: u32, x: i32) -> Sample {
        Sample { t, x, y: 0 }
    }

    fn kinds(events: &[UiEvent]) -> String {
        events
            .iter()
            .map(|e| match e {
                UiEvent::Input(Input::Grab) => 'G',
                UiEvent::Input(Input::Click) => 'C',
                UiEvent::Input(Input::Release { .. }) => 'R',
                UiEvent::Input(Input::Stroke) => 'S',
                UiEvent::DragTo { .. } => 'D',
                _ => '?',
            })
            .collect()
    }

    #[test]
    fn click_without_movement() {
        let mut sh = Shared::default();
        sh.button_down(s(0, 100));
        sh.mouse_move(s(10, 103));
        sh.button_up(s(20, 103));
        sh.cancel();
        assert_eq!(kinds(&sh.events), "C");
    }

    #[test]
    fn stroking_needs_quick_back_and_forth() {
        let mut sh = Shared::default();
        // Tek yönde geçiş okşama değildir.
        (0..20).for_each(|i| sh.mouse_move(s(i * 10, i as i32 * 10)));
        assert_eq!(kinds(&sh.events), "");
        let zigzag = [0, 30, 0, 30, 0, 30];
        for (i, x) in zigzag.into_iter().enumerate() {
            sh.mouse_move(s(1000 + i as u32 * 100, x));
        }
        assert_eq!(kinds(&sh.events), "SS");
        // Yavaş gidip gelme sayılmaz.
        sh.events.clear();
        for (i, x) in zigzag.into_iter().enumerate() {
            sh.mouse_move(s(9000 + i as u32 * 900, x));
        }
        assert_eq!(kinds(&sh.events), "");
    }

    #[test]
    fn drag_sends_grab_then_release() {
        let mut sh = Shared::default();
        sh.button_down(s(0, 100));
        sh.mouse_move(s(10, 120));
        sh.mouse_move(s(20, 140));
        sh.button_up(s(30, 160));
        assert_eq!(kinds(&sh.events), "GDDR");
    }

    #[test]
    fn lost_capture_releases_drag() {
        let mut sh = Shared::default();
        sh.button_down(s(0, 100));
        sh.mouse_move(s(10, 150));
        sh.cancel();
        sh.button_up(s(30, 160));
        assert_eq!(kinds(&sh.events), "GDR");
    }

    #[test]
    fn velocity_uses_last_80ms() {
        // 1000 px/sn sabit hareket, 10 ms'de bir örnek.
        let samples: VecDeque<_> = (0..30).map(|i| s(i * 10, i as i32 * 10)).collect();
        let (vx, vy) = release_velocity(&samples, s(290, 290));
        assert!((vx - 1000.0).abs() < 1.0, "{vx}");
        assert_eq!(vy, 0.0);
        // Uzun süre durup bırakınca hız sıfır.
        assert_eq!(release_velocity(&samples, s(900, 290)), (0.0, 0.0));
        // Zaman sayacı taşsa da doğru.
        let wrap: VecDeque<_> = VecDeque::from([s(u32::MAX - 19, 0)]);
        assert!((release_velocity(&wrap, s(20, 40)).0 - 1000.0).abs() < 1.0);
    }
}
