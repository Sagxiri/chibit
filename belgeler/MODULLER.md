# Modüller

Rust ile yazılmış masaüstü karakteri; ağ erişimi yok, web görünümü yok.

Mantık iki sistemde de aynıdır. Sisteme bağlı kod `<modül>/win.rs` ve `<modül>/linux.rs` dosyalarındadır (`window`, `world`, `desktop`, `bubble`, `panel`, `text`); ikisi de aynı işlevleri verir. Windows tarafı `windows` crate'ini, Linux tarafı X11'i (`x11rb`, ortak bağlantı `x11.rs`) kullanır. `system.rs`: tek kopya, hata penceresi, açılışta başlama, ayar klasörü.
Ortak türler `src/types.rs`. Aynı dosyada aynı anda iki kişi çalışmasın; `types.rs` ve `main.rs` herkesi etkiler, değiştirmeden önce haber ver.
Kullanıcıya görünen metin Türkçe. Yorumlar az ve Türkçe. `unwrap` yalnız testlerde.

## A: `brain.rs` (saf mantık, Windows çağrısı yok)
```rust
pub struct Brain;
impl Brain {
    pub fn new(seed: u64, x: f32, y: f32) -> Self;
    /// scale: 1.0 = 208 px yüksek kare. Hızlar ve mesafeler bununla çarpılır.
    pub fn tick(&mut self, dt: f32, world: &World, inputs: &[Input], scale: f32) -> Pose;
}
```

## B: `sprite.rs`, `window.rs`, `world.rs`
```rust
// sprite.rs — 8 sütun x 9-17 satır, 192x208 kare; webp veya png
pub struct Sheet;
impl Sheet {
    pub fn load(dir: &Path) -> Result<Sheet, String>; // pet.json içindeki spritesheetPath
    /// Ölçeklenmiş, önceden çarpılmış BGRA; (genişlik, yükseklik, pikseller). Son ölçek önbellekte.
    pub fn frame(&mut self, anim: Anim, frame: usize, scale: f32) -> (i32, i32, &[u8]);
}
/// Karede ayak hizası: y = 203/208, x = 96/192.

// window.rs — WS_EX_LAYERED | TOOLWINDOW | TOPMOST | NOACTIVATE, UpdateLayeredWindow
pub enum UiEvent { Input(Input), DragTo { x: i32, y: i32 }, Menu(MenuCmd) }
pub enum MenuCmd { ToggleQuiet, ToggleHidden, SetSize(u8), ToggleAutostart, SayNow, Quit }
pub struct MenuState { pub quiet: bool, pub hidden: bool, pub size: u8 /*0 küçük,1 orta,2 büyük*/, pub autostart: bool }
pub struct PetWindow;
impl PetWindow {
    pub fn new() -> Result<Self, String>; // tepsi simgesini de kurar
    pub fn draw(&mut self, left: i32, top: i32, w: i32, h: i32, bgra: &[u8]);
    pub fn set_visible(&mut self, v: bool);
    pub fn set_menu_state(&mut self, s: MenuState);
    /// Bekleyen Windows iletilerini işler, olayları döndürür.
    pub fn poll(&mut self) -> Vec<UiEvent>;
    pub fn hwnd(&self) -> HWND;
}

// world.rs
pub fn snapshot(ignore: &[HWND]) -> World;
/// Ön pencere tam ekran mı (oyun, video, sunum).
pub fn fullscreen_active() -> bool;
pub fn dpi_scale_at(x: f32, y: f32) -> f32; // 96 dpi = 1.0
```

