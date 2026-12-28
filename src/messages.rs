//! Ne zaman, ne söyleneceği.

use std::collections::VecDeque;
use std::time::Instant;

#[cfg(windows)]
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
#[cfg(windows)]
use windows::Win32::System::SystemInformation::GetTickCount;
#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

use crate::settings::{Exam, Settings};
use crate::types::{Nature, Reaction};
use crate::voices::{self, Topic};

const BREAK_MINUTES: u32 = 50;
/// Mola yaklaşırken sohbet bekletilir ki saatlik hak molaya kalsın.
const HOLD_MINUTES: u32 = 30;
const LOW_BATTERY: u8 = 20;
const GREETING_WINDOW: f64 = 120.0;
const MEMORY: usize = 30;

const MORNING: &[&str] = &[
    "Günaydın! Bugün de buralardayım.",
    "Günaydın. Önce bir bardak su, sonra dünya.",
    "Sabah sabah selam! Güne ufak bir işle başlayalım mı?",
    "Günaydın! Gözler açıldıysa başlayabiliriz.",
];
const DAY: &[&str] = &[
    "Selam! Ben geldim, sen işine bak.",
    "Merhaba! Köşede takılıyorum, bir şey olursa buradayım.",
    "Selam. Bugün sırada ne var?",
    "Merhaba! Kolay gelsin.",
];
const EVENING: &[&str] = &[
    "İyi akşamlar! Günün nasıl geçti?",
    "Akşam oldu, selam. Acele etmeden devam.",
    "İyi akşamlar. Çayın varsa tadından yenmez.",
    "Selam! Akşam mesaisine eşlik edeyim.",
];
const LATE_GREETING: &[&str] = &[
    "Bu saatte selam! Çok uzatmayalım, olur mu?",
    "Gece gece merhaba. Sessizce eşlik ederim.",
    "Selam. Saat geç, kısa bir iş olsun bu.",
];
const NIGHT: &[&str] = &[
    "Saat epey geç oldu. Uyku da derse dahil.",
    "Gece yarısını geçtik. Yatağın seni soruyor.",
    "Bu saatte çözülmeyen soru sabah çözülebilir.",
    "Kaydet ve kapat fikri sana da hoş gelmiyor mu?",
    "Geç oldu. Yarınki sen teşekkür eder, yat.",
    "Gözlerin dinlensin artık, ekran kaçmıyor.",
];
const BREAK: &[&str] = &[
    "Uzun zamandır aralıksızsın. Beş dakika ayaklan.",
    "Mola vakti! Kalk, gerin, su iç, geri gel.",
    "Gözlerine bir iyilik yap, biraz uzağa bak.",
    "Sandalye seni fazla sahiplendi. Bir tur at.",
    "Kısa bir ara? Döndüğünde ben yine buradayım.",
    "Omuzlarını indir, derin bir nefes al. Mola!",
];
const BATTERY: &[&str] = &[
    "Pil %{} kaldı. Şarj aletini bulsak iyi olur.",
    "Pil %{} seviyesinde. Priz arama vakti.",
    "Elektronlar azalıyor: %{}. Fişe takar mısın?",
    "%{} pil kaldı. Kaydetmeyi de unutma.",
];
const EXAM_FAR: &[&str] = &[
    "{ad}: {n} gün kaldı. Azar azar ilerleyelim.",
    "{ad} için {n} gün var. Bugün küçük bir konu?",
    "Takvime baktım: {ad}, {n} gün sonra.",
];
const EXAM_TOMORROW: &[&str] = &[
    "Yarın {ad} var. Kısa tekrar, erken uyku.",
    "{ad} yarın. Hesap makinesini unutma.",
];
const EXAM_TODAY: &[&str] = &[
    "Bugün {ad} günü. Sakin ol, başarılar!",
    "{ad} bugün. Soruyu iki kez oku, kolay gelsin!",
];
const CHAT: &[&str] = &[
    "Bir şey yapmana gerek yok, öylesine uğradım.",
    "Su içtin mi? Sadece soruyorum.",
    "Sırtını bir dikleştir, ben görmemiş olayım.",
    "Direnç renk kodlarını say desem kaçıncıda takılırsın?",
    "Devre çalışmıyorsa önce beslemeye bak.",
    "Toprak hattı: unutulunca kendini hatırlatan şey.",
    "Lehim dumanı teneffüs etmeyelim, pencereyi aç.",
    "Ölçmeden tahmin yürütmek de bir hobi tabii.",
    "Kondansatör gibisin: biraz dolman lazım. Atıştır.",
    "Birimleri yazmayı unutma, küçük puanlar orada saklı.",
    "Zor soruyu parçalara böl, birer birer gelsinler.",
    "Bugün bir şeyi anladıysan, o gün boşa gitmemiştir.",
    "Takıldıysan sorunu yüksek sesle anlat, dinlerim.",
    "Masadaki bardak kaçıncı günündeymiş, bir bak.",
    "Dosyanın adı yine son_son2 olmasın.",
    "Kaydet tuşuna bir basıver, içim rahatlasın.",
    "Açık sekmeleri sayayım mı? Neyse, saymayayım.",
    "Küçük bir esneme kimseye zarar vermez.",
    "Ben şuraya biraz tüneyeyim.",
    "Sessizce eşlik ediyorum. Çok sessiz değil gerçi.",
    "Bugün kendine de iyi davran, olur mu?",
    "Aklındaki o küçük işi şimdi yapsan bitiverir.",
    "Yirmi beş dakika odak, sonra ödül. Anlaştık mı?",
    "Hata mesajını sonuna kadar okumak bazen mucize.",
    "Simülasyonda çalışan devre, gerçekte nazlanabilir.",
    "Breadboard'da gevşek kablo: klasik şüpheli.",
    "Multimetrenin pili de ölçülmek ister bazen.",
    "Ohm yasası hâlâ yürürlükte, içim rahat.",
    "Bir kablonun yerini değiştirdiysen not al.",
    "Datasheet uzun ama cevap genelde içinde.",
    "Kulaklık sesi çok açık olmasın, kulak lazım.",
    "Arada pencereden dışarı bakmak bedava.",
    "Canın sıkılırsa bana tıkla, oyalanırız.",
    "Güzel bir şarkı aç, işler daha kolay akar.",
    "Yapılacaklardan en küçüğünü seçip silelim.",
    "Her şeyi bugün bitirmek zorunda değilsin.",
    "Not tutarsan gelecekteki sen çok sevinecek.",
    "Kahve mi çay mı? Ben tarafsızım.",
    "Masayı azıcık toplasak? Sadece bir fikir.",
    "Aynı satıra beş dakikadır bakıyorsan ara ver.",
    "Sinyal de insan da biraz gürültü kaldırır.",
    "Bir arkadaşına selam yazmak da iyi gelir.",
    "Ufak ilerleme de ilerlemedir, küçümseme.",
    "Ben gezerim, sen çalışırsın. Adil paylaşım.",
    "Ayakların uyuşmadan bir kıpırda istersen.",
    "Kolay gelsin, buradayım.",
    "Frekansımız tutuyor mu? Bence fena değil.",
    "Sigortan atmadan biraz yavaşla.",
];

