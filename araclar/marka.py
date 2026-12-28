"""Chibit logosunu, indirme düğmelerini ve paylaşım görselini üretir: marka.py

Çıktılar belgeler/gorsel/ içine yazılır. Yalnız Pillow ister. Bütün çizimler ve
harfler bu dosyadaki piksel ızgaralarından gelir; yazı tipi dosyası kullanılmaz.
"""
from pathlib import Path

from PIL import Image, ImageDraw

HEDEF = Path(__file__).resolve().parent.parent / "belgeler" / "gorsel"

LACIVERT, GOK, KAGIT = "#1f2a4a", "#bfd9f2", "#fbfcff"
SARI, KEHRIBAR, ISIK = "#ffc845", "#d9922a", "#ffe08a"

KLASOR = """
.AAAAA..........
AAAAAAA.........
AAAAAAAAAAAAAAAA
ANNNNNNNNNNNNNNA
ANNNGGNNNNGGNNNA
ANNNGGNNNNGGNNNA
ANNNGGNNNNGGNNNA
ANNNNNNNNNNNNNNA
LLLLLLLLLLLLLLLL
YYYYYYYYYYYYYYYY
YYYYYYYYYYYYYYYY
YYYYYYYYYYYYYYYY
YYYYYYYYYYYYYYYY
.YYYYYYYYYYYYYY.
"""
RENK = {"A": KEHRIBAR, "N": LACIVERT, "G": KAGIT, "L": ISIK, "Y": SARI}

# Logo harfleri: 2 birim kalın, i noktaları sarı (O).
LOGO = {
    "c": "....../....../....../....../.xxxx./xxxxxx/xx..xx/xx..../xx..xx/xxxxxx/.xxxx.",
    "h": "xx..../xx..../xx..../xx..../xxxxx./xxxxxx/xx..xx/xx..xx/xx..xx/xx..xx/xx..xx",
    "i": "OO/OO/../../xx/xx/xx/xx/xx/xx/xx",
    "b": "xx..../xx..../xx..../xx..../xxxxx./xxxxxx/xx..xx/xx..xx/xx..xx/xxxxxx/xxxxx.",
    "t": "...../...../xx.../xx.../xxxxx/xxxxx/xx.../xx.../xx.../xxxxx/.xxxx",
}

# Küçük harfler: 7 satır gövde, isteğe bağlı 2 satır kuyruk.
YAZI = {
    "a": "//.xx./...x/.xxx/x..x/.xxx", "b": "x.../x.../xxx./x..x/x..x/x..x/xxx.",
    "c": "//.xxx/x.../x.../x.../.xxx", "ç": "//.xxx/x.../x.../x.../.xxx/..x./.x..",
    "d": "...x/...x/.xxx/x..x/x..x/x..x/.xxx", "e": "//.xx./x..x/xxxx/x.../.xxx",
    "f": ".xx/x../xxx/x../x../x../x..", "g": "//.xxx/x..x/x..x/x..x/.xxx/...x/xxx.",
    "h": "x.../x.../xxx./x..x/x..x/x..x/x..x", "i": "x/./x/x/x/x/x", "ı": "././x/x/x/x/x",
    "k": "x.../x.../x..x/x.x./xx../x.x./x..x", "l": "x/x/x/x/x/x/x",
    "m": "//xx.x./x.x.x/x.x.x/x.x.x/x.x.x", "n": "//xxx./x..x/x..x/x..x/x..x",
    "o": "//.xx./x..x/x..x/x..x/.xx.", "p": "//xxx./x..x/x..x/x..x/xxx./x.../x...",
    "r": "//x.x/xx./x../x../x..", "s": "//.xxx/x.../.xx./...x/xxx.",
    "ş": "//.xxx/x.../.xx./...x/xxx./.x../x...", "t": "x../x../xxx/x../x../x../.xx",
    "u": "//x..x/x..x/x..x/x..x/.xxx", "ü": "x..x//x..x/x..x/x..x/x..x/.xxx",
    "v": "//x...x/x...x/.x.x./.x.x./..x..", "w": "//x...x/x.x.x/x.x.x/x.x.x/.x.x.",
    "x": "//x..x/x..x/.xx./x..x/x..x", "y": "//x..x/x..x/x..x/x..x/.xxx/...x/xxx.",
    "D": "xxx./x..x/x..x/x..x/x..x/x..x/xxx.", "L": "x.../x.../x.../x.../x.../x.../xxxx",
    "P": "xxx./x..x/x..x/xxx./x.../x.../x...", "W": "x...x/x...x/x...x/x.x.x/x.x.x/x.x.x/.x.x.",
    ".": "//////x", " ": "..",
}
INDIR = "...xx.../...xx.../...xx.../.xxxxxx./..xxxx../...xx.../......../xxxxxxxx"


def izgara(metin, ayrac="/"):
    satirlar = metin.strip("\n").split(ayrac)
    en = max(map(len, satirlar))
    return [s.ljust(en, ".") for s in satirlar]


def noktalar(g, x=0, y=0, renk=None):
    """Aynı renkli komşu pikselleri yatay çubuklar halinde verir: (x, y, en, renk)."""
    for j, satir in enumerate(g):
        i = 0
        while i < len(satir):
            k = i
            while k < len(satir) and satir[k] == satir[i]:
                k += 1
            if satir[i] != ".":
                yield x + i, y + j, k - i, (renk or {}).get(satir[i], satir[i])
            i = k


