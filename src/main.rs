#![cfg_attr(windows, windows_subsystem = "windows")]

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use karakter::audio::Ear;
use karakter::brain::{self, Brain};
use karakter::bubble::Bubble;
use karakter::chat::{Chat, Deed, Who};
use karakter::desktop::{self, Desktop, Snapshot};
use karakter::effects::Effects;
use karakter::messages::{self, Messenger};
use karakter::motion::{Motion, Puff, enter_scene, leave_scene};
use karakter::panel::{Action, Panel};
use karakter::settings::Settings;
use karakter::sprite::{self, Character, Sheet};
use karakter::stage::Canvas;
use karakter::system;
use karakter::toys::{Ball, Cargo, Half, Moment, Placed, ball_image};
use karakter::types::{Act, Anim, Errand, Event, IconSpot, Input, Nature, Pose, Reaction, Rect, Rise, Surface, World};
use karakter::view::{FolderView, Painter, paint_image, paint_rope};
use karakter::window::{self, Layer, MenuCmd, MenuState, Overlay, PetWindow, UiEvent};
use karakter::world;

/// Kapanmadan önce veda sözünün ekranda kaldığı süre.
const FAREWELL: Duration = Duration::from_millis(2200);
/// Tepsi simgesinin kenarı; Windows ekrana göre küçültür.
const ICON: i32 = 32;
const DOUBLE_CLICK: Duration = Duration::from_millis(500);
const SIZES: [f32; 3] = [0.55, 0.75, 1.0];

/// Girdiği klasör. O klasör ekranda açıksa içinde görünür, değilse hiç görünmez.
struct Inside {
    path: String,
    icon: isize,
    until: Instant,
    /// Açık penceresi ve son görülen yeri.
    view: Option<(isize, Rect)>,
    covered: bool,
    found: bool,
}

/// Karakterin taşıdığı simge ve onu saklayan örtü.
struct Carrying {
    layer: Overlay,
    cover: Overlay,
    canvas: Canvas,
    /// Simge resmi tembel yüklenirken kısa süreli bekleme (id, alış pozu, başlangıç, kullanıcı istedi mi).
    waiting: Option<(isize, Pose, Instant, bool)>,
    /// Örtü hazırlanırken bekleyen iş: simge ve varış hücresi.
    pending: Option<(isize, (f32, f32), Instant)>,
    cargo: Option<Cargo>,
    last: Option<Placed>,
}

impl Carrying {
    fn new() -> Result<Self, String> {
        Ok(Carrying {
            layer: Overlay::new(Layer::Above)?,
            cover: Overlay::new(Layer::Desktop)?,
            canvas: Canvas::default(),
            waiting: None,
            pending: None,
            cargo: None,
            last: None,
        })
    }

    /// Şu an elinde olan simge; masaüstündeki yeri sayılmaz.
    fn icon(&self) -> Option<isize> {
        self.cargo
            .as_ref()
            .map(|c| c.icon)
            .or(self.pending.map(|p| p.0))
            .or(self.waiting.map(|w| w.0))
    }

    /// Her şeyi bırakır; gerçek simge zaten varış hücresindedir.
    fn cancel(&mut self) {
        self.waiting = None;
        self.pending = None;
        self.cargo = None;
        self.last = None;
        self.layer.hide();
        self.cover.hide();
    }
}

/// Oyun topu ve penceresi.
struct Toy {
    ball: Ball,
    layer: Overlay,
    canvas: Canvas,
    image: desktop::Image,
    /// Tutulurken imlecin son yeri ve yumuşatılmış hızı.
    hand: Option<((f32, f32), (f32, f32))>,
    pressed: bool,
    /// Kesilen topun parçaları.
    halves: Vec<(Half, Overlay, Canvas)>,
    /// Kesildikten sonra yeni topun düşmesine kalan süre.
    wait: f32,
}

fn main() {
    if let Err(e) = run() {
        system::complain(&e);
    }
}

