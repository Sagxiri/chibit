# Masaüstü Karakter V2

Masaüstü karakter programının ayrı geliştirme sürümü (`C:\workspace\masaustu-karakter-v2`). Orijinal `C:\workspace\masaustu-karakter` klasörü ellenmedi; pencere sınıfları ve tekil kilit ayrı olduğundan ikisi yan yana çalışabilir (`Local\MasaustuKarakterV2`, `MasaustuKarakterV2`).

## V2 Yenilikleri
- **Karakter kişilikleri (`src/types.rs`, `src/brain.rs`, `src/motion.rs`):** Chiori sakin/chill, Nilou enerjik ve sık dans eden, Layla sürekli yorgun/uykulu (%78 gündüz şekerleme, yavaş nefes ve salınım), Skirk soğuk/ciddi (az yaylanma, sıfır ürkme/dans).
- **Kalabalık masaüstü optimizasyonu (`src/world.rs`, `src/desktop.rs`, `src/stage.rs`):** Monitör/DPI önbelleği (1500 ms), `World::occluders` ile bellek içi görünürlük kontrolü (300 simge `3,91 ms` → `0,0015 ms`), ikon resimlerinin yalnız gerektiğinde yüklenmesi (`MAX_IMAGES = 32`), `Canvas::draw` hızlı yolu ve `Wiggle` tuval yeniden kullanımı.
- **Hareket & simge konum düzeltmeleri (`src/brain.rs`, `src/main.rs`):** Üst sıra masaüstü simgelerinde durabilme (`ICON_HEADROOM`), simge başına medyan genişlik hesabı, tavan sıçrama kırpması, `±8 px` iniş toleransı ve takılma bekçisi (1,8 sn ilerlemesizlikte güvenli kurtarma).
- **Karaktere özel tırmanma/uçma (`"rise"` + 16 kare yönlü animasyon):** Chiori ipek iple tırmanır (`rope`), Skirk Hiçlik halkası ve yıldız tozuyla uçar (`glide`), Layla yıldız yörüngeli bulutla süzülür (`cloud`), Nilou Hydro nilüfer su basamaklarında seker (`steps`) ve 24 karelik Akademiya dansını yapar (`"dance": true`).
- **Chiori ölçüsünde yeniden çizim (`araclar/skirk_sayfa.py`, `layla_sayfa.py`, `nilou_sayfa.py`, `chiori_v2.py`):** Chiori'nin mevcut 11 satırı piksel-piksel korunarak zıplama ve ipek ip tırmanma eklendi; Skirk, Layla ve Nilou tüm satırlarda 3/4 açı, yüksek kontrast ve özel animasyonlarla yenilendi.

## Kullanım
- Aç: `masaustu-karakter.exe`
- Tut ve fırlat: sol tuşla sürükle, bırak. Sallarsan veya sert çarparsa başı döner.
- Okşa: tuşa basmadan üzerinde ileri geri gezdir. Uyurken uyandırmaz.
- İsim çarkı (menünün altında): yandaki isme veya oka tıkla, üstündeyken tekerleği çevir ya da sol/sağ ok tuşuna bas. Çark durunca karakter değişir.
- Tek tık: tepki verir, uyuyorsa uyanır, balonu kapatır. Üst üste tıklarsan kızıp kaçar.
- Sağ tık (karakter veya tepsi simgesi) menüyü açar: sohbet, oyunlar, masaüstü işleri, ayarlar. Dışarı tıklayınca veya Esc ile kapanır; Tab ile düğmeler arasında gezilir.
- Top: fareyle tutup fırlat, koşup vurur. Saklambaç: ekranın altına saklanır, başını çıkarınca tıkla (60 sn).
- Bilgisayarda müzik çalınca dans eder. Yalnız hoparlörün ses düzeyi okunur; ses kaydedilmez, mikrofon kullanılmaz.
- Tam ekran oyun veya videoda kendiliğinden gizlenir.

