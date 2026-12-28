# Geliştirme

## Derleme ve katkı
### Kurulum
1. [Git](https://git-scm.com/download/win) ve [Rust](https://rustup.rs). Rust, Visual Studio araçlarını sorarsa gerekmez; geç.
2. [LLVM-MinGW](https://github.com/mstorsjo/llvm-mingw/releases): adı `ucrt-x86_64.zip` ile biten dosyayı indir, bir klasöre çıkar, içindeki `bin` klasörünü Windows'un PATH ayarına ekle. Yeni bir terminal aç.
3. Depoyu indir ve derle.

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnullvm --force-non-host
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnullvm"
git clone https://github.com/Sagxiri/chibit.git
cd chibit
cargo test
cargo build --release
Copy-Item target/x86_64-pc-windows-gnullvm/release/chibit.exe .
```

Açmadan önce tepsideki eski kopyayı "Tamamen kapat" ile kapat; program tek kopya çalışır.

### Linux'ta derleme
`rust-toolchain.toml` ve `.cargo/config.toml` Windows araçlarını seçer; ikisi de komutta değiştirilir. `lld` ve `rustup` yeter.

```sh
export RUSTUP_TOOLCHAIN=stable
rustup target add x86_64-unknown-linux-musl
cargo test --target x86_64-unknown-linux-musl
cargo build --release --features paket --target x86_64-unknown-linux-musl
```

Testler bir ekran ister; ekransız makinede başına `xvfb-run -a` ekle. `araclar/linux_dene.py` programı sanal ekranda baştan sona dener ve resimlerini kaydeder.

### Değişiklik gönderme
1. `git pull` ile son hali al.
2. `git switch -c kisa-bir-ad` ile kendi dalını aç. `main` dalına doğrudan yazma.
3. Değiştir, `cargo test` geçsin, `DEGISIKLIKLER.md` dosyasına bir satır ekle.
4. `git add -A`, `git commit -m "ne değişti"`, `git push -u origin kisa-bir-ad`.
5. GitHub'da **Compare & pull request** de. Değişiklik incelenip birleştirilir.

`spritesheet.png` gibi resimler birleştirilemez: aynı karakterin karelerini aynı anda iki kişi değiştirmesin.
Ayarlar, simge yerleri, `arsiv/` ve exe dosyaları depoya girmez. Modüllerin görevi: [MODULLER.md](MODULLER.md).

Deneme kipi: `KARAKTER_DENEME=<dosya>` ile açılırsa simgeleri hep görünür sayar ve durumunu o dosyaya yazar.

## Karakter ekleme
`karakter/<ad>/` içine `pet.json` ve `spritesheet.png` koy, programı yeniden aç, menüden seç.

- Sayfa 1536 piksel geniş, 8 sütun, 9-17 satır; her kare 192x208, ayak çizgisi y=203.
- Satırların sırası `src/types.rs` içindeki `Anim`.
- 10-12. satırlar isteğe bağlıdır; yoksa konuşma ve oynama kareleri kullanılır.
- 13-14. satırlar tırmanma: `"climb": true`.
- 15-17. satırlar 24 karelik dans: `"dance": true`.
- Zıplama karesi yoksa `"jump": "run"` yürüme karelerini kullanır.
- `"cut": true` olan karakter top oyununda topu keser.
- `"greeting"` isteğe bağlıdır: menüden seçilince söylediği söz, en çok 120 harf.
- `"show"` ve `"showing"` isteğe bağlıdır: 10-11. satırlardaki gösterinin menüdeki düğme adı (en çok 14 harf) ve sürerken yazan durum.
- `"trail"` isteğe bağlıdır: `"rise": "glide"` olan karakterin uçuş izi, iki renk: `["#rrggbb", "#rrggbb"]`.

`python -I araclar/tek_resim.py <resim> karakter/<klasör> <ad>` saydam tek bir resmi pakete çevirir; kol ve bacak oynamaz.

## Huylar
`pet.json` içindeki `"personality"` davranışı, replikleri, sohbet üslubunu, menüdeki altı düğmeyi ve vurgu rengini belirler.

| Değer | Karakter | Kendine özel düğmeler |
|---|---|---|
| `cheerful` | Nilou: neşeli dansçı, müziksiz de dans eder, kendi dans kareleri var | Dans et, Moral ver, Saklambaç, Kurabiye ver |
| `drowsy` | Layla: uykusuz gökbilimci, gündüz de uyuklar | Ders (40 dk), Haritasını aç, Yıldız yorumu, Kurabiye ver |
| `curious` | Chiori: sivri dilli, meraklı terzi | Kombin öner, Bebeğini çağır, Kovalamaca, Top oyna |
| `stern` | Skirk ve Saber: disiplinli, az konuşur | Odak (25 dk), Antrenman, Öğüt iste, Refleks topu |

Replikler bu program için yazıldı, oyundan alınmadı. Karakterin kendi sözleri `src/replikler.json` içinde, huyların ortak sözleri `src/voices.rs` içinde. Değer yoksa ortak düğmeler ve cümleler kullanılır. Çay ve odak sırasında kendiliğinden konuşmaz, süre dolunca haber verir.

Huy, temposunu da belirler: `curious` sakin gezer, `cheerful` koşar ve seker, `drowsy` ağır yürür ve gündüz kestirir, `stern` ölçülü ve az yaylanarak hareket eder. Değerler `src/types.rs` içindeki `Nature::temper`, seçim ağırlıkları `src/brain.rs` içindeki `decide`.

## Replikler
`src/replikler.json`: her karakterin klasör adı altında `events` (söylendiği an ve sözleri), `sequence` (arka arkaya üç söz) ve `style` (sohbetteki üslubu) bulunur. `"shared": false` ise huyunun ortak sözleri karışmaz (Saber ve Skirk aynı huyda).

- Anlar: `Greeting`, `Rest`, `Chat`, `Tell`, `Farewell`, `Morning`, `Noon`, `Afternoon`, `Evening`, `Night`, `Win` ve `src/types.rs` içindeki `Reaction` adları. Bilinmeyen ad testte hata verir.
- `{saat}` saat dilimi sözlerinde, `{n}` `GameOver`, `BallOver` ve `Seen` içinde, `{ad}` simge sözlerinde kullanılır.
- Kendiliğinden konuşmaların yaklaşık üçte biri saatle ilgilidir. Aynı söz son 30 söz içinde yinelenmez.

## Ayarlar
`ayarlar.json` programın yanındadır. Elle değiştirmeden önce programı kapat; açıkken yazılanlar okunmaz, üzerine yazılabilir.

```json
"exam_dates": [{ "name": "Örnek Ders", "date": "2027-01-15" }]
```

`messages_per_hour`: 0-6 arası, 0 ise kendiliğinden konuşmaz.

## Sohbet
Menüdeki satıra yaz, Enter'a bas. Satırın sonundaki okla seçilen araç (Claude Code, Codex veya Antigravity) boş bir klasörde, araçları kapalı çalışır ve kendi kotandan harcar. Komutları `src/chat/agent.rs` içindedir; giriş bilgisi programdan geçmez.
- Yalnız yazdıkların, son 8 konuşma, tarih, saat ve karakterin o an ne yaptığı gönderilir. Ekranını ve dosyalarını göremez. Program konuşmayı diske yazmaz; kapanınca veya araç değişince silinir.
- "Top oynayalım", "yanıma gel", "uyu" gibi isteklerde hareketi de yapar. Yapabilecekleri `src/chat.rs` içindeki sekiz hareketle sınırlıdır.
- Araç kurulu ve oturum açık olmalı; değilse menüde söyler. Windows'ta aynı araç yeniden seçilince aracın kendi giriş penceresi açılır.
- Gerçek araçla deneme: `CHIBIT_SOR=codex` ile `cargo test --lib chat::tests::sor -- --ignored --nocapture`. Antigravity bununla henüz denenmedi.

## Simgeler ve klasörler
Menüden: bir klasöre sok / çıkar, bir simge taşıt, simgeleri eski yerine koy, simgelere dokunabilsin (izin).
- Yalnız masaüstünde görünen simgelere gider; pencere örtüyorsa gidemez.
- Taşırken simge başının üstünde sallanır, sonra yeni yerine fırlatılır. Gerçek simge baştan varış yerine konur ve o bölgenin duvar kâğıdı resmiyle örtülür (resim yalnız bellekte durur); program kapansa bile simge kaybolmaz.
- Taşıma yalnız simgenin ekrandaki yerini değiştirir; dosya taşınmaz, açılmaz, silinmez. İlk yerler `simge-yerleri.json` içindedir, "eski yerine koy" oradan okur. Windows'ta "Simgeleri otomatik düzenle" açıksa taşımaz.
- Klasöre girince masaüstünden kaybolur; o klasörün penceresi açıksa içinde gezer. 5 dakika sonra kendisi çıkar. Klasör simgesinin üstüne bırakırsan girer, açık klasör penceresinin dışına bırakırsan çıkar.
- Kendiliğinden taşıma en çok 10, klasöre girme 8 dakikada bir. Yalnız `pet.json` içinde `"personality": "curious"` olan karakter yapar (Chiori).

## Simgelerin üstünde durma
Üstünde boyu kadar yer olmayan simgeyi (en üst sıra) hedef seçmez; o sıradaki klasöre altından girer. Zemin bir an örtülürse 0,25 saniye bekler, hemen düşmez. Uzaktaki simgeye atlamaz, önce aşağı iner.

## İmleci havada yakalama
"Kovalamaca" veya "Yanıma gel" sırasında imleç koşarak yetişilemeyecek kadar yüksekteyse karakter `"rise"` değerindeki yoluyla peşinden çıkar, yakalayınca bir an durur, sonra altındaki ilk sağlam yere iner. Aynı yerde duran imleç oyunda bir kez sayılır. Kod: `src/brain/hunt.rs`.

## Sarsılan klasör
Karakter açık bir klasör penceresinin içindeyken pencere hızla sürüklenirse savrulur; iki kez çarparsa durunca başı döner. Yavaş taşımada ayakta kalır. Yalnız Windows'ta.

## Yükseğe çıkma
`pet.json` içindeki `"rise"` belirler: `"rope"` (ip, olağanı), `"glide"` (uçma), `"steps"` (su basamakları), `"cloud"` (bulut).

## Kendiliğinden tepkiler
Hızla geçen fareden ürker, yanında duran fareye selam verir; yeni pencereyi, şarj fişini ve 5 dakikadan uzun aradan sonra dönüşünü fark eder.
Simgeler sessiz modda da çıkar, cümleler çıkmaz (menüden başlatılan oyunun sonucu hariç). Pencerelerin yalnız konumu okunur, başlığı veya içeriği okunmaz.

## Tepsi ve Başlat menüsü
Saatin yanındaki simgeye sol tık karakteri açıp kapatır (çift tık tek sayılır), sağ tık menüyü açar. Karakter kapalıyken simge soluktur ve program tepside bekler. Kapalı bir klasörün içindeyken sol tık onu dışarı çıkarır. "Windows ile başlat" açıksa bilgisayarla birlikte açılır. `--tepsi` seçeneğiyle açılan kopya gizli başlar. "Tepsiye sabitle" Windows 11'in `NotifyIconSettings` kaydındaki `IsPromoted` değerini değiştirir; kayıt yoksa satır çıkmaz. Program ikinci kez açılırsa çalışan kopya kendini gösterir. `araclar/kisayol.ps1` Başlat menüsüne kısayol koyar. "Tamamen kapat" tepsideki simgeyi de kaldırır.

## Başarım
Monitör bilgisi 1,5 saniye bellekte tutulur, simge resimleri yalnız gerekince okunur. Gizliyken ve tam ekranda çizim durur.

## Paketleme
`araclar/paketle.ps1` Windows'ta iki paketi de hazırlar: `paket/Chibit.exe` ve `paket/Chibit-linux-x86_64.tar.gz`. Ayarlar Windows'ta `%LOCALAPPDATA%\Chibit`, Linux'ta `~/.local/share/chibit` altında oluşur.

## Sınırlar
- Oturma karelerinde gözler kapalı; mesajı ayakta verir.
- Birden çok monitör ve %100 dışındaki ekran ölçeği gerçek ekranda denenmedi.
- Menü açıkken gezmez, yanında bekler.
- Linux'ta menüye ölü tuşlarla (^, ¨) ve giriş yöntemleriyle yazılamaz; bütün ekranlar aynı ölçekte sayılır.