fn run() -> Result<(), String> {
    // İkinci kopya ilkini gösterip kapanır.
    if !system::claim()? {
        window::show_running();
        return Ok(());
    }

    let dir = app_dir()?;
    let mut settings = Settings::load(&dir);
    // İlk açılışta dosya oluşsun ki sınav tarihleri elle eklenebilsin.
    let _ = settings.save(&dir);
    let root = dir.join("karakter");
    let characters = sprite::list(&root);
    // Seçilen karakter silinmiş veya bozuksa açılan ilk karakter kullanılır.
    let mut character = characters
        .iter()
        .position(|c| c.id == settings.character)
        .unwrap_or(0);
    let mut sheet = match characters.get(character) {
        Some(c) => Sheet::load(&root.join(&c.id)).or_else(|e| {
            characters
                .iter()
                .enumerate()
                .find_map(|(i, c)| Some((i, Sheet::load(&root.join(&c.id)).ok()?)))
                .map(|(i, s)| {
                    character = i;
                    s
                })
                .ok_or(e)
        })?,
        None => return Err("\"karakter\" klasöründe karakter yok.".into()),
    };
    let mut window = PetWindow::new()?;
    // Windows açılışında karakter ortaya çıkmaz, tepside bekler.
    let mut hidden = std::env::args().any(|a| a == system::IN_TRAY);
    badge(&mut window, &mut sheet, &characters[character].name, hidden);
    let mut bubble = Bubble::new()?;

    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64);
    let mut carrying = Carrying::new()?;
    let mut toy: Option<Toy> = None;
    let ear = Ear::start();
    let mut motion = Motion::default();
    let mut last_spark = Instant::now();
    let mut painter = Painter::default();
    painter.glide = characters[character].trail;
    let mut beats = 0;
    let mut log = desktop::trial().and_then(|p| std::fs::File::create(p).ok());
    let begun = Instant::now();
    let mut logged = begun;
    let mut burst = false;
    let mut wiggle = Wiggle { layer: Overlay::new(Layer::Above)?, canvas: Canvas::default(), at: Instant::now() };
    let mut panel = Panel::new(menu_state(&settings, false, false, &characters, character, false))?;
    let mut chat = Chat::new(settings.chat);
    let mut portrait_dpi = 0.0;
    let mut rope = Overlay::new(Layer::Above)?;
    let mut rope_canvas = Canvas::default();
    let ignore = [window.hwnd(), bubble.hwnd(), panel.hwnd()];
    let desk = Desktop::start(&dir);
    let mut icons: Arc<Snapshot> = Arc::default();
    let mut spots = Spots::default();
    let pacer = window::Pacer::default();
    let mut world = world::snapshot(&ignore);
    let area = world.areas.first().copied().ok_or("Ekran bulunamadı.")?;
    let mut brain = Brain::new(seed, (area.left + area.right) / 2.0, area.bottom);
    let mut nature = characters[character].nature;
    brain.set_nature(nature);
    motion.temper = nature.temper();
    brain.stride = characters[character].stride;
    brain.climbs = characters[character].climbs;
    brain.dances = characters[character].dances;
    brain.cuts = characters[character].cuts;
    brain.rise = characters[character].rise;
    let mut messenger = Messenger::new(seed ^ 0x9E37_79B9_7F4A_7C15);

    messenger.meet(&characters[character].id, nature);
    // Kapanırken son sözü okunsun diye beklediği an.
    let mut leaving: Option<Instant> = None;
    // Odak veya çay seansının biteceği an.
    let mut focus: Option<Instant> = None;

    let mut badge_hidden = hidden;
    let mut last_tray: Option<Instant> = None;
    let mut shown = true;
    let mut fullscreen = false;
    let mut autostart = system::autostart_enabled();
    let mut bubble_until: Option<Instant> = None;
    // Saklambacın kuralı okunana kadar balon eski yerinde kalır.
    let mut rule_until = Instant::now();
    let mut say_now = false;
    let mut tell = false;
    // Yeni seçilen karakterin karşılama sözü; bu ana kadar söyleyemezse vazgeçer.
    let mut greet: Option<(String, Instant)> = None;
    let mut last_pose: Option<Pose> = None;
    let mut last = Instant::now();
    let mut last_world = last;
    let mut last_second = last;
    let mut active_secs = 0.0_f64;
    let mut effects = Effects::default();
    let mut known: HashSet<isize> = world.surfaces.iter().map(|s| s.id).collect();
    let mut last_curious = last;
    let mut away = false;
    let mut plugged: Option<bool> = None;
    let mut inside: Option<Inside> = None;
    // Menüden istenen işin sonucu sessiz modda da söylenir.
    let mut asked: Option<Instant> = None;
    let mut after_leaving: Option<Input> = None;
    // Bu turda doğan, sonraki turda beyne gidecek istekler.
    let mut late: Vec<Input> = Vec::new();
    let mut deed: Option<(Deed, Instant)> = None;
    let mut puffs = Vec::new();

    push_menu(&mut panel, &settings, hidden, autostart, &characters, character, false);
    window.set_visible(true);

    loop {
        let now = Instant::now();
        let dt = (now - last).as_secs_f32();
        last = now;

        let active = !hidden
            && !fullscreen
            && (toy.is_some()
                || carrying.cargo.is_some()
                || carrying.pending.is_some()
                || carrying.waiting.is_some()
                || panel.is_open()
                || last_pose.is_some_and(|p| {
                    (!p.sleeping && !matches!(p.act, Act::Stand | Act::Sleep))
                        || p.folder.is_some()
                        || p.rope.is_some()
                        || p.ride.is_some()
                }));
        let world_every = Duration::from_millis(if active { 100 } else { 250 });
        if now - last_world >= world_every {
            world = world::snapshot(&ignore);
            last_world = now;
            icons = desk.snapshot();
            let (x, y) = last_pose.map_or((0.0, 0.0), |p| (p.x, p.y));
            let s = SIZES[usize::from(settings.size.min(2))] * world::dpi_scale_at(x, y);
            if let Some(i) = &mut inside {
                visit(i, &icons, &mut world, &mut brain, (x, y), s);
            } else {
                spots.add_to(&mut world, &icons, &settings, carrying.icon(), now);
            }
        }
        match &mut inside {
            Some(i) => {
                let (x, y) = last_pose.map_or((0.0, 0.0), |p| (p.x, p.y));
                follow(i, &mut world, &mut brain, dt, SIZES[usize::from(settings.size.min(2))] * world::dpi_scale_at(x, y));
            }
            None => brain.room_gone(),
        }
        if brain.hunting() && !hidden {
            // Havada peşinden giderken imlecin yeri her karede okunur.
            world.cursor = window::cursor();
        }
        desk.attend(brain.on_icon(), inside.is_some(), hidden || (fullscreen && inside.is_none()));
        world.music = ear.music();
        world.ball = toy.as_ref().map(|t| (t.ball.x, t.ball.y));
        world.ball_held = toy.as_ref().is_some_and(|t| t.ball.held);

        let mut inputs = std::mem::take(&mut late);
        let mut shout = Vec::new();
        let mut leave = inside.as_ref().is_some_and(|i| now >= i.until);
        let mut request: Option<Errand> = None;
        let mut notice: Option<&str> = None;
        if known.len() > 2000 {
            known.clear();
            known.extend(world.surfaces.iter().map(|s| s.id));
        }
        // `|` bilerek: her yeni pencere kaydedilsin.
        let opened = world
            .surfaces
            .iter()
            .filter(|s| s.id > 0)
            .fold(false, |any, s| any | known.insert(s.id));
        if opened && now - last_curious >= Duration::from_secs(60) {
            last_curious = now;
            inputs.push(Input::React(Reaction::Curious));
        }
        let mut events = window.poll();
        let mut say = None;
        for a in panel.poll((now - begun).as_secs_f32()) {
            match a {
                Action::Command(id) => events.extend(window::command(id).map(UiEvent::Menu)),
                Action::Say(text) => say = Some(text),
            }
        }
        if let Some(text) = say {
            let c = &characters[character];
                let who = Who { id: &c.id, name: &c.name, nature };
                chat.ask(&who, &messages::clock(), last_pose.as_ref().map_or("", mood), &text);
        }
        if let Some(r) = chat.poll() {
            panel.answer(&r.text, r.failed);
            // Panel kapandıysa cevap balonda çıkar.
            if !panel.is_open() && let Some(p) = last_pose.filter(|_| shown) {
                let dpi = world::dpi_scale_at(p.x, p.y);
                let s = SIZES[usize::from(settings.size.min(2))] * dpi;
                bubble_until = Some(open_bubble(&mut bubble, &r.text, p.x, p.y, s, dpi, &world));
            }
            if let Some(d) = r.deed {
                // Sözünü okuyacak kadar bekleyip yapar.
                deed = Some((d, now + Duration::from_millis(1600)));
            }
        }
        if let Some((text, failed)) = chat.checked() {
            panel.answer(&text, failed);
        }
        if let Some((d, _)) = deed.filter(|d| now >= d.1) {
            deed = None;
            let cmd = match d {
                Deed::Come => MenuCmd::Do(Input::Come),
                Deed::Chase => MenuCmd::Do(Input::Game),
                Deed::Ball => MenuCmd::Do(Input::Ball),
                Deed::Seek => MenuCmd::Do(Input::Seek),
                Deed::Nap => MenuCmd::Do(Input::Nap),
                Deed::Treat => MenuCmd::Do(Input::React(Reaction::Treat)),
                Deed::Folder => MenuCmd::Folder,
                Deed::Carry => MenuCmd::CarryIcon,
            };
            if d != Deed::Treat {
                panel.close();
            }
            events.push(UiEvent::Menu(cmd));
        }
        for event in events {
            match event {
                // Tepsiye tık karakteri açıp kapatır; çift tık tek tık sayılır.
                UiEvent::Tray if last_tray.is_some_and(|t| now - t < DOUBLE_CLICK) => {}
                UiEvent::Tray if !hidden && !shown && inside.is_some() => {
                    // Kapalı bir klasörün içinde: ekranda yok, önce dışarı çıkar.
                    last_tray = Some(now);
                    leave = true;
                }
                UiEvent::Tray if !hidden => {
                    last_tray = Some(now);
                    hidden = true;
                    panel.close();
                    push_menu(&mut panel, &settings, hidden, autostart, &characters, character, inside.is_some());
                }
                UiEvent::Tray | UiEvent::Show => {
                    last_tray = Some(now);
                    hidden = false;
                    push_menu(&mut panel, &settings, hidden, autostart, &characters, character, inside.is_some());
                    inputs.push(Input::Come);
                }
                UiEvent::OpenPanel(tray) => {
                    let pet = last_pose.filter(|_| shown && !tray);
                    let at = pet.map_or(world.cursor, |p| (p.x, p.y));
                    let dpi = world::dpi_scale_at(at.0, at.1);
                    if dpi != portrait_dpi {
                        portrait_dpi = dpi;
                        portrait(&mut panel, &mut sheet, &characters[character], dpi);
                        painter.reset();
                    }
                    let s = SIZES[usize::from(settings.size.min(2))] * dpi;
                    let gap = if pet.is_some() { 74.0 * s } else { 12.0 };
                    if bubble_until.take().is_some() {
                        bubble.hide();
                        inputs.push(Input::TalkEnd);
                    }
                    // Tepsi ve açılış ayarı Windows'tan da değişmiş olabilir.
                    autostart = system::autostart_enabled();
                    push_menu(&mut panel, &settings, hidden, autostart, &characters, character, inside.is_some());
                    panel.open(at, gap, dpi, area_at(&world, at.0, at.1));
                }
                UiEvent::Input(i) => {
                    if matches!(i, Input::Grab | Input::Click) && bubble_until.take().is_some() {
                        bubble.hide();
                        inputs.push(Input::TalkEnd);
                    }
                    if let Input::Release { vx, vy } = i {
                        let (cx, cy) = world.cursor;
                        if let Some((_, r)) = inside.as_ref().and_then(|i| i.view) {
                            // Pencerenin dışına bırakıldı: klasörden çıkmış olur.
                            if cx < r.left || cx > r.right || cy < r.top || cy > r.bottom {
                                inside = None;
                                world = world::snapshot(&ignore);
                                push_menu(&mut panel, &settings, hidden, autostart, &characters, character, false);
                                shout.push(Reaction::Back);
                            }
                        } else if vx.hypot(vy) < 900.0
                            && let Some(id) = folder_under(&icons, &world, cx, cy)
                        {
                            desk.request_image(id);
                            asked = Some(now);
                            inputs.push(Input::DropInto(id));
                            continue;
                        }
                    }
                    inputs.push(i);
                }
                UiEvent::DragTo { x, y } => world.cursor = (x as f32, y as f32),
                UiEvent::Menu(cmd) => {
                    // Yeni istek eski sözü keser; yoksa konuşma bitene kadar bekler.
                    let cuts = matches!(cmd, MenuCmd::Do(_) | MenuCmd::Tell | MenuCmd::Focus | MenuCmd::SetCharacter(_));
                    if cuts {
                        (say_now, tell, greet) = (false, false, None);
                    }
                    if cuts {
                        messenger.hush();
                    }
                    if cuts && bubble_until.take().is_some() {
                        bubble.hide();
                        inputs.push(Input::TalkEnd);
                    }
                    match cmd {
                        MenuCmd::ToggleQuiet => settings.quiet = !settings.quiet,
                        MenuCmd::ToggleHidden => hidden = !hidden,
                        MenuCmd::SetSize(s) => settings.size = s.min(2),
                        MenuCmd::SetCharacter(i) => {
                            if let Some(c) = characters.get(i)
                                && let Ok(s) = Sheet::load(&root.join(&c.id))
                            {
                                sheet = s;
                                character = i;
                                focus = focus.filter(|_| nature == c.nature);
                                nature = c.nature;
                                brain.set_nature(nature);
                                motion.temper = nature.temper();
                                messenger.meet(&c.id, nature);
                                brain.stride = c.stride;
                                brain.climbs = c.climbs;
                                brain.dances = c.dances;
                                brain.cuts = c.cuts;
                                brain.rise = c.rise;
                                painter.glide = c.trail;
                                chat.forget();
                                panel.answer("", false);
                                badge(&mut window, &mut sheet, &c.name, hidden);
                                portrait(&mut panel, &mut sheet, c, portrait_dpi.max(0.75));
                                effects.clear();
                                settings.character = c.id.clone();
                                greet = c.greeting.clone().map(|t| (t, now + Duration::from_secs(8)));
                                painter.reset();
                            }
                        }
                        MenuCmd::ToggleAutostart => {
                            if system::set_autostart(!autostart).is_ok() {
                                autostart = !autostart;
                            }
                        }
                        MenuCmd::TogglePin => {
                            if let Some(on) = system::pinned() {
                                let _ = system::set_pinned(!on);
                            }
                        }
                        MenuCmd::SayNow | MenuCmd::Tell => {
                            say_now = true;
                            tell = matches!(cmd, MenuCmd::Tell);
                            if last_pose.is_some_and(|p| p.sleeping) {
                                inputs.push(Input::Click);
                            }
                        }
                        MenuCmd::Do(i) => {
                            // Dururken imleç seyrek okunur; eski yeri karakteri yanıltmasın.
                            world.cursor = window::cursor();
                            let away = matches!(i, Input::Come | Input::Ball | Input::Seek | Input::Game);
                            leave |= inside.is_some() && away;
                            if i == Input::Ball {
                                let from = last_pose.map_or((area.left, area.bottom), |p| (p.x, p.y));
                                toy = Toy::new(from, SIZES[usize::from(settings.size.min(2))] * world::dpi_scale_at(from.0, from.1), &world).ok();
                                world.ball = toy.as_ref().map(|t| (t.ball.x, t.ball.y));
                            }
                            if inside.is_some() && away {
                                // Klasörden çıkarken istek kaybolmasın.
                                after_leaving = Some(i);
                            } else {
                                inputs.push(i);
                            }
                        }
                        MenuCmd::Folder if inside.is_some() => leave = true,
                        MenuCmd::Folder => request = Some(Errand::Enter),
                        MenuCmd::CarryIcon => {
                            leave |= inside.is_some();
                            request = Some(Errand::Carry);
                        }
                        MenuCmd::RestoreIcons => {
                            brain.let_go();
                            carrying.cancel();
                            desk.restore();
                        }
                        MenuCmd::ToggleTouch => {
                            settings.touch_icons = !settings.touch_icons;
                            if !settings.touch_icons {
                                brain.let_go();
                                carrying.cancel();
                            }
                        }
                        MenuCmd::Chat(p) => {
                            settings.chat = p;
                            panel.answer(&chat.choose(p), false);
                        }
                        MenuCmd::Focus => {
                            let start = focus.is_none();
                            focus = start.then(|| now + Duration::from_secs(nature.session() * 60));
                            shout.push(if start { Reaction::FocusStart } else { Reaction::FocusCut });
                        }
                        MenuCmd::Quit => {
                            // Görünüyorsa veda eder; ikinci istekte beklemez.
                            let bye = (leaving.is_none() && shown && !settings.quiet).then(|| messenger.farewell()).flatten();
                            let (Some(text), Some(p)) = (bye, last_pose) else {
                                desk.finish();
                                return Ok(());
                            };
                            let dpi = world::dpi_scale_at(p.x, p.y);
                            let s = SIZES[usize::from(settings.size.min(2))] * dpi;
                            bubble_until = Some(open_bubble(&mut bubble, &text, p.x, p.y, s, dpi, &world));
                            leaving = Some(now + FAREWELL);
                        }
                    }
                    // Kaydedilemezse ayar yalnız bu oturumda geçerli olur.
                    let _ = settings.save(&dir);
                    let i = inside.is_some();
                    push_menu(&mut panel, &settings, hidden, autostart, &characters, character, i);
                }
            }
        }

        if leaving.is_some_and(|t| now >= t) {
            desk.finish();
            return Ok(());
        }

        if leave && let Some(i) = inside.take() {
            world = world::snapshot(&ignore);
            spots.add_to(&mut world, &icons, &settings, None, now);
            // Klasör simgesinden çıkar; simge görünmüyorsa ekranın ortasına iner.
            let spot = world.icons.iter().find(|s| s.id == i.icon);
            let (x, y) = spot.map_or(
                ((area.left + area.right) / 2.0, area.bottom - 60.0),
                |s| ((s.left + s.right) / 2.0, s.y),
            );
            painter.reset();
            wiggle.layer.hide();
            if spot.is_some() {
                desk.request_image(i.icon);
                burst = false;
                brain.leave_folder(i.icon, x, y);
            } else {
                brain.appear_at(x, y);
                shout.push(Reaction::Back);
            }
            push_menu(&mut panel, &settings, hidden, autostart, &characters, character, false);
        }
        if inside.is_none()
            && last_pose.is_some_and(|p| p.can_talk)
            && let Some(i) = after_leaving.take()
        {
            inputs.push(i);
        }
        if let Some(errand) = request {
            let from = last_pose.map_or((0.0, 0.0), |p| (p.x, p.y));
            let scale = SIZES[usize::from(settings.size.min(2))] * world::dpi_scale_at(from.0, from.1);
            let near = world
                .icons
                .iter()
                .filter(|i| if errand == Errand::Enter { i.folder } else { brain::fits(&world, i, scale) })
                .min_by(|a, b| {
                    let d = |i: &IconSpot| (i.left - from.0).hypot(i.y - from.1);
                    d(a).total_cmp(&d(b))
                });
            match near {
                _ if errand == Errand::Carry && (!settings.touch_icons || icons.auto_arrange) => {
                    notice = Some(messages::CANT_CARRY);
                }
                Some(i) => {
                    if matches!(errand, Errand::Enter | Errand::Carry) {
                        desk.request_image(i.id);
                    }
                    asked = Some(now);
                    inputs.push(Input::Errand(i.id, errand));
                }
                None if errand == Errand::Enter => notice = Some(messages::NO_FOLDER),
                None => notice = Some(messages::NO_ICON),
            }
        }
        if let Some(text) = notice
            && shown
            && let Some(p) = last_pose
        {
            let dpi = world::dpi_scale_at(p.x, p.y);
            let s = SIZES[usize::from(settings.size.min(2))] * dpi;
            bubble_until = Some(open_bubble(&mut bubble, text, p.x, p.y, s, dpi, &world));
        }

        let (px, py) = last_pose.map_or((area.left, area.bottom), |p| (p.x, p.y));
        let dpi = world::dpi_scale_at(px, py);
        let scale = SIZES[usize::from(settings.size.min(2))] * dpi;

        // Saniyede bir: tam ekran, kullanım süresi, mesaj.
        if now - last_second >= Duration::from_secs(1) {
            let elapsed = (now - last_second).as_secs_f64();
            last_second = now;
            fullscreen = world::fullscreen_active();
            let idle = messages::idle_seconds();
            // Beş dakika dokunulmadıysa veya bilgisayar uyuduysa mola sayılır.
            if idle >= 300 || elapsed > 300.0 {
                active_secs = 0.0;
            } else {
                active_secs += elapsed;
            }
            if idle >= 300 || elapsed > 300.0 {
                away = true;
            } else if away && idle < 5 && shown {
                away = false;
                inputs.push(Input::React(Reaction::Welcome));
            }
            let power = messages::read_facts(0).battery.map(|b| b.1);
            if let (Some(old), Some(new)) = (plugged, power)
                && old != new
            {
                inputs.push(Input::React(if new {
                    Reaction::ChargeOn
                } else {
                    Reaction::ChargeOff
                }));
            }
            plugged = power;
            let calm = last_pose.is_some_and(|p| p.can_talk);
            if shown && calm && bubble_until.is_none() && idle < 120 && !say_now && focus.is_none() {
                let facts = messages::read_facts((active_secs / 60.0) as u32);
                if let Some(text) = messenger.poll(elapsed, &settings, &facts) {
                    bubble_until = Some(open_bubble(&mut bubble, &text, px, py, scale, dpi, &world));
                    inputs.push(Input::TalkStart);
                }
            }
        }

        if say_now && shown && last_pose.is_some_and(|p| p.can_talk) && bubble_until.is_none() {
            say_now = false;
            let facts = messages::read_facts((active_secs / 60.0) as u32);
            let text = if std::mem::take(&mut tell) { messenger.tell() } else { messenger.say_now(&settings, &facts) };
            bubble_until = Some(open_bubble(&mut bubble, &text, px, py, scale, dpi, &world));
            inputs.push(Input::TalkStart);
        }

        if greet.as_ref().is_some_and(|g| now >= g.1) {
            greet = None;
        }
        if shown
            // Oturuyorsa veya uyuyorsa söz söylemek için kalkar.
            && last_pose.is_some_and(|p| p.can_talk || p.anim == Anim::Sit)
            && bubble_until.is_none()
            && let Some((text, _)) = greet.take()
        {
            bubble_until = Some(open_bubble(&mut bubble, &text, px, py, scale, dpi, &world));
            inputs.push(Input::TalkStart);
        }

        let visible = !hidden
            && !fullscreen
            && inside.as_ref().is_none_or(|i| i.view.is_some() && !i.covered);
        if !visible {
            rope.hide();
            brain.let_go();
            carrying.cancel();
            if toy.take().is_some() {
                inputs.push(Input::React(Reaction::Curious));
            }
        }
        if hidden != badge_hidden {
            badge_hidden = hidden;
            badge(&mut window, &mut sheet, &characters[character].name, hidden);
        }
        if visible != shown {
            shown = visible;
            window.set_visible(visible);
            painter.reset();
        }
        // Saklanırken balon yerini ele vermesin.
        let hiding = now >= rule_until && last_pose.is_some_and(|p| p.sink > 0.6);
        if !shown || hiding {
            messenger.hush();
        }
        // Anlatı sürüyorsa konuşmayı bitirmeden sıradaki söze geçer.
        if bubble_until.is_some_and(|t| now >= t)
            && let Some(text) = messenger.more()
        {
            bubble_until = Some(open_bubble(&mut bubble, text, px, py, scale, dpi, &world));
        }
        if bubble_until.is_some_and(|t| now >= t || !shown || hiding) {
            bubble_until = None;
            bubble.hide();
            inputs.push(Input::TalkEnd);
        }

        let mut wait = 250;
        if shown {
            brain.listening = panel.is_open();
            // Gizliyken biten seans, karakter görününce haber verilir.
            if focus.is_some_and(|t| now >= t) {
                focus = None;
                shout.push(Reaction::FocusDone);
                push_menu(&mut panel, &settings, hidden, autostart, &characters, character, inside.is_some());
            }
            brain.focusing = focus.is_some();
            panel.set_focusing(brain.focusing);
            let pose = brain.tick(dt, &world, &inputs, scale);
            match focus {
                Some(t) => {
                    let what = match nature {
                        Nature::Graceful => "Çay molasında",
                        Nature::Drowsy => "Ders çalışıyor",
                        _ => "Odakta",
                    };
                    panel.set_mood(&format!("{what}, {} dakika kaldı", (t - now).as_secs().div_ceil(60)));
                }
                None if pose.anim == Anim::Doll && let Some(t) = &characters[character].showing => panel.set_mood(t),
                None if nature == Nature::Stern && pose.anim == Anim::Doll => panel.set_mood("Yarıktan geçiyor"),
                None if nature == Nature::Drowsy && pose.anim == Anim::Doll => panel.set_mood("Yıldız haritasına bakıyor"),
                None if nature == Nature::Cheerful && pose.anim == Anim::Doll => panel.set_mood("Nilüfer açtırıyor"),
                None => panel.set_mood(mood(&pose)),
            }
            if let Some(i) = &mut inside
                && !i.found
            {
                i.found = true;
                shout.push(Reaction::Found);
            }
            let subject = brain.entering().or(match pose.event {
                Some(Event::Look(id) | Event::PickUp(id)) => Some(id),
                _ => None,
            });
            let subject = subject.and_then(|id| icons.find(id));
            for r in pose.reaction.into_iter().chain(shout) {
                effects.react(match r {
                    // Duygusunu belli etmez.
                    Reaction::Love | Reaction::Welcome | Reaction::Hello | Reaction::Doll if nature == Nature::Stern => Reaction::Poke,
                    r => r,
                });
                // Huyun gösteri sözleri kendi gösterisi olana uymaz.
                let own = r == Reaction::Doll && characters[character].show.is_some() && !messenger.knows(r);
                if bubble_until.is_none()
                    && !own
                    && let Some(text) = messenger.react(
                        r,
                        subject.map_or("", |i| i.name.as_str()),
                        asked.is_some_and(|t| now - t < Duration::from_secs(30))
                            && matches!(r, Reaction::GoIn | Reaction::Lift),
                        &settings,
                    )
                {
                    let until = open_bubble(&mut bubble, &text, pose.x, pose.y, scale, dpi, &world);
                    bubble_until = Some(until);
                }
            }
            if matches!(pose.reaction, Some(Reaction::SeekStart)) {
                rule_until = now + Duration::from_secs(4);
            }
            if matches!(pose.act, Act::Ride(Rise::Glide, k) if (0.2..0.92).contains(&k))
                && now - last_spark >= Duration::from_millis(45)
            {
                last_spark = now;
                effects.spark(pose.x, pose.y - 80.0 * scale, scale, painter.glide);
            }
            effects.update(dt, pose.sleeping);
            if let Some(f) = &mut log {
                use std::io::Write;
                if now - logged > Duration::from_millis(500) || pose.event.is_some() || pose.reaction.is_some() {
                    logged = now;
                    let _ = writeln!(
                        f,
                        "{:.2} x{:.0} y{:.0} {:?} {:?} {:?} sink{:.1} {:?} {:?} top{:?} muzik{} balon{}",
                        (now - begun).as_secs_f32(), pose.x, pose.y, pose.anim, pose.act, pose.folder.map(|f| f.t),
                        pose.sink, pose.event, pose.reaction, world.ball, world.music, bubble_until.is_some()
                    );
                }
            }
            match pose.event {
                Some(Event::Entered(id)) => {
                    asked = None;
                    desk.request_image(id);
                    if let Some(path) = icons.find(id).and_then(|i| i.folder.clone()) {
                        inside = Some(Inside {
                            path,
                            icon: id,
                            until: now + Duration::from_secs(300),
                            view: None,
                            covered: false,
                            found: false,
                        });
                        wiggle.at = now + Duration::from_secs(12);
                        effects.clear();
                        push_menu(&mut panel, &settings, hidden, autostart, &characters, character, true);
                    } else {
                        brain.appear_at(pose.x, pose.y);
                    }
                }
                Some(Event::PickUp(id)) => {
                    let wanted = asked.take().is_some();
                    desk.request_image(id);
                    if !plan_carry(&mut carrying, &desk, &icons, id, &pose, &world, now) {
                        if icons.find(id).is_some_and(|i| i.image.is_none()) {
                            carrying.waiting = Some((id, pose, now, wanted));
                        } else {
                            brain.let_go();
                            if wanted {
                                bubble_until = Some(open_bubble(&mut bubble, messages::NO_CELL, pose.x, pose.y, scale, dpi, &world));
                            }
                        }
                    }
                }
                Some(Event::Toss(_)) => match (&mut carrying.cargo, carrying.last) {
                    (Some(c), Some(p)) => c.toss(&p),
                    _ => carrying.cancel(),
                },
                Some(Event::Kick { vx, vy }) => {
                    if let Some(t) = &mut toy
                        && !t.ball.held
                    {
                        t.ball.throw(vx * scale, vy * scale);
                        effects.dust(t.ball.x, t.ball.y, scale, 0.5, 0.0);
                    }
                }
                Some(Event::Cut { dir }) => {
                    if let Some(t) = &mut toy
                        && !t.ball.held
                        && t.wait <= 0.0
                    {
                        effects.slash(t.ball.x, t.ball.y, scale, dir, painter.glide);
                        t.split((pose.x, pose.y), dir, scale, &world);
                    }
                }
                Some(Event::Bump { side, force }) => {
                    effects.bump(pose.x + side * 44.0 * scale, pose.y - 70.0 * scale, scale, side, force);
                    motion.poke(5.0 + 8.0 * force);
                }
                _ => {}
            }
            if let Some((id, pickup_pose, since, wanted)) = carrying.waiting {
                if brain.holding() != Some(id) {
                    carrying.waiting = None;
                } else {
                    icons = desk.snapshot();
                    if icons.find(id).is_some_and(|i| i.image.is_some()) {
                        carrying.waiting = None;
                        if !plan_carry(&mut carrying, &desk, &icons, id, &pickup_pose, &world, now) {
                            brain.let_go();
                            if wanted {
                                bubble_until = Some(open_bubble(&mut bubble, messages::NO_CELL, pickup_pose.x, pickup_pose.y, scale, dpi, &world));
                            }
                        }
                    } else if now - since >= Duration::from_millis(600) {
                        carrying.waiting = None;
                        brain.let_go();
                        if wanted {
                            bubble_until = Some(open_bubble(&mut bubble, messages::NO_CELL, pickup_pose.x, pickup_pose.y, scale, dpi, &world));
                        }
                    }
                }
            }
            if let Some(x) = carrying.advance(&desk, &icons, now) {
                late.push(Input::CarryTo(x));
            }
            let beat = ear.beats();
            if pose.act == Act::Dance && beat != beats && beat.is_multiple_of(2) {
                effects.note();
            }
            beats = beat;
            puffs.clear();
            let look = motion.update(dt, &pose, beat, scale, &mut puffs);
            for p in &puffs {
                match *p {
                    Puff::Land(k) => effects.dust(pose.x, pose.y, scale, k, 0.0),
                    Puff::Push => effects.dust(pose.x, pose.y, scale, 0.35, 0.0),
                    Puff::Step(dir) => effects.dust(pose.x - dir * 20.0 * scale, pose.y, scale, 0.12, dir),
                }
            }
            if matches!(pose.reaction, Some(Reaction::Poke | Reaction::Love | Reaction::Seen(_))) {
                motion.poke(5.0);
            }
            carrying.show(dt, &pose, &motion, scale, &mut effects);

            if let Some(r) = &pose.rope {
                paint_rope(&mut rope_canvas, r, pose.y - 78.0 * scale, (now - begun).as_secs_f32(), scale);
                rope.draw(rope_canvas.left, rope_canvas.top, rope_canvas.w, rope_canvas.h, &rope_canvas.px);
            } else {
                rope.hide();
            }
            if let Some(f) = pose.folder
                && icons.find(f.icon).is_some_and(|i| i.image.is_none())
            {
                desk.request_image(f.icon);
            }
            let folder = pose.folder.and_then(|f| {
                let i = icons.find(f.icon)?;
                Some((f, i.image.as_deref()?, icons.center(i.x, i.y)))
            });
            if let Some((f, _, c)) = folder {
                let unit = icons.side / scale;
                let scene = if f.leaving { leave_scene(f.t, unit) } else { enter_scene(f.t, unit) };
                if scene.burst && !burst {
                    effects.papers(c.0, c.1 - icons.side * 0.4, scale, 16);
                }
                burst = scene.burst;
            } else {
                burst = false;
            }
            let folder = folder.map(|(_, image, center)| FolderView { image, center, side: icons.side });
            wait = 33;
            if pose.rope.is_some() {
                wait = 16;
            }
            if painter.paint(&mut sheet, &pose, &look, folder, &effects, scale) {
                let c = &painter.canvas;
                window.draw(c.left, c.top, c.w, c.h, &c.px);
                wait = 16;
            }
            if bubble_until.is_some() && now >= rule_until {
                let (x, y) = head(pose.x, pose.y, scale);
                bubble.move_to(x, y, area_at(&world, pose.x, pose.y));
            }
            last_pose = Some(pose);
        } else if !inputs.is_empty() {
            last_pose = Some(brain.tick(0.0, &world, &inputs, scale));
        }
        if let Some(t) = &mut toy {
            wait = wait.min(16);
            if !brain.playing_ball() {
                effects.dust(t.ball.x, t.ball.y, scale, 0.8, 0.0);
                toy = None;
            } else {
                t.step(dt, &world);
            }
        }
        if carrying.cargo.is_some() || carrying.waiting.is_some() || carrying.pending.is_some() {
            wait = wait.min(16);
        }
        // Klasör kapalıyken içeride olduğunu arada bir kıpırtıyla belli eder.
        if let Some(i) = &inside
            && i.view.is_none()
            && !hidden
            && !fullscreen
        {
            if icons.find(i.icon).is_some_and(|ic| ic.image.is_none()) {
                desk.request_image(i.icon);
            }
            if wiggle.show(&icons, &world, i.icon, now) {
                wait = wait.min(16);
            }
        } else {
            wiggle.layer.hide();
        }

        if panel.is_open() || chat.busy() || deed.is_some() {
            wait = wait.min(if panel.rolling() { 16 } else { 50 });
        }
        pacer.wait(now, wait);
    }
}

