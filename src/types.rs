//! Modüllerin ortak türleri. Tüm koordinatlar fiziksel ekran pikselidir, y aşağı doğru artar.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

/// Üzerinde durulabilen yatay kenar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    /// 0: ekran zemini. Diğerleri: pencerenin HWND değeri.
    pub id: isize,
    pub left: f32,
    pub right: f32,
    pub y: f32,
}

#[derive(Clone, Debug, Default)]
pub struct World {
    /// Her monitörün çalışma alanı (görev çubuğu hariç).
    pub areas: Vec<Rect>,
    /// Zeminler ve görünen pencere üst kenarları (örtülen parçalar çıkarılmış).
    pub surfaces: Vec<Surface>,
    pub cursor: (f32, f32),
    /// Yerel saat, 0..=23.
    pub hour: u8,
    /// Görünen masaüstü simgeleri; üst kenarları `surfaces` içinde de vardır.
    pub icons: Vec<IconSpot>,
    /// Simgelerin yerini değiştirebilir mi.
    pub can_carry: bool,
    /// Bilgisayarda düzenli ritimli ses çalıyor.
    pub music: bool,
    /// Topun yeri.
    pub ball: Option<(f32, f32)>,
    /// Top kullanıcının elinde.
    pub ball_held: bool,
    /// Pencerelerin yer ve sıra özeti; değişmediyse simgelerin görünürlüğü de değişmemiştir.
    pub stamp: u64,
    /// Görünür üst düzey pencerelerin kapladığı alanlar (kabuk ve kendi pencerelerimiz hariç).
    pub occluders: Vec<Rect>,
}

impl World {
    /// Noktada pencere örtüsü yoksa `true` (hızlı bellek içi kontrol).
    pub fn is_open_desktop(&self, x: f32, y: f32) -> bool {
        !self.occluders.iter().any(|r| x >= r.left && x < r.right && y >= r.top && y < r.bottom)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconSpot {
    /// Pencerelerle karışmasın diye eksi sayı.
    pub id: isize,
    pub left: f32,
    pub right: f32,
    pub y: f32,
    pub folder: bool,
}

/// Bir simgeye niçin gidiyor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Errand {
    Look,
    Carry,
    Enter,
}

/// Programın yapması gereken iş; sayı simgenin kimliği.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Look(isize),
    PickUp(isize),
    /// Simgeyi hedefine fırlattı.
    Toss(isize),
    /// Klasörün içine girdi; artık görünmez.
    Entered(isize),
    /// Topa vurdu; hız kare birimi/sn.
    Kick { vx: f32, vy: f32 },
    /// Topu ikiye kesti; hamlenin yönü.
    Cut { dir: f32 },
    /// Sarsılan pencerenin yan duvarına çarptı; -1 sol, 1 sağ.
    Bump { side: f32, force: f32 },
}

/// Gövdenin ne yaptığı; esneme ve savrulma buna göre hesaplanır. Sayılar 0..=1 ilerleme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Stand,
    Sleep,
    Walk,
    Run,
    Crouch(f32),
    Air,
    Dance,
    Lunge(f32),
    Toss(f32),
    Held,
    /// İpi yukarı atıyor.
    Throw(f32),
    /// İpte bir kol boyu çekiş; aşağı kayarken 0 kalır.
    Climb(f32),
    /// İpsiz yolculuk; basamaklarda bir sekiş, ötekilerde yolun tamamı.
    Ride(Rise, f32),
    /// Sarsılan pencerede savrulma; pencereye göre hızı (kare birimi/sn).
    Tumble(f32),
}

/// İpsiz yolculuğun o anı; basamak ve bulut buna göre çizilir.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ride {
    pub rise: Rise,
    /// Yolun tamamlanan kısmı, 0..=1.
    pub k: f32,
    /// Bulutun büyüklüğü veya kalkış ışığı, 0..=1.
    pub glow: f32,
    /// Basamaklar: yer ve parlaklık.
    pub pads: [(f32, f32, f32); 3],
}

/// Tırmanma ipi; ekran pikseli.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rope {
    pub x: f32,
    pub top: f32,
    pub bottom: f32,
    /// Atılırken ucun aldığı yol, 0..=1.
    pub reach: f32,
}

/// Klasöre girme veya çıkma sahnesi.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Folder {
    pub icon: isize,
    /// Sahnenin başından beri saniye.
    pub t: f32,
    pub leaving: bool,
}