## C: `settings.rs`, `messages.rs`, `bubble.rs`
```rust
// settings.rs — exe yanındaki ayarlar.json; bozuksa varsayılan, yazma atomik
#[derive(Clone, Serialize, Deserialize)]
pub struct Settings { pub quiet: bool, pub size: u8, pub messages_per_hour: f32 /*1.5*/, pub exam_dates: Vec<Exam> /*boş*/ }
pub struct Exam { pub name: String, pub date: String /*YYYY-MM-DD*/ }
impl Settings { pub fn load(dir: &Path) -> Self; pub fn save(&self, dir: &Path) -> Result<(), String>; }

// messages.rs
pub struct Facts { pub hour: u8, pub today: String, pub battery: Option<(u8, bool /*şarjda*/)>, pub active_minutes: u32 }
pub fn read_facts(active_minutes: u32) -> Facts;
pub fn idle_seconds() -> u32; // GetLastInputInfo
pub struct Messenger;
impl Messenger {
    pub fn new(seed: u64) -> Self;
    /// Konuşan karakter; sözleri voices::pool ile replikler.json ve huyundan gelir.
    pub fn meet(&mut self, id: &str, nature: Nature);
    /// Zamanı geldiyse mesaj; saatte messages_per_hour'u aşmaz, quiet iken None.
    pub fn poll(&mut self, elapsed_secs: f64, s: &Settings, f: &Facts) -> Option<String>;
    pub fn say_now(&mut self, s: &Settings, f: &Facts) -> String;
}

// bubble.rs — ayrı katmanlı pencere, tıklama geçirir (WS_EX_TRANSPARENT), odak almaz
pub struct Bubble;
impl Bubble {
    pub fn new() -> Result<Self, String>;
    /// (x, y): balon kuyruğunun ucu, karakterin başının üstü. area içine sığdırılır, kuyruk ucu gösterir.
    pub fn show(&mut self, text: &str, x: i32, y: i32, dpi: f32, area: Rect);
    pub fn move_to(&mut self, x: i32, y: i32, area: Rect);
    pub fn hide(&mut self);
    pub fn visible(&self) -> bool;
    pub fn hwnd(&self) -> HWND;
}
```

## Tepkiler: `effects.rs`
`brain` bir `Reaction` üretir (`Pose::reaction`, tek adımlık). `effects.rs` başın üstünde simge gösterir, `Messenger::react` uygun görürse kısa cümle verir.

## Simgeler: `desktop.rs`
Kabuk arayüzünü ayrı iş parçacığında okur ve simge yerini değiştirir. `brain` işi `Pose::event` ile bildirir, `main` uygular. Deneme: `WM_APP + 2` iletisi, wparam menü komut numarası.

## Çizim ve hareket
- `motion.rs`: `Pose`dan esneme, eğilme, takla ve klasöre girme/çıkma sahnesi (`enter_scene`, `leave_scene`) üretir.
- `stage.rs`: döndürme ve ölçekleme yapan tuval. `view.rs`: karakter, gölge, iz ve klasör sahnesini tek tuvalde birleştirir.
- `toys.rs`: taşınan simge (`Cargo`) ve top (`Ball`) fiziği. Ayrı `Overlay` pencerelerinde çizilir (`window.rs`).
- `audio.rs`: çıkış ses düzeyinden müzik ve vuruş sezer, ses verisini okumaz.

## Menü, sohbet, ip
- `panel.rs`: sağ tık menüsü. Kendi penceresi ve klavye odağı vardır; `Action::Command` (window.rs komut numaraları) veya `Action::Say` döndürür.
- `text.rs`: tuvale yazı basar. `chat.rs`: seçilen aracı iş parçacığında çalıştırır (komutları `chat/agent.rs`), cevabın başındaki `[hareket]` sabit listeden `Deed` olur.
- `brain.rs`: `jump_to` yolu seçer: `HOP` altı zıplama, üstü `Reach > Throw > Climb`, `LONG_DROP`tan derine `Slide`. `Brain.rise` ip değilse `State::Ride` (`way`: yol, `Pose.ride`: çizim). `Pose.rope` ayrı katmanda `view::paint_rope` ile çizilir.
- `Nature::temper`: hız, dinlenme, yaylanma ve nefes çarpanları; `Brain` ve `Motion` kullanır.
- `desktop.rs`: `attend(simge, klasörde mi, dinlen)` okuma sıklığını belirler; `snapshot()` paylaşılan `Arc` döndürür.
- Zıplamada döndürme yoktur; piksel resim dönünce bozulur.