/// Görünen simgeler. Pencereler ve simgeler değişmedikçe görünürlük yeniden sorulmaz.
#[derive(Default)]
struct Spots {
    list: Vec<IconSpot>,
    source: Arc<Snapshot>,
    stamp: u64,
    held: Option<isize>,
    at: Option<Instant>,
}

fn open_desktop(world: &World, x: f32, y: f32) -> bool {
    desktop::trial().is_some() || world.is_open_desktop(x, y)
}

impl Spots {
    /// Görünen simgeleri dünyaya ekler; üstlerinde durulabilir.
    fn add_to(&mut self, world: &mut World, icons: &Arc<Snapshot>, settings: &Settings, held: Option<isize>, now: Instant) {
        // Özette olmayan kaplamalar için saniyede bir yine bakılır.
        let fresh = self.at.is_some_and(|t| now - t < Duration::from_secs(1))
            && Arc::ptr_eq(&self.source, icons)
            && (self.stamp, self.held) == (world.stamp, held);
        if !fresh {
            let (cw, ch) = icons.cell;
            let open = |x: f32, y: f32| open_desktop(world, x, y);
            self.list.clear();
            self.list.extend(
                icons
                    .icons
                    .iter()
                    .filter(|i| Some(i.key) != held && open(i.x + cw * 0.4, i.y + ch * 0.3))
                    .map(|i| IconSpot {
                        id: i.key,
                        left: i.x,
                        right: i.x + icons.side.max(36.0),
                        y: icons.rim(i),
                        folder: i.folder.is_some(),
                    }),
            );
            (self.source, self.stamp, self.held, self.at) = (icons.clone(), world.stamp, held, Some(now));
        }
        world.can_carry = settings.touch_icons && !icons.auto_arrange;
        world.surfaces.extend(self.list.iter().map(|i| Surface { id: i.id, left: i.left, right: i.right, y: i.y }));
        world.icons.clone_from(&self.list);
    }
}