const LOVE: &[&str] = &[
    "Hoşuma gitti, biraz daha.",
    "Tamam, bugün iyi günümdeyim.",
    "Saçım bozulacak ama değer.",
    "Bir dakika daha böyle kalabiliriz.",
];
const POKE: &[&str] = &["Efendim?", "Buradayım!", "Bir şey mi oldu?", "Dinliyorum."];
const ANNOYED: &[&str] = &[
    "Tamam tamam, anladım!",
    "Bu kadar dürtmek yeter, kaçtım.",
    "Ben düğme değilim!",
];
const DIZZY: &[&str] = &[
    "Dünya dönüyor... dur biraz.",
    "Yer neredeydi?",
    "Bir daha sallamadan önce haber ver.",
];
const STARTLED: &[&str] = &["Ay! O neydi?", "Fare mi geçti az önce?", "Yavaş, ödüm koptu!"];
const WOKEN: &[&str] = &["Hı? Uyumuyordum ki.", "Beş dakika daha...", "Kalktım, kalktım."];
const CURIOUS: &[&str] = &["Yeni bir pencere mi?", "Bu da ne açıldı?", "Şunun üstüne çıkılır mı?"];
const HELLO: &[&str] = &["Selam!", "Geldim.", "Bana mı bakıyorsun?", "Merhaba, buradayım."];
const GAME_START: &[&str] = &["Kaç bakalım!", "Üç, iki, bir... geliyorum!", "Fareni saklasan iyi olur."];
const GAME_LOST: &[&str] = &[
    "Hiç yakalayamadım. Rövanş isterim!",
    "Çok hızlıydın, bu tur senin.",
];
const GAME_WON: &[&str] = &["{n} kez yakaladım. Bir daha?", "Skor: {n} yakalama. Yoruldum!"];
const WELCOME: &[&str] = &["Hoş geldin! Yokluğunda nöbetteydim.", "Döndün! Kaldığımız yerden.", "Oh, sıkılmaya başlamıştım."];
const CHARGE_ON: &[&str] = &["Şarj başladı, içimiz rahat.", "Fiş takıldı. Enerji geliyor!"];
const CHARGE_OFF: &[&str] = &["Fiş çekildi, pildeyiz.", "Kablosuz hayata geçtik."];
const TREAT: &[&str] = &["Kurabiye! Paylaşmam ama.", "Tam zamanında geldi.", "Kırıntılar klavyeye gitmez, söz."];
const SLEEPY: &[&str] = &["Biraz kestiriyorum.", "İyi geceler, gürültü yapma."];

const INSPECT: &[&str] = &[
    "“{ad}” ne acaba?",
    "“{ad}”... ne zamandır burada bu?",
    "“{ad}” ilgimi çekti, bir bakayım.",
    "Bunun adı “{ad}” imiş. Not aldım.",
];
const LIFT: &[&str] = &["“{ad}” bir de şurada dursun.", "“{ad}” taşınıyor, yol verin!"];
const GO_IN: &[&str] = &["“{ad}” klasörüne bakıp geliyorum.", "“{ad}” içinde ne var ki? Giriyorum."];
const FOUND: &[&str] = &["Beni buldun!", "Ah, geldin. Burayı geziyordum.", "İçerisi sandığımdan düzenliymiş."];
const BACK: &[&str] = &["Döndüm, içeride kaybolmadım.", "Çıktım. Güzel klasörmüş."];
const MUSIC: &[&str] = &["Bu ritim bana göre!", "Ses gelince ayaklarım durmuyor.", "Dans molası! İstersen eşlik et."];
const BALL_START: &[&str] = &["Top bende! Fareyle tutup fırlatabilirsin.", "Hadi, bana bir pas at!"];
const BALL_OVER: &[&str] = &["{n} kez vurdum. Nefesim bitti!", "Maç bitti: {n} vuruş. İyi oyundu."];
const SEEK_START: &[&str] = &["Saklanıyorum! Başımı görünce bana tıkla.", "Altmış saniyen var, bul beni!"];
const SEEN: &[&str] = &["{n} saniyede buldun. Gözün keskin!", "Yakalandım! {n} saniye dayanabildim."];
const UNSEEN: &[&str] = &["Bulamadın! Tam buradaydım.", "Süre doldu, saklambaç ustası benim."];
const FOCUS_START: &[&str] = &["Yirmi beş dakika. Başla.", "Süre işliyor. Tek iş, tek hedef.", "Telefonu kenara koy. Başlıyoruz."];
const FOCUS_DONE: &[&str] = &["Süre doldu. İyi dayandın, beş dakika ara.", "Yirmi beş dakika tamam. Kalk, nefes al.", "Bitti. Bugün bir adım öndesin."];
const FOCUS_CUT: &[&str] = &["Yarıda kaldı. Hazır olunca yine dene.", "Bıraktık. Sebebini sen biliyorsun."];
const TRAINED: &[&str] = &["Bir seri daha bitti.", "Duruşum kaydı. Yarın düzeltirim.", "Tekrar, tekrar. Kısa yolu yok.", "Isındım. Sıra sende."];

