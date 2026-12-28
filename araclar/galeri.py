"""README galerisindeki GIF'leri karakter sayfalarından üretir: galeri.py

Kareler karakter/<ad>/spritesheet.png içinden olduğu gibi alınır; yalnız arkasına
düz bir zemin konur. Çıktılar belgeler/gorsel/<ad>.gif.
"""
from PIL import Image, ImageDraw

from marka import GOK, HEDEF, LACIVERT, SARI

KARE_EN, KARE_BOY, AYAK = 192, 208, 203
EN, BOY, CUBUK = 216, 232, 16
SAG, ALT = 20, 14  # yazıyla arasındaki saydam boşluk
BOS = (255, 0, 255)

# (satır, ilk kare, kare sayısı, kare başına ms, tekrar)
BEKLE = (0, 0, 6, 180, 1)
SAHNELER = {
    "chiori": [BEKLE, (9, 0, 16, 130, 1), (11, 0, 8, 90, 1)],
    "layla": [BEKLE, (9, 0, 16, 150, 1), (5, 0, 8, 260, 1)],
    "nilou": [BEKLE, (14, 0, 24, 100, 1)],
    "saber": [BEKLE, (9, 0, 16, 130, 1), (11, 0, 8, 90, 1)],
    "skirk": [BEKLE, (7, 0, 6, 100, 1), (11, 0, 8, 90, 1), (12, 2, 4, 140, 2)],
}


def kareler(ad):
    sayfa = Image.open(HEDEF.parent.parent / "karakter" / ad / "spritesheet.png").convert("RGBA")
    zemin = Image.new("RGBA", (EN, BOY), GOK)
    d = ImageDraw.Draw(zemin)
    d.rectangle([0, BOY - CUBUK, EN, BOY], fill=LACIVERT)
    d.rectangle([EN // 2 - 15, BOY - 5, EN // 2 + 14, BOY - 3], fill=SARI)
    for satir, ilk, sayi, ms, tekrar in SAHNELER[ad]:
        for i in list(range(ilk, ilk + sayi)) * tekrar:
            x, y = i % 8 * KARE_EN, (satir + i // 8) * KARE_BOY
            kare = sayfa.crop((x, y, x + KARE_EN, y + KARE_BOY))
            im = zemin.copy()
            im.alpha_composite(kare, ((EN - KARE_EN) // 2, BOY - CUBUK - AYAK))
            yield im.convert("RGB"), ms


def kaydet(ad):
    hepsi = list(kareler(ad))
    serit = Image.new("RGB", (EN * len(hepsi), BOY + 1), BOS)
    for i, (im, _) in enumerate(hepsi):
        serit.paste(im, (i * EN, 0))
    palet = serit.quantize(128, dither=Image.Dither.NONE)
    saydam = palet.getpixel((0, BOY))
    resimler = []
    for im, _ in hepsi:
        tam = Image.new("RGB", (EN + SAG, BOY + ALT), BOS)
        tam.paste(im, (0, 0))
        resimler.append(tam.quantize(palette=palet, dither=Image.Dither.NONE))
    yol = HEDEF / f"{ad}.gif"
    resimler[0].save(yol, save_all=True, append_images=resimler[1:], duration=[ms for _, ms in hepsi], loop=0, transparency=saydam, disposal=1, optimize=False)
    print(yol.name, len(hepsi), "kare", yol.stat().st_size)


if __name__ == "__main__":
    for ad in SAHNELER:
        kaydet(ad)