/// Karakter klasörün içindeyken dünyası, o klasörün açık penceresidir.
fn visit(i: &mut Inside, icons: &Snapshot, world: &mut World, brain: &mut Brain, at: (f32, f32), s: f32) {
    let open = icons.open.iter().find(|o| desktop::same_path(&o.path, &i.path));
    let now = open.and_then(|o| Some((o.view, world::view_rect(o.view)?)));
    // Sığmayacak kadar küçük pencerede görünmez.
    let now = now.filter(|(_, r)| r.right - r.left > 180.0 * s && r.bottom - r.top > 215.0 * s);
    let old = std::mem::replace(&mut i.view, now);
    let Some((view, r)) = now else { return };
    let mut at = at;
    match old {
        // Yer değiştirmesini `follow` işler.
        Some((v, o)) if v == view => i.view = Some((view, o)),
        _ => {
            // Pencerenin üstünden içine düşer.
            at = ((r.left + r.right) / 2.0, (r.bottom - 420.0 * s).max(r.top + 210.0 * s));
            brain.appear_at(at.0, at.1);
        }
    }
    let body = Rect {
        left: at.0 - 45.0 * s,
        top: at.1 - 190.0 * s,
        right: at.0 + 45.0 * s,
        bottom: at.1,
    };
    i.covered = world::covered(view, &body);
    world.icons.clear();
    world.can_carry = false;
}