/// Kare sayfasındaki satırlar; sayısal değer satır numarasıdır.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Anim {
    Idle = 0,
    RunRight = 1,
    RunLeft = 2,
    Wave = 3,
    Jump = 4,
    /// Kare 0-2 çömelme, 3-7 yerde gözleri kapalı oturma.
    Sit = 5,
    /// Elleriyle anlatma; konuşurken kullanılır.
    Talk = 6,
    /// Yelpazeyle oynama.
    Play = 7,
    /// Göz kırpma, düşünme.
    Think = 8,
    /// Oyuncak bebeği çağırıp tutma; iki satır (9 ve 10). Bu ve sonrası sayfada olmayabilir.
    Doll = 9,
    /// Tek seferlik hamle.
    Dash = 11,
    /// Yanındaki ipe tırmanma; yalnız `"climb": true` olan karakterde.
    ClimbRight = 12,
    ClimbLeft = 13,
    /// Özel dans koreografisi; üç satır (14-16), yalnız `"dance": true` olan karakterde.
    Dance = 14,
}

impl Anim {
    pub const fn frames(self) -> usize {
        match self {
            Anim::RunRight
            | Anim::RunLeft
            | Anim::Sit
            | Anim::Dash
            | Anim::ClimbRight
            | Anim::ClimbLeft => 8,
            Anim::Doll => 16,
            Anim::Dance => 24,
            Anim::Wave => 4,
            Anim::Jump => 5,
            _ => 6,
        }
    }

    /// Sayfada satırı yoksa yerine oynatılacak hareket.
    pub const fn fallback(self) -> Anim {
        match self {
            Anim::Doll => Anim::Talk,
            Anim::Dash => Anim::Play,
            Anim::ClimbRight => Anim::RunRight,
            Anim::ClimbLeft => Anim::RunLeft,
            Anim::Dance => Anim::Wave,
            a => a,
        }
    }
}

/// Huy: davranış, cümleler, sohbet üslubu ve menüdeki düğmeler buna göre değişir.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Nature {
    #[default]
    Plain,
    /// Meraklı terzi: simgeleri kurcalar, lafını esirgemez.
    Curious,
    /// Disiplinli usta: az gezer, çalışır, kısa konuşur.
    Stern,
    /// Nazik ev sahibi: sakin, çay ve dans sever.
    Graceful,
    /// Neşeli dansçı: müziksiz de dans eder, moral verir.
    Cheerful,
    /// Uykusuz gökbilimci: gündüz de uyuklar, yıldız haritasına bakar.
    Drowsy,
}

impl Nature {
    pub fn parse(text: Option<&str>) -> Nature {
        match text {
            Some("curious") => Nature::Curious,
            Some("stern") => Nature::Stern,
            Some("graceful") => Nature::Graceful,
            Some("cheerful") => Nature::Cheerful,
            Some("drowsy") => Nature::Drowsy,
            _ => Nature::Plain,
        }
    }

    /// Süreli seansın uzunluğu (dakika); yoksa 0.
    pub const fn session(self) -> u64 {
        match self {
            Nature::Stern => 25,
            Nature::Graceful => 5,
            Nature::Drowsy => 40,
            _ => 0,
        }
    }
}

/// Yükseğe çıkma ve alçağa inme biçimi.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rise {
    #[default]
    Rope,
    /// Kavisli bir yolda süzülür.
    Glide,
    /// Havada beliren basamaklardan seker.
    Steps,
    /// Küçük bir bulutun üstünde oturarak gider.
    Cloud,
}

impl Rise {
    /// `pet.json` içindeki `"rise"`; yazılmamışsa ip.
    pub fn parse(text: Option<&str>) -> Rise {
        match text {
            Some("glide") => Rise::Glide,
            Some("steps") => Rise::Steps,
            Some("cloud") => Rise::Cloud,
            _ => Rise::Rope,
        }
    }
}

/// Huyun hareketlere etkisi; 1.0 olağandır.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Temper {
    pub walk: f32,
    pub run: f32,
    /// Dinlenme süreleri.
    pub rest: f32,
    /// Adımların ve inişlerin yaylanması.
    pub bounce: f32,
    /// Nefesin derinliği.
    pub breath: f32,
}

impl Default for Temper {
    fn default() -> Self {
        Temper { walk: 1.0, run: 1.0, rest: 1.0, bounce: 1.0, breath: 1.0 }
    }
}

impl Nature {
    pub const fn temper(self) -> Temper {
        const fn t(walk: f32, run: f32, rest: f32, bounce: f32, breath: f32) -> Temper {
            Temper { walk, run, rest, bounce, breath }
        }
        match self {
            // Acelesi yok, sakin (chill).
            Nature::Curious => t(0.82, 0.85, 1.45, 0.72, 1.05),
            // Ölçülü, soğuk ve ciddi.
            Nature::Stern => t(0.90, 1.08, 1.30, 0.30, 0.45),
            // Enerjik ve yaylanan.
            Nature::Cheerful => t(1.28, 1.22, 0.50, 1.45, 1.15),
            // Sürekli yorgun ve uykulu.
            Nature::Drowsy => t(0.58, 0.68, 1.65, 0.50, 2.0),
            Nature::Graceful | Nature::Plain => t(1.0, 1.0, 1.0, 1.0, 1.0),
        }
    }
}