def dizi(metin, harfler, bosluk, x=0, y=0, renk=None):
    out = []
    for h in metin:
        g = izgara(harfler[h])
        out += noktalar(g, x, y, renk)
        x += len(g[0]) + bosluk
    return out, x - bosluk


def svg(en, boy, birim, cubuklar, ad, ek="", olcek=1):
    govde = "".join(f'<rect x="{x}" y="{y}" width="{w}" height="1" fill="{r}"/>' for x, y, w, r in cubuklar)
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{en * birim}" height="{boy * birim}" viewBox="0 0 {en} {boy}" '
            f'shape-rendering="crispEdges" role="img" aria-label="{ad}"><title>{ad}</title>{govde}{ek}</svg>\n')


KLASOR_G = izgara(KLASOR, "\n")
GOZSUZ = [s.replace("G", "N") for s in KLASOR_G]


def gozler(x, y):
    """Arada bir kırpılan gözler; hareket azaltma açıksa sabit kalır."""
    acik = "".join(f'<rect x="{x + i}" y="{y + 4}" width="2" height="3" fill="{KAGIT}"/>' for i in (4, 10))
    kapali = "".join(f'<rect x="{x + i}" y="{y + 6}" width="2" height="1" fill="{KAGIT}"/>' for i in (4, 10))
    return ("<style>.k{opacity:0}.a{animation:a 5s steps(1) infinite}.k{animation:k 5s steps(1) infinite}"
            "@keyframes a{0%,94%{opacity:1}95%,98%{opacity:0}99%{opacity:1}}@keyframes k{0%,94%{opacity:0}95%,98%{opacity:1}99%{opacity:0}}"
            "@media (prefers-reduced-motion:reduce){.a,.k{animation:none}}</style>"
            f'<g class="a">{acik}</g><g class="k">{kapali}</g>')


def logo(renk):
    harfler, en = dizi("chibit", LOGO, 2, 21, 2, {"x": renk, "O": SARI})
    return svg(en + 1, 15, 8, list(noktalar(GOZSUZ, 1, 0, RENK)) + harfler, "Chibit", gozler(1, 0))


def dugme(metin, zemin, kenar):
    yazi, son = dizi(metin, YAZI, 1, 17, 6, {"x": LACIVERT})
    en, boy = son + 7, 20
    kutu = [(1 if y in (0, boy - 1) else 0, y, en - (2 if y in (0, boy - 1) else 0), kenar if y >= boy - 2 else zemin) for y in range(boy)]
    return svg(en, boy, 2, kutu + list(noktalar(izgara(INDIR), 5, 5, {"x": LACIVERT})) + yazi, metin)


def boya(d, cubuklar, birim, ox, oy):
    for x, y, w, r in cubuklar:
        d.rectangle([ox + x * birim, oy + y * birim, ox + (x + w) * birim - 1, oy + (y + 1) * birim - 1], fill=r)


def paylasim(slogan):
    en, boy, cubuk = 1280, 640, 72
    im = Image.new("RGB", (en, boy), GOK)
    d = ImageDraw.Draw(im)
    d.rectangle([0, boy - cubuk, en, boy], fill=LACIVERT)
    birim = 22
    boya(d, noktalar(KLASOR_G, 0, 0, RENK), birim, en - 96 - 16 * birim, boy - cubuk - 14 * birim)
    d.rectangle([en - 96 - 10 * birim, boy - 14, en - 96 - 6 * birim, boy - 9], fill=SARI)
    harfler, _ = dizi("chibit", LOGO, 2, 0, 0, {"x": LACIVERT, "O": KEHRIBAR})
    boya(d, harfler, 17, 96, 150)
    for i, satir in enumerate(slogan):
        boya(d, dizi(satir, YAZI, 1, 0, 0, {"x": LACIVERT})[0], 5, 96, 382 + i * 56)
    boya(d, dizi("Windows   Linux", YAZI, 1, 0, 0, {"x": GOK})[0], 3, 96, boy - cubuk + 26)
    return im


if __name__ == "__main__":
    HEDEF.mkdir(parents=True, exist_ok=True)

    def yaz(ad, t):
        (HEDEF / ad).write_bytes(t.encode("utf-8"))

    yaz("logo-acik.svg", logo(LACIVERT))
    yaz("logo-koyu.svg", logo(KAGIT))
    yaz("simge.svg", svg(16, 14, 16, noktalar(GOZSUZ, 0, 0, RENK), "Chibit", gozler(0, 0)))
    yaz("windows-en.svg", dugme("Download for Windows", SARI, KEHRIBAR))
    yaz("linux-en.svg", dugme("Download for Linux", GOK, "#8fb4d9"))
    yaz("windows-tr.svg", dugme("Windows için indir", SARI, KEHRIBAR))
    yaz("linux-tr.svg", dugme("Linux için indir", GOK, "#8fb4d9"))
    paylasim(["Pixel company", "for your desktop."]).save(HEDEF / "paylasim.png", optimize=True)
    print(*sorted(f"{p.name} {p.stat().st_size}" for p in HEDEF.iterdir()), sep="\n")