/// Açık klasör penceresini her karede izler; sürüklenince içindeki karakter de sarsılır.
fn follow(i: &mut Inside, world: &mut World, brain: &mut Brain, dt: f32, s: f32) {
    let Some((view, o)) = i.view else {
        brain.room_gone();
        return;
    };
    // Kapandıysa sıradaki `visit` fark eder.
    let r = world::view_rect(view).unwrap_or(o);
    let (dl, dr) = (r.left - o.left, r.right - o.right);
    // Tek kenar oynadıysa taşınma değil boyutlandırmadır.
    let dx = if (dl - dr).abs() < 1.5 { dl } else { 0.0 };
    brain.room_moved(dx, r.bottom - o.bottom, dt, (r.left, r.right), s);
    i.view = Some((view, r));
    let floor = r.bottom - 4.0;
    world.areas = vec![Rect { bottom: floor, ..r }];
    world.surfaces = vec![Surface { id: 0, left: r.left, right: r.right, y: floor }];
}

/// İmlecin altındaki görünen klasör simgesi.
fn folder_under(icons: &Snapshot, world: &World, x: f32, y: f32) -> Option<isize> {
    let (cw, ch) = icons.cell;
    icons
        .icons
        .iter()
        .filter(|i| i.folder.is_some())
        .find(|i| x >= i.x && x <= i.x + cw * 0.8 && y >= i.y && y <= i.y + ch * 0.85)
        .filter(|_| open_desktop(world, x, y))
        .map(|i| i.key)
}