## Sohbet
Menüdeki satıra yaz, Enter'a bas. Bilgisayardaki Claude Code (Haiku) araçsız ve boş bir klasörde çalışır; Claude kotandan harcar.
- Yalnız yazdıkların, son 8 konuşma, saat ve karakterin o an ne yaptığı gönderilir. Ekranını ve dosyalarını göremez. Konuşma diske kaydedilmez, program kapanınca silinir.
- "Top oynayalım", "yanıma gel", "uyu" gibi isteklerde hareketi de yapar. Yapabilecekleri `src/chat.rs` içindeki sekiz hareketle sınırlıdır.
- Claude uygulaması kurulu ve oturum açık olmalı; değilse menüde söyler.

## Simgeler ve klasörler
Menüden: bir klasöre sok / çıkar, bir simge taşıt, simgeleri eski yerine koy, simgelere dokunabilsin (izin).
- Yalnız masaüstünde görünen simgelere gider; pencere örtüyorsa gidemez.
- Taşırken simge başının üstünde sallanır, sonra yeni yerine fırlatılır. Gerçek simge baştan varış yerine konur ve o bölgenin duvar kâğıdı resmiyle örtülür (resim yalnız bellekte durur); program kapansa bile simge kaybolmaz.
- Taşıma yalnız simgenin ekrandaki yerini değiştirir; dosya taşınmaz, açılmaz, silinmez. İlk yerler `simge-yerleri.json` içindedir, "eski yerine koy" oradan okur. Windows'ta "Simgeleri otomatik düzenle" açıksa taşımaz.
- Klasöre girince masaüstünden kaybolur; o klasörün penceresi açıksa içinde gezer. 5 dakika sonra kendisi çıkar. Klasör simgesinin üstüne bırakırsan girer, açık klasör penceresinin dışına bırakırsan çıkar.
- Kendiliğinden taşıma en çok 10, klasöre girme 8 dakikada bir. Yalnız `pet.json` içinde `"personality": "curious"` olan karakter yapar (Chiori).

## Kendiliğinden tepkiler
Hızla geçen fareden ürker, yanında duran fareye selam verir; yeni pencereyi, şarj fişini ve 5 dakikadan uzun aradan sonra dönüşünü fark eder.
Simgeler sessiz modda da çıkar, cümleler çıkmaz (menüden başlatılan oyunun sonucu hariç). Pencerelerin yalnız konumu okunur, başlığı veya içeriği okunmaz.

## Ayarlar
`ayarlar.json` programın yanındadır. Elle değiştirmeden önce programı kapat; açıkken yazılanlar okunmaz, üzerine yazılabilir.

```json
"exam_dates": [{ "name": "Örnek Ders", "date": "2027-01-15" }]
```

`messages_per_hour`: 0-6 arası, 0 ise kendiliğinden konuşmaz.

## Karakter
`arsiv/ayaka/` kullanıcının isteğiyle kaldırılan pakettir; geri getirmek için klasörü `karakter/` içine taşı. Lisansı `unspecified`, paylaşma. `arsiv/skirk-tek-resim/` Skirk'in eski, hareketsiz hâli.
`karakter/chiori/` mevcut 11 satır piksel-piksel korunarak `araclar/chiori_v2.py` ile 14 satıra genişletildi (özel zıplama + ipek ip tırmanma). `karakter/skirk/` (`araclar/skirk_sayfa.py`, 14 satır, Hiçlik uçuşu), `karakter/layla/` (`araclar/layla_sayfa.py`, 14 satır, bulut süzülmesi) ve `karakter/nilou/` (`araclar/nilou_sayfa.py`, 17 satır, su basamağı süzülmesi + 24 karelik Akademiya dansı) Chiori ölçüsünde yeniden üretildi.
Yeni karakter: `karakter/<ad>/` içine `pet.json` ve sayfa koy, programı yeniden aç, menüden seç.
Biçim: 1536 piksel geniş sayfa, 8 sütun x 9-17 satır, 192x208 kare. 13-14. satırlar sağa ve sola tırmanma/uçma/süzülmedir (`"climb": true`); `"rise"`: `rope` | `glide` | `steps` | `cloud`. 15-17. satırlar özel dans koreografisidir (24 kare, `"dance": true`). 10-12. satırlar (iki satır oyuncak bebek/özel sahne, hamle) isteğe bağlıdır. Satırlar `src/types.rs` içindeki `Anim` sırasındadır.

