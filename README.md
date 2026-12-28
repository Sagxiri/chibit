# Masaüstü Karakter

Masaüstünde yaşayan piksel karakterler. Görev çubuğunda yürür, pencerelerin üstüne tırmanır, müzik çalınca dans eder, arada laf atar.

## Kurulum

Dosyalar [son sürümde](https://github.com/Sagxiri/masaustu-karakter-v2/releases/latest).

**Windows 10 ve 11 (64 bit):** `MasaustuKarakter.exe` dosyasını indir, çift tıkla. Program imzasız olduğu için Windows uyarabilir: **Ek bilgi > Yine de çalıştır**.

**Linux (64 bit):** `MasaustuKarakter-linux-x86_64.tar.gz` dosyasını indir, indirdiğin klasörde çalıştır:

```sh
tar xzf MasaustuKarakter-linux-x86_64.tar.gz
./masaustu-karakter
```

X11 veya XWayland gerekir. Linux'ta masaüstü simgeleriyle oynamaz ve müziğe kendiliğinden dans etmez. Wayland'de yalnız X11 ile çalışan pencerelerin üstüne çıkabilir. GNOME'da tepsi simgesi için AppIndicator eklentisi gerekir; eklenti yoksa gizlenen karakter, programı yeniden açınca geri gelir.

## Kullanım

| | |
|---|---|
| **Sağ tık** | Menü: oyunlar, sohbet, ayarlar, karakter seçimi |
| **Sürükle** | Tut, taşı, fırlat |
| **Üzerinde gezdir** | Okşa |
| **Tepsi simgesi** | Sol tık açıp kapatır, sağ tık menüyü açar |

| Karakter | Huyu | Yükseğe nasıl çıkar |
|---|---|---|
| Chiori | Sakin, meraklı | İple |
| Layla | Hep uykulu | Bulutla |
| Nilou | Enerjik, dans etmeyi sever | Su basamaklarıyla |
| Saber | Ciddi, yemeye düşkün | İple |
| Skirk | Soğuk, az konuşur | Uçarak |

Kaldırmak için menüden **Tamamen kapat** de, programı ve ayar klasörünü sil: Windows'ta `%LOCALAPPDATA%\MasaustuKarakterV2`, Linux'ta `~/.local/share/masaustu-karakter`. "Açılışta tepside beklesin" açıksa önce onu kapat.

## Gizlilik

- Dosyalarını açmaz, taşımaz, silmez. Yalnız masaüstü simgelerinin yerini değiştirebilir; menüden kapatılır.
- Ses kaydetmez, yalnız hoparlörün ses düzeyini okur.
- İnternete yalnız sohbet yazınca bağlanır. Sohbet isteğe bağlıdır, bilgisayarında Claude Code kurulu olmasını ister ve kendi kotandan harcar.

## Geliştirme

Rust ile yazıldı. Derleme ve karakter ekleme: [belgeler/GELISTIRME.md](belgeler/GELISTIRME.md). Sürüm notları: [DEGISIKLIKLER.md](DEGISIKLIKLER.md).

---

Resmi olmayan bir hayran projesidir; HoYoverse ve TYPE-MOON ile bağlantısı yoktur. Chiori, Layla, Nilou ve Skirk HoYoverse'ün, Saber TYPE-MOON'un karakteridir.