/// Varış hücresini seçer ve duvar kâğıdı örtüsünü ister. Yer yoksa `false`.
fn plan_carry(c: &mut Carrying, desk: &Desktop, icons: &Snapshot, id: isize, p: &Pose, world: &World, now: Instant) -> bool {
    let Some(i) = icons.find(id).filter(|i| i.image.is_some()) else { return false };
    let (cw, ch) = icons.cell;
    // Hücrenin dört köşesi de açık masaüstü olmalı.
    let seen = |x: f32, y: f32| {
        let (l, t) = (x - cw * 0.3, y - ch * 0.4);
        [(0.0, 0.05), (0.6, 0.05), (0.0, 0.9), (0.6, 0.9)]
            .iter()
            .all(|(u, v)| open_desktop(world, l + cw * u, t + ch * v))
    };
    let pick = (now.elapsed().subsec_nanos() ^ (p.x * 7919.0) as u32 ^ std::process::id()) as f32;
    let area = area_at(world, p.x, p.y);
    let Some((x, y)) = desktop::far_cell(icons, area, (i.x, i.y), &i.id, (pick * 0.618_034).fract(), seen) else {
        return false;
    };
    let side = (cw - icons.side) * 0.5;
    let left = (x - side).max(area.left);
    desk.ask_cover(&i.id, Rect { left, top: y.max(area.top), right: left + cw, bottom: (y + ch).min(area.bottom) });
    c.cancel();
    c.pending = Some((id, (x, y), now));
    true
}