/// Menüden istenen gösteri.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trick {
    Dance,
    /// Arka arkaya hamle.
    Drill,
    /// Oyuncak bebeğini çağırma.
    Doll,
}

/// Karakterin gösterdiği tepki; simge ve kısa cümle buna göre seçilir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reaction {
    /// Fareyle okşandı.
    Love,
    Poke,
    /// Üst üste tıklandı.
    Annoyed,
    /// Sallandı veya sert düştü.
    Dizzy,
    /// Fare yanından çok hızlı geçti.
    Startled,
    Woken,
    /// Yeni bir pencere açıldı.
    Curious,
    Hello,
    GameStart,
    Caught,
    /// Kaç kez yakaladığı.
    GameOver(u32),
    /// Kullanıcı bilgisayara döndü.
    Welcome,
    ChargeOn,
    ChargeOff,
    Treat,
    Sleepy,
    /// Bir simgeyi inceliyor.
    Inspect,
    /// Simgeyi kaldırdı.
    Lift,
    /// Klasöre giriyor, klasörde bulundu, geri döndü.
    GoIn,
    Found,
    Back,
    /// Müzik duydu, dans ediyor.
    Music,
    BallStart,
    /// Topa kaç kez vurduğu.
    BallOver(u32),
    SeekStart,
    /// Saklambaçta kaç saniyede bulunduğu.
    Seen(u32),
    Unseen,
    /// Disiplinli kişilik: arka arkaya hamle çalıştı.
    Trained,
    /// Odak seansı başladı, tamamlandı, yarıda kesildi.
    FocusStart,
    FocusDone,
    FocusCut,
    /// Menüden istenen gösteriler ve bitişleri.
    Dance,
    DanceEnd,
    Drill,
    Doll,
    DollEnd,
    /// Fareyle havaya kaldırıldı, sonra sağ salim yere bırakıldı.
    Held,
    Dropped,
    /// Kendi yoluyla yükseğe çıkmaya başladı.
    Rise,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Input {
    /// Sol tuşla tutuldu.
    Grab,
    /// Bırakıldı; hız piksel/saniye.
    Release { vx: f32, vy: f32 },
    /// Sürüklemeden tıklandı (sevme).
    Click,
    /// Mesaj balonu açıldı / kapandı.
    TalkStart,
    TalkEnd,
    /// Tuşa basmadan üzerinde ileri geri gezdirildi (okşama).
    Stroke,
    /// Dışarıdan gelen olay: karşılama, şarj, yeni pencere, ikram.
    React(Reaction),
    /// İmlecin yanına gel.
    Come,
    /// Kovalamaca.
    Game,
    /// Top oyunu; top dünyada belirmiş olmalı.
    Ball,
    /// Saklambaç.
    Seek,
    /// Uyut; uyuyorsa uyandır.
    Nap,
    Show(Trick),
    /// Verilen simgeye git.
    Errand(isize, Errand),
    /// Klasörün üstüne bırakıldı: hemen gir.
    DropInto(isize),
    /// Taşıdığı simgeyi bu x'e doğru götürüp fırlat.
    CarryTo(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Ayakların ortası.
    pub x: f32,
    pub y: f32,
    pub anim: Anim,
    pub frame: usize,
    pub sleeping: bool,
    /// Şu an sakin duruyor; mesaj göstermeye uygun.
    pub can_talk: bool,
    /// Yalnız başladığı adımda dolu.
    pub reaction: Option<Reaction>,
    pub event: Option<Event>,
    pub act: Act,
    /// Baktığı veya gittiği yön: -1, 0, 1.
    pub dir: f32,
    /// Elde sallanma açısı (radyan); artı: ayaklar sağda.
    pub tilt: f32,
    /// Ortaya çıkarken büyüme, 0..=1.
    pub size: f32,
    /// Saklanırken zemin çizgisinin altında kalan kısım, 0..=1.
    pub sink: f32,
    pub folder: Option<Folder>,
    pub rope: Option<Rope>,
    pub ride: Option<Ride>,
}

impl Pose {
    pub const fn at(x: f32, y: f32, anim: Anim) -> Self {
        Pose {
            x,
            y,
            anim,
            frame: 0,
            sleeping: false,
            can_talk: false,
            reaction: None,
            event: None,
            act: Act::Stand,
            dir: 0.0,
            tilt: 0.0,
            size: 1.0,
            sink: 0.0,
            folder: None,
            rope: None,
            ride: None,
        }
    }
}