pub const NO_CELL: &str = "Simgeyi koyacak görünür bir boşluk bulamadım.";
pub const NO_FOLDER: &str = "Masaüstünde görebildiğim klasör yok. Pencereleri küçültür müsün?";
pub const NO_ICON: &str = "Masaüstünde görebildiğim simge yok. Pencereleri küçültür müsün?";
pub const CANT_CARRY: &str = "Simgeleri taşıyamam: ya izin kapalı ya da Windows onları kendisi diziyor.";

/// Kendiliğinden gelen tepkilerin ve kullanıcının başlattıklarının cümle aralığı (sn).
const AUTO_GAP: f64 = 120.0;
const TOUCH_GAP: f64 = 12.0;

/// Kendiliğinden söylediği sözlerin bu kadarı saatle ilgili.
const CLOCK_SHARE: f64 = 0.35;
/// Bu kadarı da üç sözlük küçük bir anlatı.
const STORY_SHARE: f64 = 0.12;

const DAYS: [&str; 7] = ["Pazartesi", "Salı", "Çarşamba", "Perşembe", "Cuma", "Cumartesi", "Pazar"];
const MONTHS: [&str; 12] = [
    "Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim", "Kasım", "Aralık",
];

/// Bilgisayarın saati, sohbet için: "28 Aralık 2026 Pazartesi, saat 19:08".
pub fn clock() -> String {
    clock_text(jiff::Zoned::now().datetime())
}

fn clock_text(t: jiff::civil::DateTime) -> String {
    let day = DAYS[t.weekday().to_monday_zero_offset() as usize];
    let month = MONTHS[t.month() as usize - 1];
    format!("{} {month} {} {day}, saat {:02}:{:02}", t.day(), t.year(), t.hour(), t.minute())
}

pub struct Facts {
    pub hour: u8,
    pub minute: u8,
    pub today: String,
    /// (yüzde, şarjda)
    pub battery: Option<(u8, bool)>,
    pub active_minutes: u32,
}

pub fn read_facts(active_minutes: u32) -> Facts {
    let now = jiff::Zoned::now();
    let battery = battery();
    Facts {
        hour: now.hour() as u8,
        minute: now.minute() as u8,
        today: now.date().to_string(),
        battery,
        active_minutes,
    }
}

/// (yüzde, şarjda); pil yoksa boş.
#[cfg(windows)]
fn battery() -> Option<(u8, bool)> {
    let mut p = SYSTEM_POWER_STATUS::default();
    // BatteryFlag 128: pil yok; 255: bilinmiyor.
    (unsafe { GetSystemPowerStatus(&mut p) }.is_ok()
        && p.BatteryFlag != 255
        && p.BatteryFlag & 128 == 0
        && p.BatteryLifePercent <= 100)
        .then_some((p.BatteryLifePercent, p.ACLineStatus == 1))
}

#[cfg(not(windows))]
fn battery() -> Option<(u8, bool)> {
    let read = |p: &std::path::Path, name: &str| std::fs::read_to_string(p.join(name)).ok().map(|s| s.trim().to_string());
    std::fs::read_dir("/sys/class/power_supply").ok()?.flatten().map(|e| e.path()).find_map(|p| {
        // Kablosuz fare ve kulaklık da pil olarak görünür.
        if read(&p, "type")? != "Battery" || read(&p, "scope").as_deref() == Some("Device") {
            return None;
        }
        let level = read(&p, "capacity")?.parse::<u8>().ok()?.min(100);
        Some((level, read(&p, "status")? != "Discharging"))
    })
}

#[cfg(not(windows))]
pub fn idle_seconds() -> u32 {
    crate::x11::idle_seconds()
}

/// Son klavye/fare girişinden beri geçen saniye.
#[cfg(windows)]
pub fn idle_seconds() -> u32 {
    let mut info = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    unsafe {
        if GetLastInputInfo(&mut info).as_bool() {
            GetTickCount().wrapping_sub(info.dwTime) / 1000
        } else {
            0
        }
    }
}

pub struct Messenger {
    rng: u64,
    /// Açılıştan beri saniye.
    now: f64,
    started: Instant,
    greet_at: f64,
    greeted: bool,
    last_sent: Option<f64>,
    next_at: f64,
    recent: VecDeque<String>,
    break_told: bool,
    battery_told: bool,
    night_told: String,
    exam_told: String,
    reacted_at: Option<f64>,
    /// Arka arkaya söylenecek sözlerin kalanı.
    queue: VecDeque<&'static str>,
    /// Karakterin klasör adı ve huyu; cümleler bunlara göre seçilir.
    id: String,
    nature: Nature,
}

impl Messenger {
    pub fn new(seed: u64) -> Self {
        let mut m = Messenger {
            rng: seed,
            now: 0.0,
            started: Instant::now(),
            greet_at: 0.0,
            greeted: false,
            last_sent: None,
            next_at: 0.0,
            recent: VecDeque::new(),
            break_told: false,
            battery_told: false,
            night_told: String::new(),
            exam_told: String::new(),
            reacted_at: None,
            queue: VecDeque::new(),
            id: String::new(),
            nature: Nature::Plain,
        };
        m.greet_at = 4.0 + 4.0 * m.unit();
        m
    }