impl Carrying {
    /// Örtü hazırsa simgeyi altına koyar ve resmini ele verir; götürüleceği x'i döndürür.
    fn advance(&mut self, desk: &Desktop, icons: &Snapshot, now: Instant) -> Option<f32> {
        let cover = desk.take_cover();
        let (id, to, since) = self.pending?;
        if now - since > Duration::from_secs(2) {
            self.cancel();
            return None;
        }
        let (cover, icon) = (cover?, icons.find(id)?);
        if cover.id != icon.id {
            return None;
        }
        self.pending = None;
        let from = icons.center(icon.x, icon.y);
        let dest = icons.center(to.0, to.1);
        if cover.image.w > 0 {
            self.cover.draw(cover.left, cover.top, cover.image.w, cover.image.h, &cover.image.px);
        }
        desk.move_icon(&icon.id, to.0, to.1);
        self.cargo = Some(Cargo::new(id, icon.image.clone()?, from, dest, icons.side));
        Some(dest.0)
    }

    fn show(&mut self, dt: f32, pose: &Pose, motion: &Motion, scale: f32, effects: &mut Effects) {
        let Some(c) = &mut self.cargo else { return };
        let head = (pose.x, pose.y - 186.0 * scale);
        let (place, moment) = c.step(dt, head, motion.speed(), 1.35);
        paint_image(&mut self.canvas, &c.image, &place);
        self.layer.draw(self.canvas.left, self.canvas.top, self.canvas.w, self.canvas.h, &self.canvas.px);
        self.last = Some(place);
        match moment {
            Moment::Going => {}
            Moment::Landed => {
                self.cover.hide();
                effects.dust(place.x, place.y + place.side * 0.4, scale, 0.9, 0.0);
            }
            Moment::Done => self.cancel(),
        }
    }
}

impl Toy {
    fn new(from: (f32, f32), scale: f32, world: &World) -> Result<Toy, String> {
        let r = 30.0 * scale;
        let a = area_at(world, from.0, from.1);
        // Boş tarafa, yukarıdan düşer.
        let dir = if from.0 > (a.left + a.right) / 2.0 { -1.0 } else { 1.0 };
        let mut ball = Ball::new(from.0 + dir * 260.0 * scale, (from.1 - 520.0 * scale).max(a.top + r), r);
        ball.throw(dir * 160.0 * scale, 0.0);
        Ok(Toy {
            ball,
            layer: Overlay::new(Layer::Touchable)?,
            canvas: Canvas::default(),
            image: ball_image((r * 2.0).round().max(8.0) as i32 * 2),
            hand: None,
            pressed: false,
            halves: Vec::new(),
            wait: 0.0,
        })
    }

    /// Topu ikiye ayırır; yenisi biraz sonra yukarıdan düşer.
    fn split(&mut self, from: (f32, f32), dir: f32, scale: f32, world: &World) {
        self.halves = Half::pair(&self.ball, &self.image, dir, scale)
            .into_iter()
            .filter_map(|h| Some((h, Overlay::new(Layer::Above).ok()?, Canvas::default())))
            .collect();
        self.layer.hide();
        self.wait = 1.4;
        let (r, a) = (self.ball.r, area_at(world, from.0, from.1));
        // Savrulduğu tarafın tersine değil, daha geniş olan yana düşer.
        let side = if from.0 > (a.left + a.right) / 2.0 { -1.0 } else { 1.0 };
        self.ball = Ball::new(from.0 + side * 300.0 * scale, (from.1 - 520.0 * scale).max(a.top + r), r);
        self.ball.throw(side * 120.0 * scale, 0.0);
        (self.hand, self.pressed) = (None, window::left_button());
    }

    fn step(&mut self, dt: f32, world: &World) {
        self.halves.retain_mut(|(h, layer, canvas)| {
            let Some(place) = h.step(dt, world) else { return false };
            paint_image(canvas, &h.image, &place);
            layer.draw(canvas.left, canvas.top, canvas.w, canvas.h, &canvas.px);
            true
        });
        if self.wait > 0.0 {
            self.wait -= dt;
            return;
        }
        let down = window::left_button();
        let at = window::cursor();
        if down && !self.pressed && self.layer.under_cursor() {
            self.hand = Some((at, (0.0, 0.0)));
            self.ball.held = true;
        }
        self.pressed = down;
        if let Some((old, v)) = &mut self.hand {
            if dt > 0.0 {
                let k = (dt * 18.0).min(1.0);
                v.0 += ((at.0 - old.0) / dt - v.0) * k;
                v.1 += ((at.1 - old.1) / dt - v.1) * k;
            }
            *old = at;
            (self.ball.x, self.ball.y) = at;
            if !down {
                let v = *v;
                self.hand = None;
                self.ball.throw(v.0, v.1);
            }
        }
        self.ball.step(dt, world);
        let b = &self.ball;
        let place = Placed { x: b.x, y: b.y, side: b.r * 2.0, squash: b.squash.x.clamp(-0.25, 0.4), angle: b.angle };
        paint_image(&mut self.canvas, &self.image, &place);
        self.layer.draw(self.canvas.left, self.canvas.top, self.canvas.w, self.canvas.h, &self.canvas.px);
    }
}

/// İçinde karakter varken klasör simgesinin kıpırdaması.
struct Wiggle {
    layer: Overlay,
    canvas: Canvas,
    at: Instant,
}