## Sınırlar
- Hiçbirinde tırmanma karesi yok; yürüme kareleriyle tırmanır.
- Nilou'nun hamle ve çift bıçak karelerinde silah izinin ucu kare kenarında birkaç piksel kesilir.
- Oturma karelerinde gözler kapalı; mesajı ayakta verir.
- Birden çok monitör ve %100 dışındaki ekran ölçeği gerçek ekranda denenmedi.
- Menü açıkken gezmez, yanında bekler.

## Tepsi ve Başlat menüsü
Saatin yanındaki simgeye sol tık karakteri açıp kapatır (çift tık tek sayılır), sağ tık menüyü açar. Karakter kapalıyken simge soluktur ve program tepside bekler. Kapalı bir klasörün içindeyken sol tık onu dışarı çıkarır. "Açılışta tepside beklesin" açıksa Windows ile `--tepsi` seçeneğiyle, gizli başlar. Program ikinci kez açılırsa çalışan kopya kendini gösterir. `araclar/kisayol.ps1` Başlat menüsüne "Chiori" kısayolu koyar. "Tamamen kapat" tepsideki simgeyi de kaldırır.

## Tek resimli karakter
`python -I araclar/tek_resim.py <resim> karakter/<klasör> <ad>` saydam bir resmi pakete çevirir. Her karede aynı resim durur, kol ve bacak oynamaz.

## Huylar
`pet.json` içindeki `"personality"` davranışı, replikleri, sohbet üslubunu, menüdeki altı düğmeyi ve vurgu rengini belirler.

| Değer | Karakter | Kendine özel düğmeler |
|---|---|---|
| `cheerful` | Nilou: neşeli dansçı, müziksiz de dans eder | Dans et, Moral ver, Saklambaç, Kurabiye ver |
| `drowsy` | Layla: uykusuz gökbilimci, gündüz de uyuklar | Ders (40 dk), Haritasını aç, Yıldız yorumu, Kurabiye ver |
| `graceful` | Ayaka (arşivde): nazik, siz diye konuşur | Çay (5 dk), Dans et, Bir dize söyle, Saklambaç |
| `curious` | Chiori: sivri dilli, meraklı terzi | Kombin öner, Bebeğini çağır, Kovalamaca, Top oyna |
| `stern` | Skirk: disiplinli, az konuşur | Odak (25 dk), Antrenman, Öğüt iste, Refleks topu |

Replikler `src/voices.rs` dosyasında; bu program için yazıldı, oyundan alınmadı. Değer yoksa ortak düğmeler ve cümleler kullanılır. Çay ve odak sırasında kendiliğinden konuşmaz, süre dolunca haber verir.

## Paylaşma
`araclar/paketle.ps1` tek dosyalık paketi hazırlar: `paket/Chiori.zip`. Chiori exe içindedir (kareleri kullanıcı çizdi), öbür karakterler girmez. Ayarlar arkadaşının bilgisayarında `%LOCALAPPDATA%\\MasaustuKarakter` altında oluşur. Kullanıcı adı exeye yazılmaz.

## Derleme
Rust ve LLVM-MinGW gerekir. Başka bilgisayarda `.cargo/config.toml` içindeki `linker` yolunu kendi kurulumuna göre değiştir. Depoda hazır exe yoktur, sürümler bölümündedir. `arsiv/` depoya girmez.
Deneme kipi: `KARAKTER_DENEME=<dosya>` ile açılırsa simgeleri hep görünür sayar ve durumunu o dosyaya yazar.
`cargo test`, sonra `cargo build --release`. Exe'yi `target/x86_64-pc-windows-gnullvm/release/` içinden buraya kopyala.
Modüllerin görevi: `SOZLESME.md`.
