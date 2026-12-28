<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="belgeler/gorsel/logo-koyu.svg">
  <img src="belgeler/gorsel/logo-acik.svg" alt="Chibit" width="420">
</picture>

**Masaüstünde piksel arkadaşlar.**

[English](README.md) | Türkçe

[![Release](https://img.shields.io/github/v/release/Sagxiri/chibit?label=release&color=ffc845&labelColor=1f2a4a)](https://github.com/Sagxiri/chibit/releases/latest)
![Windows 10/11, Linux X11](https://img.shields.io/badge/platform-Windows%2010%2F11%20%7C%20Linux%20X11-bfd9f2?labelColor=1f2a4a)
[![Linux](https://github.com/Sagxiri/chibit/actions/workflows/linux.yml/badge.svg?branch=main)](https://github.com/Sagxiri/chibit/actions/workflows/linux.yml)
[![Windows](https://github.com/Sagxiri/chibit/actions/workflows/windows.yml/badge.svg?branch=main)](https://github.com/Sagxiri/chibit/actions/workflows/windows.yml)

<a href="https://github.com/Sagxiri/chibit/releases/latest/download/Chibit.exe"><img src="belgeler/gorsel/windows-tr.svg" alt="Windows için indir" height="44"></a>
<a href="https://github.com/Sagxiri/chibit/releases/latest/download/Chibit-linux-x86_64.tar.gz"><img src="belgeler/gorsel/linux-tr.svg" alt="Linux için indir" height="44"></a>

<img src="belgeler/gorsel/demo.gif" alt="Chibit masaüstünde çalışıyor: karakterler yürüyor, pencereden iniyor, gösteri yapıyor ve menü açılıyor" width="800">

<sub>Linux'ta çalışan programdan kaydedildi.</sub>

</div>

Chibit masaüstüne küçük bir piksel karakter koyar. Görev çubuğunda yürür, pencerelerin üstüne çıkar, farene tepki verir, arada laf atar. Beş karakterden birini seçersin; her birinin huyu ayrı.

## Karakterler

<table>
<tr>
<td width="180"><img src="belgeler/gorsel/chiori.gif" alt="Chiori bebeğini çağırıyor ve kılıcını savuruyor" width="160"></td>
<td>

### Chiori
Sakin, meraklı, sivri dilli terzi. Bebeğini çağırır, kombin önerir, iple tırmanır.

Windows'ta kendi başına da keşfe çıkar: masaüstündeki klasörlere girer, simgeleri taşır.

</td>
</tr>
<tr>
<td width="180"><img src="belgeler/gorsel/layla.gif" alt="Layla yıldız haritasını açıyor, sonra uyuyor" width="160"></td>
<td>

### Layla
Hep uykusuz. Yıldız haritasına bakar, 40 dakikalık derste sana eşlik eder, gündüz de uyuklar, küçük bir bulutla gezer.

</td>
</tr>
<tr>
<td width="180"><img src="belgeler/gorsel/nilou.gif" alt="Nilou dans ediyor" width="160"></td>
<td>

### Nilou
Neşeli, yerinde duramaz. Kendine ait 24 karelik dansı var, saklambaç oynar, su basamaklarından seker.

</td>
</tr>
<tr>
<td width="180"><img src="belgeler/gorsel/saber.gif" alt="Saber yemek yiyor, sonra kılıcını savuruyor" width="160"></td>
<td>

### Saber
Ciddi, ama yemeğe düşkün. Seçilince selam verir, isteyince yemeğini yer, iki elle kılıç savurur, altın ve yeşil iz bırakarak uçar.

</td>
</tr>
<tr>
<td width="180"><img src="belgeler/gorsel/skirk.gif" alt="Skirk kılıçlarını çaprazlıyor ve havada süzülüyor" width="160"></td>
<td>

### Skirk
Soğuk, az konuşur. Çift kılıçla çalışır, 25 dakikalık odak süresi tutar, havada uyur, tırmanmak yerine uçar.

</td>
</tr>
</table>

## Kullanım

| | |
|---|---|
| **Sağ tık** | Menü: oyunlar, sohbet, ayarlar, karakter seçimi |
| **Sürükle** | Tut, taşı, fırlat |
| **Üzerinde gezdir** | Okşa |
| **Tepsi simgesi** | Sol tık açıp kapatır, sağ tık menüyü açar |

Top, kovalamaca ve saklambaç var. Hızlı fareye, yeni pencereye ve aradan sonra dönüşüne tepki verir. Windows'ta müzik çalınca dans da eder.

## Altyapı

- **Rust ile yazıldı, web görünümü yok.** Windows'ta Win32, Linux'ta X11 ile çizer.
- **İndirmesi yaklaşık 2 MB.** Beş karakter tek dosyanın içinde, kurulum yok.
- **Araya girmez.** Karakter gizliyken veya tam ekran bir program açıkken çizim durur.

## Gizlilik

- Dosyalarını açmaz, taşımaz, silmez. Windows'ta yalnız masaüstü simgelerinin yerini değiştirebilir; menüden kapatılır.
- Ses kaydetmez. Windows'ta yalnız hoparlörün ses düzeyini okur.
- Sohbete yazmadıkça internete bağlanmaz.
- **Sohbet isteğe bağlıdır.** Bilgisayarında kurulu [Claude Code](https://claude.com/product/claude-code)'u araçsız çalıştırır ve kendi kotandan harcar. Yazdığın, son 8 konuşma, saat ve karakterin o an ne yaptığı gönderilir. Ekranını ve dosyalarını göremez.

## Kurulum

**Windows 10 ve 11 (64 bit).** [`Chibit.exe`](https://github.com/Sagxiri/chibit/releases/latest/download/Chibit.exe) dosyasını indir, çift tıkla. Program imzasız olduğu için Windows uyarabilir: **Ek bilgi > Yine de çalıştır**.

**Linux (64 bit).** [`Chibit-linux-x86_64.tar.gz`](https://github.com/Sagxiri/chibit/releases/latest/download/Chibit-linux-x86_64.tar.gz) dosyasını indir, indirdiğin klasörde çalıştır:

```sh
tar xzf Chibit-linux-x86_64.tar.gz
./chibit
```

<details>
<summary><b>Linux'taki sınırlar</b></summary>

- X11 veya XWayland gerekir. Wayland'de yalnız X11 ile çalışan pencerelerin üstüne çıkabilir.
- Masaüstü simgeleriyle oynamaz ve müziğe kendiliğinden dans etmez.
- GNOME'da tepsi simgesi için AppIndicator eklentisi gerekir; eklenti yoksa gizlenen karakter, programı yeniden açınca geri gelir.
- Linux için ilk sürümdür. Wayland, tepsi simgesi ve birden fazla ekran gerçek bir bilgisayarda denenmedi.

</details>

**0.4.0'dan geçiş.** Önce eski programı **Tamamen kapat** ile kapat. Ayarların kendiliğinden taşınır.

**Kaldırma.** "Açılışta tepside beklesin" açıksa önce onu kapat. Menüden **Tamamen kapat** de, sonra programı ve ayar klasörünü sil: Windows'ta `%LOCALAPPDATA%\Chibit`, Linux'ta `~/.local/share/chibit`.

## Katkı

Hata bildirimi ve katkı Türkçe veya İngilizce olabilir. Başlangıç: [CONTRIBUTING.md](CONTRIBUTING.md). Güvenlik sorunları: [SECURITY.md](SECURITY.md). Derleme ve karakter ekleme: [belgeler/GELISTIRME.md](belgeler/GELISTIRME.md). Sürüm notları: [DEGISIKLIKLER.md](DEGISIKLIKLER.md).

## Lisans ve hak sahipleri

**Kod** [MIT lisanslıdır](LICENSE). **Karakterler değildir:** Chibit resmi olmayan, ticari olmayan bir hayran projesidir; HoYoverse ve TYPE-MOON ile bağlantısı yoktur. Chiori, Layla, Nilou ve Skirk HoYoverse'ün, Saber TYPE-MOON'un karakteridir. Ayrıntı: [NOTICE.md](NOTICE.md).