impl Wiggle {
    fn show(&mut self, icons: &Snapshot, world: &World, id: isize, now: Instant) -> bool {
        const SECS: f32 = 1.1;
        if now < self.at {
            return false;
        }
        let t = (now - self.at).as_secs_f32();
        let icon = icons.find(id).filter(|i| open_desktop(world, i.x + icons.side * 0.5, i.y + icons.side * 0.5));
        let (Some(i), true) = (icon, t < SECS) else {
            self.layer.hide();
            self.at = now + Duration::from_secs(24);
            return false;
        };
        let Some(image) = &i.image else { return false };
        let k = t / SECS;
        let (x, y) = icons.center(i.x, i.y);
        let swell = (k * std::f32::consts::PI).sin();
        let place = Placed {
            x,
            y,
            side: icons.side * (1.0 + 0.28 * swell),
            squash: 0.10 * swell * (k * 19.0).sin(),
            angle: 0.16 * swell * (k * 26.0).sin(),
        };
        paint_image(&mut self.canvas, image, &place);
        self.layer.draw(self.canvas.left, self.canvas.top, self.canvas.w, self.canvas.h, &self.canvas.px);
        true
    }
}

fn head(x: f32, y: f32, scale: f32) -> (i32, i32) {
    (x.round() as i32, (y - 204.0 * scale).round() as i32)
}

fn open_bubble(
    bubble: &mut Bubble,
    text: &str,
    x: f32,
    y: f32,
    scale: f32,
    dpi: f32,
    world: &World,
) -> Instant {
    let (hx, hy) = head(x, y, scale);
    bubble.show(text, hx, hy, dpi, area_at(world, x, y));
    let secs = (3.0 + text.chars().count() as f32 * 0.08).min(10.0);
    Instant::now() + Duration::from_secs_f32(secs)
}

fn area_at(world: &World, x: f32, y: f32) -> Rect {
    let distance = |r: &Rect| {
        let dx = (r.left - x).max(x - r.right).max(0.0);
        let dy = (r.top - y).max(y - r.bottom).max(0.0);
        dx * dx + dy * dy
    };
    world
        .areas
        .iter()
        .copied()
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))
        .unwrap_or(Rect { left: 0.0, top: 0.0, right: 1280.0, bottom: 720.0 })
}

/// Panelin arkasından bakan karakterin kareleri: biri açık, biri kapalı göz.
fn portrait(panel: &mut Panel, sheet: &mut Sheet, c: &Character, dpi: f32) {
    let k = Panel::portrait_scale(dpi);
    let mut copy = |anim, frame| {
        let (w, h, px) = sheet.frame(anim, frame, k);
        (w, h, px.to_vec())
    };
    let frames = vec![copy(Anim::Idle, 0), copy(Anim::Sit, 3)];
    panel.set_character(&c.name, frames);
}

/// Ne yaptığı; panelde yazar, sohbette de bilinir.
fn mood(p: &Pose) -> &'static str {
    match p.act {
        _ if p.size == 0.0 => "Bir klasörün içinde",
        _ if p.folder.is_some() => "Klasörle uğraşıyor",
        _ if p.sink > 0.0 => "Saklanıyor",
        _ if p.sleeping => "Uyuyor",
        Act::Sleep => "Uyuyor",
        Act::Walk => "Dolaşıyor",
        Act::Run => "Koşuyor",
        Act::Crouch(_) | Act::Air => "Havada",
        Act::Dance => "Dans ediyor",
        Act::Tumble(_) => "Duvarlara çarpıyor",
        Act::Held => "Elinde sallanıyor",
        Act::Throw(_) | Act::Climb(_) => "İpe tırmanıyor",
        Act::Ride(Rise::Glide, _) => "Uçuyor",
        Act::Ride(Rise::Steps, _) => "Su dalgasında sekiyor",
        Act::Ride(..) => "Bulutla süzülüyor",
        Act::Toss(_) => "Bir simge fırlatıyor",
        Act::Lunge(_) => "Oyun oynuyor",
        Act::Stand => match p.anim {
            Anim::Sit => "Dinleniyor",
            Anim::Think => "Bir şey düşünüyor",
            Anim::Doll => "Oyuncağıyla oynuyor",
            Anim::Play => "Oyun oynuyor",
            _ => "Etrafa bakınıyor",
        },
    }
}

fn menu_state(s: &Settings, hidden: bool, autostart: bool, characters: &[Character], character: usize, inside: bool) -> MenuState {
    MenuState {
        quiet: s.quiet,
        hidden,
        size: s.size,
        autostart,
        pinned: system::pinned(),
        characters: characters.iter().map(|c| c.name.clone()).collect(),
        character,
        touch_icons: s.touch_icons,
        nature: characters[character].nature,
        show: characters[character].show.clone(),
        // Panele ayrıca bildirilir (`set_focusing`).
        focusing: false,
        inside,
        chat: s.chat,
    }
}

fn push_menu(
    panel: &mut Panel,
    s: &Settings,
    hidden: bool,
    autostart: bool,
    characters: &[Character],
    character: usize,
    inside: bool,
) {
    panel.set_state(menu_state(s, hidden, autostart, characters, character, inside));
}

/// Tek dosyalık paket: karakterleri kullanıcının uygulama klasörüne açar.
#[cfg(feature = "paket")]
fn app_dir() -> Result<PathBuf, String> {
    macro_rules! pets {
        ($($id:literal),*) => {
            [$((
                $id,
                include_bytes!(concat!("../karakter/", $id, "/pet.json")).as_slice(),
                include_bytes!(concat!("../karakter/", $id, "/spritesheet.png")).as_slice(),
            )),*]
        };
    }
    let home = system::data_dir().ok_or("Kullanıcı klasörü bulunamadı.")?;
    let write = || -> std::io::Result<()> {
        for (id, pet, sheet) in pets!("chiori", "layla", "nilou", "saber", "skirk") {
            let dir = home.join("karakter").join(id);
            std::fs::create_dir_all(&dir)?;
            for (name, data) in [("pet.json", pet), ("spritesheet.png", sheet)] {
                let path = dir.join(name);
                // Yarım kalmış veya eski sürümden kalma dosya yenilenir.
                if std::fs::read(&path).ok().as_deref() != Some(data) {
                    std::fs::write(&path, data)?;
                }
            }
        }
        Ok(())
    };
    write().map_err(|e| format!("Karakter dosyaları açılamadı ({}): {e}", home.display()))?;
    Ok(home)
}

/// `karakter` klasörünü exe'nin yanında, geliştirirken üst klasörlerde arar.
#[cfg(not(feature = "paket"))]
fn app_dir() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    exe.ancestors()
        .skip(1)
        .take(5)
        .find(|d| d.join("karakter").is_dir())
        .map(std::path::Path::to_path_buf)
        .ok_or_else(|| "Programın yanında \"karakter\" klasörü bulunamadı.".into())
}

/// Tepsi simgesi: karakterin yüzü, gizliyken soluk.
fn badge(window: &mut PetWindow, sheet: &mut Sheet, name: &str, hidden: bool) {
    let mut px = sprite::face(sheet, ICON as usize);
    if hidden {
        fade(&mut px);
    }
    let click = if hidden { "açmak için tıkla" } else { "kapatmak için tıkla" };
    window.set_icon(ICON, &px, &format!("{name}: {click}\nMenü: sağ tık"));
}

/// Düz alfalı BGRA'yı griye çevirip soldurur.
fn fade(px: &mut [u8]) {
    for p in px.as_chunks_mut::<4>().0 {
        let gray = (u32::from(p[0]) * 29 + u32::from(p[1]) * 150 + u32::from(p[2]) * 77) / 256;
        *p = [gray as u8, gray as u8, gray as u8, (u32::from(p[3]) * 3 / 5) as u8];
    }
}
