"""Kullanıcının Nilou karelerine rötuş: dış çerçeve silinir, pikseller Chiori'ninkiyle aynı boya gelir, gözler sadeleşir. Yeni poz çizmez.

Kullanım: python -I nilou_rotus.py <eski spritesheet.png> <yeni spritesheet.png>
"""
import sys
from collections import Counter

from PIL import Image

SKIN, DARK, TEAL = (0xFF, 0xEB, 0xCB, 255), (0x28, 0x1C, 0x30, 255), (0x0F, 0x9C, 0xB6, 255)
# Birbirine çok yakın tonlar birleşir; Chiori'de de 21 renk var.
SAME = {"fff5df": "ffebcb", "f8b486": "ffd7ac", "fff6bc": "ffe185", "dba375": "d89846", "c97959": "ab6b36",
        "8c4a43": "765035", "49383e": "765035", "4a2534": "761f2b", "962634": "761f2b", "f56142": "de4736",
        "e96556": "de4736", "ec956e": "ffd7ac", "ff9564": "ff9682", "d9ebf3": "f2fbfa", "ffffff": "f2fbfa",
        "c7edeb": "b6d2df", "91adc6": "b6d2df", "b3fff6": "86cbd9", "18213e": "2c3860", "1b4451": "2c3860",
        "6b5661": "334f7c", "16688c": "529dc1", "59cbbb": "0f9cb6", "217a7b": "0f9cb6"}
rgb = lambda h: tuple(bytes.fromhex(h)) + (255,)
BROWN, GOLD = {rgb("8c4a43"), rgb("765035"), rgb("c97959"), rgb("4a2534"), rgb("49383e")}, rgb("d89846")
SAME = {rgb(a): rgb(b) for a, b in SAME.items()}
light = lambda c: (c[0] * 77 + c[1] * 150 + c[2] * 29) // 256
teal = lambda c: c[3] and c[1] > c[0] + 45 and c[2] > c[0] + 35


def parts(p, box):
    x0, y0, x1, y1 = box
    left = {(x, y) for y in range(y0, y1) for x in range(x0, x1) if teal(p[x, y])}
    while left:
        todo, got = [left.pop()], []
        while todo:
            q = todo.pop()
            got.append(q)
            for n in [(q[0] + a, q[1] + b) for a in (-1, 0, 1) for b in (-1, 0, 1)]:
                if n in left:
                    left.remove(n)
                    todo.append(n)
        xs, ys = [q[0] for q in got], [q[1] for q in got]
        yield min(xs), min(ys), max(xs), max(ys), len(got)


def face(im):
    """Açık gözlerin ve boyundaki taşın yeri (varsa)."""
    p, top = im.load(), im.getbbox()[1]
    found = sorted(parts(p, (0, top + 12, im.width, min(top + 34, im.height))))
    eyes = [q for q in found if q[4] in (4, 5) and q[3] - q[1] == 1 and 17 <= q[1] - top <= 21]
    eyes = [q for q in eyes if any(6 <= abs(q[0] - r[0]) <= 9 for r in eyes)][:2]
    gem = [q for q in found if q[4] in (6, 8) and 25 <= q[1] - top <= 27 and 24 <= q[0] <= 38 and q[2] - q[0] == 2]
    return eyes, gem[0] if gem else None


def retouch(im, last):
    eyes, gem = face(im)
    # Örgü yüze göre hizalanır; yoksa komşu karelerde yüz titrer.
    mid = eyes[0][0] + 1 if eyes else gem[0] + 1 if gem else last
    ox = mid % 2
    p, (w, h) = im.load(), im.size
    top = im.getbbox()[1]
    # Boyundaki kahverengi gölge küçülünce sakal gibi duruyor; kullanıcının çizimindeki altın kolyenin rengini alır.
    neck = eyes[0][0] + 5 if eyes else gem[0] + 1 if gem else None
    for y in range(top + 23, min(top + 31, h)) if neck else ():
        for x in range(max(0, neck - 5), min(w, neck + 6)):
            if p[x, y] in BROWN:
                p[x, y] = GOLD
    clear = lambda x, y: not (0 <= x < w and 0 <= y < h) or not p[x, y][3]
    edge = [(x, y) for y in range(h) for x in range(w) if p[x, y][3] and light(p[x, y]) < 48
            and (clear(x + 1, y) or clear(x - 1, y) or clear(x, y + 1) or clear(x, y - 1))]
    for q in edge:
        p[q] = (0, 0, 0, 0)
    out = Image.new("RGBA", (w // 2, h // 2))
    o = out.load()
    for y in range(out.height):
        for x in range(out.width):
            c = [SAME.get(p[a, b], p[a, b]) for a in (2 * x - ox, 2 * x - ox + 1) for b in (2 * y, 2 * y + 1) if not clear(a, b)]
            if len(c) >= 2:
                n = Counter(c)
                o[x, y] = max(n, key=lambda k: (n[k] * (0.7 if light(k) < 48 else 1), light(k)))
    # Tek kalan noktalar çevresinin rengini alır.
    was = out.copy().load()
    for y in range(1, out.height - 1):
        for x in range(1, out.width - 1):
            near = Counter(was[q] for q in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)))
            c, k = near.most_common(1)[0]
            if was[x, y][3] and c[3] and k >= 3 and was[x, y] not in near:
                o[x, y] = c
    at = [((q[0] + 1 + ox) // 2, (q[1] + 1) // 2, True) for q in eyes]
    if not eyes and gem:
        at = [((gem[0] + 1 + d + ox) // 2, (gem[1] - 6) // 2, False) for d in (-4, 4)]
    hair = {rgb("de4736"), rgb("ba3435"), rgb("761f2b")}
    for x, y, opened in at:
        for a in (-1, 0, 1):
            for b in (-1, 0):
                if 0 <= x + a < out.width and o[x + a, y + b][3] and o[x + a, y + b] not in hair:
                    o[x + a, y + b] = SKIN
    for i, (x, y, opened) in enumerate(at):
        if opened:
            o[x, y - 1], o[x, y] = DARK, TEAL
        else:
            o[x, y] = o[x + (1 if i else -1), y] = DARK
    return out, mid


def main():
    old = Image.open(sys.argv[1]).convert("RGBA")
    new, mid = Image.new("RGBA", old.size), 31
    for r in range(old.height // 208):
        for c in range(8):
            x, y = c * 192, r * 208 + 5
            im = old.crop((x, y, x + 192, y + 198)).resize((64, 66), Image.NEAREST)
            if im.getbbox():
                done, mid = retouch(im, mid)
                new.paste(done.resize((192, 198), Image.NEAREST), (x, y))
    new.save(sys.argv[2], optimize=True)
    print(new.size, "renk", len(new.getcolors(9999)) - 1)


main()