    /// Konuşan karakter değişti.
    pub fn meet(&mut self, id: &str, nature: Nature) {
        (self.id, self.nature) = (id.into(), nature);
        self.hush();
    }

    /// Anlatının kalanından vazgeçer.
    pub fn hush(&mut self) {
        self.queue.clear();
    }

    /// Anlatı sürüyorsa sıradaki söz.
    pub fn more(&mut self) -> Option<&'static str> {
        self.queue.pop_front()
    }

    fn lines(&self, t: Topic) -> Vec<&'static str> {
        voices::pool(&self.id, self.nature, t)
    }

    /// Karakterin kendi sözlerinden biri; yoksa ortak havuzdan.
    fn say(&mut self, t: Topic, common: &'static [&'static str]) -> String {
        let own = self.lines(t);
        self.pick(if own.is_empty() { common } else { &own })
    }

    /// Karakter bu tepki için kendi sözüne sahip mi.
    pub fn knows(&self, r: Reaction) -> bool {
        !self.lines(Topic::React(r)).is_empty()
    }

    /// Kapanırken; sözü yoksa boş.
    pub fn farewell(&mut self) -> Option<String> {
        self.hush();
        let own = self.lines(Topic::Farewell);
        (!own.is_empty()).then(|| self.pick(&own))
    }

    /// Kendiliğinden veya "Bir şey söyle" ile: bazen saate bakar, bazen kısa bir şey anlatır.
    fn talk(&mut self, f: &Facts) -> String {
        self.hush();
        let roll = self.unit();
        if roll < CLOCK_SHARE
            && let Some(text) = self.about_time(f)
        {
            return text;
        }
        if roll > 1.0 - STORY_SHARE
            && let Some([first, rest @ ..]) = voices::script(&self.id).map(|s| s.sequence.as_slice())
            && !self.recent.contains(first)
        {
            self.queue.extend(rest.iter().map(String::as_str));
            return first.clone();
        }
        self.say(Topic::Chat, CHAT)
    }

    /// Saate dair henüz söylenmemiş bir söz.
    fn about_time(&mut self, f: &Facts) -> Option<String> {
        let own = self.lines(Topic::at(f.hour));
        if own.iter().all(|t| self.recent.iter().any(|r| r == t)) {
            return None;
        }
        let template = self.pick(&own);
        self.remember(&template);
        Some(template.replace("{saat}", &format!("{:02}:{:02}", f.hour, f.minute)))
    }

    /// `elapsed_secs`: önceki saniyelik adımdan beri geçen süre.
    pub fn poll(&mut self, elapsed_secs: f64, s: &Settings, f: &Facts) -> Option<String> {
        // Karakter meşgulken `poll` çağrılmıyor; o süre de gerçek saatten sayılır.
        let real = self.started.elapsed().as_secs_f64();
        self.now = (self.now + elapsed_secs.max(0.0)).max(real);
        let now = self.now;
        self.rearm(f);
        let rate = s.messages_per_hour as f64;
        if s.quiet || rate.is_nan() || rate <= 0.0 {
            return None;
        }
        let gap = 3600.0 / rate;

        if !self.greeted {
            if now <= GREETING_WINDOW {
                if now < self.greet_at {
                    return None;
                }
                let text = self.greeting(f);
                return Some(self.sent(text, gap));
            }
            // Açılışta sessizdeydi; geç kalmış selam verme.
            self.greeted = true;
            self.next_at = now + gap * 0.25 * self.unit();
        }

        // Saatlik sınır: öncelikli mesajlar da bunu aşamaz.
        if self.last_sent.is_some_and(|t| now - t < gap) {
            return None;
        }
        if let Some(text) = self.urgent(f) {
            return Some(self.sent(text, gap));
        }
        if now < self.next_at {
            return None;
        }
        if let Some(text) = self.daily(s, f) {
            return Some(self.sent(text, gap));
        }
        if (HOLD_MINUTES..BREAK_MINUTES).contains(&f.active_minutes) {
            return None;
        }
        let text = self.talk(f);
        Some(self.sent(text, gap))
    }

    /// Menüden istenen mesaj; sessiz mod ve saatlik sınır uygulanmaz.
    pub fn say_now(&mut self, s: &Settings, f: &Facts) -> String {
        self.rearm(f);
        self.hush();
        let text = match self.urgent(f).or_else(|| self.daily(s, f)) {
            Some(t) => t,
            None => self.talk(f),
        };
        self.greeted = true;
        self.next_at = self.next_at.max(self.now + 300.0);
        self.remember(&text);
        text
    }

    /// Menüden istenen kombin, dize veya öğüt.
    pub fn tell(&mut self) -> String {
        self.hush();
        let text = self.say(Topic::Tell, CHAT);
        self.remember(&text);
        text
    }

    /// Tepkiye eşlik eden kısa cümle. Sessiz modda yalnız istenen oyunun sonucu söylenir.
    /// `name`: ilgili simgenin adı. `asked`: kullanıcı menüden istedi.
    pub fn react(&mut self, r: Reaction, name: &str, asked: bool, s: &Settings) -> Option<String> {
        // Boş havuz: yalnız o an için kendi sözü olan karakter konuşur.
        let (common, chance, gap): (&'static [&'static str], f64, f64) = match r {
            Reaction::Love => (LOVE, 0.5, TOUCH_GAP),
            Reaction::Poke => (POKE, 0.4, TOUCH_GAP),
            Reaction::Annoyed => (ANNOYED, 1.0, TOUCH_GAP * 0.5),
            Reaction::Dizzy => (DIZZY, 0.8, TOUCH_GAP),
            Reaction::Woken => (WOKEN, 1.0, TOUCH_GAP),
            Reaction::Treat => (TREAT, 1.0, 0.0),
            Reaction::Sleepy => (SLEEPY, 1.0, 0.0),
            Reaction::GameStart => (GAME_START, 1.0, 0.0),
            Reaction::GameOver(0) => (GAME_LOST, 1.0, 0.0),
            Reaction::GameOver(_) => (GAME_WON, 1.0, 0.0),
            Reaction::Caught => (&[], 0.4, TOUCH_GAP),
            Reaction::Startled => (STARTLED, 0.8, AUTO_GAP),
            Reaction::Curious => (CURIOUS, 0.6, AUTO_GAP),
            Reaction::Hello => (HELLO, 0.7, AUTO_GAP),
            Reaction::Welcome => (WELCOME, 1.0, AUTO_GAP),
            Reaction::ChargeOn => (CHARGE_ON, 1.0, AUTO_GAP),
            Reaction::ChargeOff => (CHARGE_OFF, 1.0, AUTO_GAP),
            Reaction::Inspect => (INSPECT, 0.8, AUTO_GAP * 0.5),
            Reaction::Lift => (LIFT, 1.0, TOUCH_GAP),
            Reaction::GoIn => (GO_IN, 1.0, 0.0),
            Reaction::Found => (FOUND, 1.0, TOUCH_GAP),
            Reaction::Back => (BACK, 1.0, TOUCH_GAP),
            Reaction::Music => (MUSIC, 0.7, AUTO_GAP * 5.0),
            Reaction::BallStart => (BALL_START, 1.0, 0.0),
            Reaction::BallOver(_) => (BALL_OVER, 1.0, 0.0),
            Reaction::SeekStart => (SEEK_START, 1.0, 0.0),
            Reaction::Seen(_) => (SEEN, 1.0, 0.0),
            Reaction::Unseen => (UNSEEN, 1.0, 0.0),
            Reaction::Trained => (TRAINED, 0.5, AUTO_GAP * 2.0),
            Reaction::FocusStart => (FOCUS_START, 1.0, 0.0),
            Reaction::FocusDone => (FOCUS_DONE, 1.0, 0.0),
            Reaction::FocusCut => (FOCUS_CUT, 1.0, 0.0),
            Reaction::Dance => (MUSIC, 1.0, 0.0),
            Reaction::Drill => (GAME_START, 1.0, 0.0),
            Reaction::Doll => (HELLO, 1.0, 0.0),
            Reaction::DanceEnd | Reaction::DollEnd => (&[], 0.8, 0.0),
            Reaction::Held => (&[], 0.5, TOUCH_GAP),
            Reaction::Dropped => (&[], 0.5, TOUCH_GAP * 0.5),
            Reaction::Rise => (&[], 0.4, AUTO_GAP),
        };
        if common.is_empty() && !self.knows(r) {
            return None;
        }
        let now = self.started.elapsed().as_secs_f64().max(self.now);
        // Kullanıcının başlattığı oyunların kuralı ve sonucu sessiz modda da söylenir.
        let result = asked
            || matches!(
                r,
                Reaction::GameOver(_)
                    | Reaction::BallStart
                    | Reaction::BallOver(_)
                    | Reaction::SeekStart
                    | Reaction::Seen(_)
                    | Reaction::Unseen
                    | Reaction::FocusStart
                    | Reaction::FocusDone
                    | Reaction::FocusCut
                    | Reaction::Dance
                    | Reaction::Drill
                    | Reaction::Doll
            );
        let muted = s.quiet || (gap >= AUTO_GAP && s.messages_per_hour <= 0.0);
        if (muted && !result)
            || self.reacted_at.is_some_and(|t| now - t < gap)
            || self.unit() >= chance
        {
            return None;
        }
        self.reacted_at = Some(now);
        let template = self.say(Topic::React(r), common);
        self.remember(&template);
        Some(match r {
            Reaction::GameOver(n) | Reaction::BallOver(n) | Reaction::Seen(n) => template.replace("{n}", &n.to_string()),
            _ => template.replace("{ad}", &short(name)),
        })
    }

    /// Koşulu geçen uyarılar yeniden kurulur.
    fn rearm(&mut self, f: &Facts) {
        if f.active_minutes < BREAK_MINUTES {
            self.break_told = false;
        }
        if f.battery
            .is_none_or(|(p, plugged)| plugged || p > LOW_BATTERY + 5)
        {
            self.battery_told = false;
        }
    }

    fn greeting(&mut self, f: &Facts) -> String {
        let pool = match f.hour {
            5..=11 => MORNING,
            12..=17 => DAY,
            18..=22 => EVENING,
            _ => {
                self.night_told = f.today.clone();
                LATE_GREETING
            }
        };
        // Bazen selam yerine saate bakar.
        if self.unit() < CLOCK_SHARE
            && let Some(text) = self.about_time(f)
        {
            return text;
        }
        self.say(Topic::Greeting, pool)
    }

    fn urgent(&mut self, f: &Facts) -> Option<String> {
        if f.active_minutes >= BREAK_MINUTES && !self.break_told {
            self.break_told = true;
            return Some(self.say(Topic::Rest, BREAK));
        }
        match f.battery {
            Some((p, false)) if p <= LOW_BATTERY && !self.battery_told => {
                self.battery_told = true;
                // Yüzde değiştiği için tekrar denetimi kalıp üzerinden.
                let template = self.pick(BATTERY);
                self.remember(&template);
                Some(template.replace("{}", &p.to_string()))
            }
            _ => None,
        }
    }

    /// Günde bir kez söylenenler: sınav sayacı ve gece uyarısı.
    fn daily(&mut self, s: &Settings, f: &Facts) -> Option<String> {
        if self.exam_told != f.today
            && let Some((name, days)) = nearest_exam(&s.exam_dates, &f.today)
        {
            self.exam_told = f.today.clone();
            let pool = match days {
                0 => EXAM_TODAY,
                1 => EXAM_TOMORROW,
                _ => EXAM_FAR,
            };
            let template = self.pick(pool);
            self.remember(&template);
            return Some(
                template
                    .replace("{n}", &days.to_string())
                    .replace("{ad}", &name),
            );
        }
        if f.hour < 5 && self.night_told != f.today {
            self.night_told = f.today.clone();
            return self.about_time(f).or_else(|| Some(self.pick(NIGHT)));
        }
        None
    }

    fn sent(&mut self, text: String, gap: f64) -> String {
        self.greeted = true;
        self.last_sent = Some(self.now);
        self.next_at = self.now + gap * (1.0 + 0.6 * self.unit());
        self.remember(&text);
        text
    }

    fn remember(&mut self, text: &str) {
        self.recent.retain(|r| r != text);
        self.recent.push_back(text.to_string());
        if self.recent.len() > MEMORY {
            self.recent.pop_front();
        }
    }

    /// Yakında söylenmemiş olanlardan biri; hepsi söylendiyse en eskisi.
    fn pick(&mut self, pool: &[&'static str]) -> String {
        let fresh: Vec<&str> = pool
            .iter()
            .copied()
            .filter(|c| !self.recent.iter().any(|r| r == c))
            .collect();
        if fresh.is_empty() {
            let oldest = self.recent.iter().find(|r| pool.contains(&r.as_str()));
            return oldest.map_or_else(|| pool[0].to_string(), String::clone);
        }
        let i = (self.unit() * fresh.len() as f64) as usize;
        fresh[i.min(fresh.len() - 1)].to_string()
    }

    /// [0, 1) aralığında sayı (splitmix64).
    fn unit(&mut self) -> f64 {
        self.rng = self.rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Balona sığacak ad.
fn short(name: &str) -> String {
    let name = name.trim();
    match name.char_indices().nth(24) {
        Some((i, _)) => format!("{}…", name[..i].trim_end()),
        None => name.to_string(),
    }
}

/// Bugün veya sonrasındaki en yakın sınav; bozuk ve geçmiş tarihler atlanır.
fn nearest_exam(exams: &[Exam], today: &str) -> Option<(String, i32)> {
    let today: jiff::civil::Date = today.parse().ok()?;
    exams
        .iter()
        .filter_map(|e| {
            let text = e.date.trim();
            if text.len() != 10 {
                return None;
            }
            let date: jiff::civil::Date = text.parse().ok()?;
            let days = today.until(date).ok()?.get_days();
            (days >= 0).then_some((e, days))
        })
        .min_by_key(|&(_, days)| days)
        .map(|(e, days)| {
            let name = short(&e.name);
            let name = if name.is_empty() { "Sınav".into() } else { name };
            (name, days)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(hour: u8, active: u32) -> Facts {
        Facts {
            hour,
            minute: 0,
            today: "2026-12-27".into(),
            battery: None,
            active_minutes: active,
        }
    }

    fn settings(rate: f32) -> Settings {
        Settings {
            messages_per_hour: rate,
            ..Settings::default()
        }
    }

    /// `from..to` saniyelerini tarar, (an, mesaj) döndürür.
    fn run(m: &mut Messenger, from: u32, to: u32, s: &Settings, f: &Facts) -> Vec<(u32, String)> {
        (from..to)
            .filter_map(|t| m.poll(t as f64 - m.now, s, f).map(|x| (t, x)))
            .collect()
    }

    fn exam(name: &str, date: &str) -> Exam {
        Exam {
            name: name.into(),
            date: date.into(),
        }
    }

    #[test]
    fn first_message_is_a_greeting_after_a_few_seconds() {
        let mut m = Messenger::new(1);
        let got = run(&mut m, 0, 60, &settings(1.5), &facts(9, 0));
        assert_eq!(got.len(), 1);
        assert!((4..=9).contains(&got[0].0), "{}", got[0].0);
        assert!(MORNING.contains(&got[0].1.as_str()));
    }

    #[test]
    fn elapsed_is_a_step_and_steps_add_up() {
        let mut m = Messenger::new(1);
        let (s, f) = (settings(1.5), facts(14, 0));
        let got: Vec<u32> = (1..6000)
            .filter(|_| m.poll(1.0, &s, &f).is_some())
            .collect();
        assert!(got[0] <= 9 && got.len() >= 2, "{got:?}");
        assert!(got[1] - got[0] >= 2400, "{got:?}");
    }

    #[test]
    fn hourly_limit_holds() {
        for (seed, rate) in [(1, 0.5f32), (2, 1.0), (3, 1.5), (4, 6.0)] {
            let mut m = Messenger::new(seed);
            let got = run(&mut m, 0, 48 * 3600, &settings(rate), &facts(14, 5));
            let gap = 3600.0 / rate as f64;
            assert!(got.len() > 10);
            for w in got.windows(2) {
                assert!((w[1].0 - w[0].0) as f64 >= gap, "{rate}");
            }
        }
    }

    #[test]
    fn quiet_and_zero_rate_say_nothing() {
        let mut s = settings(1.5);
        s.quiet = true;
        let mut m = Messenger::new(5);
        assert!(run(&mut m, 0, 20_000, &s, &facts(2, 90)).is_empty());
        assert!(run(&mut m, 0, 20_000, &settings(0.0), &facts(2, 90)).is_empty());
        assert!(!m.say_now(&s, &facts(2, 90)).is_empty());
    }

    #[test]
    fn unmuting_later_does_not_greet() {
        let mut s = settings(1.5);
        s.quiet = true;
        let mut m = Messenger::new(5);
        run(&mut m, 0, 4000, &s, &facts(14, 0));
        s.quiet = false;
        let got = run(&mut m, 4000, 9000, &s, &facts(14, 0));
        assert!(CHAT.contains(&got[0].1.as_str()));
    }

    #[test]
    fn chat_does_not_repeat_soon() {
        let mut m = Messenger::new(9);
        let got = run(&mut m, 0, 40 * 3600, &settings(6.0), &facts(14, 0));
        for (i, (_, text)) in got.iter().enumerate() {
            let back = &got[i.saturating_sub(MEMORY - 1)..i];
            assert!(back.iter().all(|(_, t)| t != text), "{text}");
        }
    }

    #[test]
    fn break_is_said_once_per_stretch() {
        let mut m = Messenger::new(3);
        let s = settings(1.5);
        run(&mut m, 0, 100, &s, &facts(14, 0));
        // Selamdan 40 dakika sonra hak açılır; mola rastgele anı beklemez.
        let got = run(&mut m, 2500, 2600, &s, &facts(14, 51));
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].0, 2500);
        assert!(BREAK.contains(&got[0].1.as_str()));
        let later = run(&mut m, 2600, 40_000, &s, &facts(14, 80));
        assert!(later.iter().all(|(_, t)| !BREAK.contains(&t.as_str())));
        // Ara verildi, yeni bir seri başladı.
        run(&mut m, 40_000, 40_001, &s, &facts(14, 0));
        let got = run(&mut m, 45_000, 45_001, &s, &facts(14, 55));
        assert!(BREAK.contains(&got[0].1.as_str()));
    }

    #[test]
    fn chat_waits_when_break_is_near() {
        let mut m = Messenger::new(3);
        let s = settings(1.5);
        run(&mut m, 0, 100, &s, &facts(14, 0));
        assert!(run(&mut m, 100, 20_000, &s, &facts(14, 40)).is_empty());
    }

    #[test]
    fn low_battery_warns_once_until_charged() {
        let mut m = Messenger::new(4);
        let s = settings(6.0);
        run(&mut m, 0, 100, &s, &facts(14, 0));
        let mut low = facts(14, 0);
        low.battery = Some((15, false));
        let got = run(&mut m, 700, 30_000, &s, &low);
        assert!(got[0].1.contains("%15"), "{}", got[0].1);
        assert_eq!(got.iter().filter(|(_, t)| t.contains('%')).count(), 1);

        let mut plugged = facts(14, 0);
        plugged.battery = Some((15, true));
        let got = run(&mut m, 30_000, 40_000, &s, &plugged);
        assert!(got.iter().all(|(_, t)| !t.contains('%')));
        assert!(m.say_now(&s, &low).contains('%'));
    }

    #[test]
    fn healthy_battery_is_ignored() {
        let mut m = Messenger::new(4);
        let mut f = facts(14, 0);
        f.battery = Some((60, false));
        let got = run(&mut m, 0, 30_000, &settings(6.0), &f);
        assert!(got.iter().all(|(_, t)| !t.contains('%')));
    }

    #[test]
    fn exam_dates_skip_past_and_broken() {
        let list = [
            exam("Eski", "2026-12-01"),
            exam("Bozuk", "yarın"),
            exam("Yok", "2027-02-30"),
            exam("Uzak", "2027-03-01"),
            exam("Elektronik", "2027-01-06"),
        ];
        assert_eq!(
            nearest_exam(&list, "2026-12-27"),
            Some(("Elektronik".into(), 10))
        );
        assert_eq!(nearest_exam(&list[..3], "2026-12-27"), None);
        assert_eq!(
            nearest_exam(&[exam(" ", "2026-12-27")], "2026-12-27"),
            Some(("Sınav".into(), 0))
        );
    }

    #[test]
    fn exam_is_said_once_a_day() {
        let mut s = settings(6.0);
        s.exam_dates.push(exam("Devre Analizi", "2027-01-08"));
        let mut m = Messenger::new(6);
        let got = run(&mut m, 0, 20_000, &s, &facts(14, 0));
        let exams: Vec<_> = got
            .iter()
            .filter(|(_, t)| t.contains("Devre Analizi"))
            .collect();
        assert_eq!(exams.len(), 1);
        assert!(exams[0].1.contains("12 gün"), "{}", exams[0].1);
    }

    #[test]
    fn night_warning_once_per_night() {
        let mut m = Messenger::new(7);
        let got = run(&mut m, 0, 20_000, &settings(6.0), &facts(2, 0));
        assert!(LATE_GREETING.contains(&got[0].1.as_str()));
        assert!(got.iter().all(|(_, t)| !NIGHT.contains(&t.as_str())));

        let mut m = Messenger::new(7);
        run(&mut m, 0, 100, &settings(6.0), &facts(23, 0));
        let mut after_midnight = facts(1, 0);
        after_midnight.today = "2026-12-28".into();
        let got = run(&mut m, 100, 20_000, &settings(6.0), &after_midnight);
        let nights = got
            .iter()
            .filter(|(_, t)| NIGHT.contains(&t.as_str()))
            .count();
        assert_eq!(nights, 1);
    }

    #[test]
    fn texts_are_short_and_unique() {
        assert!(CHAT.len() >= 40);
        let all = [
            MORNING,
            DAY,
            EVENING,
            LATE_GREETING,
            NIGHT,
            BREAK,
            BATTERY,
            EXAM_FAR,
            EXAM_TOMORROW,
            EXAM_TODAY,
            CHAT,
            LOVE,
            POKE,
            ANNOYED,
            DIZZY,
            STARTLED,
            WOKEN,
            CURIOUS,
            HELLO,
            GAME_START,
            GAME_LOST,
            GAME_WON,
            WELCOME,
            CHARGE_ON,
            CHARGE_OFF,
            TREAT,
            SLEEPY,
            INSPECT,
            LIFT,
            GO_IN,
            FOUND,
            BACK,
        ]
        .concat();
        for t in &all {
            let filled = t
                .replace("{}", "20")
                .replace("{n}", "120")
                .replace("{ad}", &"x".repeat(25));
            assert!(filled.chars().count() <= 75, "{t}");
        }
        let unique: std::collections::HashSet<_> = all.iter().collect();
        assert_eq!(unique.len(), all.len());
    }

    #[test]
    fn stern_voice_is_its_own_and_focus_speaks_when_quiet() {
        let mut m = Messenger::new(5);
        m.nature = Nature::Stern;
        let v = voices::voice(Nature::Stern).unwrap();
        let s = Settings { quiet: true, ..Default::default() };
        let f = Facts { hour: 14, minute: 0, today: "2026-12-27".into(), battery: None, active_minutes: 0 };
        for _ in 0..40 {
            assert!(v.chat.contains(&m.say_now(&s, &f).as_str()));
            assert!(v.tell.contains(&m.tell().as_str()));
        }
        let text = m.react(Reaction::FocusDone, "", false, &s).unwrap();
        assert!(FOCUS_DONE.contains(&text.as_str()));
    }

    #[test]
    fn looks_at_the_clock_and_says_it_right() {
        let s = settings(6.0);
        for id in ["chiori", "layla", "nilou", "saber", "skirk"] {
            for (hour, topic) in [(8, Topic::Morning), (12, Topic::Noon), (15, Topic::Afternoon), (20, Topic::Evening), (3, Topic::Night)] {
                let mut f = facts(hour, 0);
                f.minute = 7;
                let mut m = Messenger::new(u64::from(hour));
                m.meet(id, Nature::Plain);
                // Gece sözü günde bir kez ayrıca söylenir.
                m.night_told = f.today.clone();
                let got: Vec<_> = (0..60).map(|_| m.say_now(&s, &f)).collect();
                let time = format!("{hour:02}:07");
                assert!(got.iter().any(|t| t.contains(&time)), "{id} {hour}: {got:?}");
                assert!(got.iter().all(|t| !t.contains('{')), "{got:?}");
                let own = voices::pool(id, Nature::Plain, topic);
                let others = [Topic::Morning, Topic::Noon, Topic::Afternoon, Topic::Evening, Topic::Night]
                    .into_iter()
                    .flat_map(|t| voices::pool(id, Nature::Plain, t))
                    .filter(|t| !own.contains(t));
                for t in others {
                    assert!(!got.iter().any(|g| g == t), "{id} {hour}: {t}");
                }
            }
        }
        let t: jiff::civil::DateTime = "2026-12-28T09:05".parse().unwrap();
        assert_eq!(clock_text(t), "28 Aralık 2026 Pazartesi, saat 09:05");
    }

    #[test]
    fn a_story_is_told_in_order_and_can_be_cut() {
        let (s, f) = (settings(6.0), facts(14, 0));
        let story = &voices::script("layla").unwrap().sequence;
        let mut m = Messenger::new(2);
        m.meet("layla", Nature::Drowsy);
        let told = (0..200).find(|_| m.say_now(&s, &f) == story[0]);
        assert!(told.is_some());
        assert_eq!([m.more(), m.more(), m.more()], [Some(story[1].as_str()), Some(story[2].as_str()), None]);
        assert!((0..400).any(|_| m.say_now(&s, &f) == story[0]));
        m.meet("skirk", Nature::Stern);
        assert_eq!(m.more(), None);
    }

    #[test]
    fn own_moments_are_silent_for_others() {
        let mut m = Messenger::new(3);
        let s = settings(1.5);
        for r in [Reaction::Held, Reaction::Dropped, Reaction::DanceEnd, Reaction::DollEnd, Reaction::Rise, Reaction::Caught] {
            assert!(!m.knows(r) && (0..20).all(|_| m.react(r, "", false, &s).is_none()), "{r:?}");
        }
        assert_eq!(m.farewell(), None);
        m.meet("saber", Nature::Stern);
        assert!(m.farewell().is_some() && m.knows(Reaction::DollEnd) && !m.knows(Reaction::Rise));
        assert!((0..20).any(|_| m.react(Reaction::DollEnd, "", false, &s).is_some()));
    }

    #[test]
    fn reactions_respect_quiet_and_gaps() {
        let mut m = Messenger::new(8);
        let mut s = settings(1.5);
        assert!(m.react(Reaction::Welcome, "", false, &s).is_some());
        assert_eq!(m.react(Reaction::ChargeOn, "", false, &s), None);
        m.now += AUTO_GAP + 1.0;
        assert!(m.react(Reaction::ChargeOn, "", false, &s).is_some());
        // Menüden istenenler beklemez.
        assert!(m.react(Reaction::Treat, "", false, &s).is_some());
        assert!(m.react(Reaction::GameOver(4), "", false, &s).unwrap().contains('4'));
        s.quiet = true;
        assert_eq!(m.react(Reaction::Treat, "", false, &s), None);
        assert!(m.react(Reaction::GameOver(0), "", false, &s).is_some());
        assert_eq!(m.react(Reaction::GoIn, "Ders", false, &s), None);
        assert!(m.react(Reaction::GoIn, "Ders", true, &s).unwrap().contains("Ders"));
    }

    #[test]
    fn facts_from_system_are_sane() {
        let f = read_facts(7);
        assert!(f.hour < 24);
        assert!(f.today.parse::<jiff::civil::Date>().is_ok());
        assert!(f.battery.is_none_or(|(p, _)| p <= 100));
        assert_eq!(f.active_minutes, 7);
        let _ = idle_seconds();
    }
}
