"""Kullanıcının getirdiği Skirk, Nilou ve Layla karelerini programın sayfa düzenine dizer. Yeni kare çizmez.

Kullanım: python -I kare_dizici.py <Kareler klasörü> <karakter/klasör> <skirk|nilou|layla>
"""
import json
import sys
from pathlib import Path

from PIL import Image

W, H, FOOT = 192, 208, 203
SRC, OUT, WHO = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3]
# Satırlar src/types.rs içindeki Anim sırasında; bir satır en çok 8 kare.
SETS = {
    "skirk": {
        "json": "kareler.json", "count": "count", "zoom": 6, "left": 0, "floor": 32,
        "pet": {"id": "skirk", "displayName": "Skirk", "personality": "stern"},
        "rows": [
            ("03-Bekleme", [0, 2, 3, 5, 7, 9]),
            ("01-Saga-Yurume", range(0, 16, 2)),
            ("02-Sola-Yurume", range(0, 16, 2)),
            ("05-Tebessum", [4, 6, 7, 8]),
            [("04-Selam", 7), ("05-Tebessum", 7), ("05-Tebessum", 8), ("05-Tebessum", 5), ("04-Selam", 7)],
            # Kristalin yanında dinlenme.
            ("11-Kristal", [3, 4, 5, 9, 10, 11, 13, 14]),
            ("04-Selam", [3, 4, 10, 11, 10, 4]),
            ("06-Cift-Bicak", [5, 6, 8, 9, 11, 13]),
            ("03-Bekleme", [6, 7, 8, 9, 10, 11]),
            # Yarık: 0-4 içine girer, 5-12 yalnız yarık görünür, 13-15 çıkar.
            ("12-Yarik", [5, 6, 7, 8, 9, 10, 11, 12]),
            ("12-Yarik", [13, 14, 13, 12, 11, 16, 17, 18]),
            ("08-Hamle", [2, 4, 6, 7, 8, 9, 10, 14]),
        ],
    },
    "layla": {
        "json": "kareler.json", "count": "count", "zoom": 6, "left": 16, "floor": 44,
        "pet": {"id": "layla", "displayName": "Layla", "personality": "drowsy"},
        "rows": [
            ("01-Bekleme", [0, 3, 5, 7, 9, 13]),
            ("02-Saga-Yuru", range(0, 16, 2)),
            ("03-Sola-Yuru", range(0, 16, 2)),
            ("16-Kart-Pozu", [2, 4, 30, 4]),
            ("06-Sicrama", [2, 7, 10, 13, 16]),
            ("15-Uyku", [2, 4, 5, 6, 7, 8, 7, 6]),
            [("01-Bekleme", 3), ("16-Kart-Pozu", 4), ("01-Bekleme", 5), ("16-Kart-Pozu", 30), ("01-Bekleme", 4), ("16-Kart-Pozu", 2)],
            ("16-Kart-Pozu", [8, 10, 14, 18, 22, 26]),
            ("01-Bekleme", [7, 8, 9, 10, 11, 12]),
            # Yıldız haritası: 0-4 açar, 5-12 bakar, 13-15 kaldırır.
            ("14-Yildiz-Haritasi", [6, 9, 48, 39, 42, 42, 45, 42]),
            ("14-Yildiz-Haritasi", [39, 42, 45, 45, 42, 48, 51, 54]),
            [("08-Yuklu-Vurus", 2), ("08-Yuklu-Vurus", 26), ("08-Yuklu-Vurus", 10), ("08-Yuklu-Vurus", 12),
             ("07-Uclu-Kilic", 14), ("07-Uclu-Kilic", 16), ("08-Yuklu-Vurus", 28), ("08-Yuklu-Vurus", 30)],
        ],
    },
    "nilou": {
        "json": "Nilou.json", "count": "frames", "zoom": 3, "left": 12, "floor": 64,
        "pet": {"id": "nilou", "displayName": "Nilou", "personality": "cheerful"},
        "rows": [
            ("03-Bekleme", [0, 12, 24, 48, 6, 66]),
            ("01-Saga-Yurume", range(0, 24, 3)),
            ("02-Sola-Yurume", range(0, 24, 3)),
            ("05-Tebessum", [24, 30, 36, 42]),
            [("04-Selam", 30), ("05-Tebessum", 30), ("05-Tebessum", 36), ("05-Tebessum", 24), ("04-Selam", 30)],
            ("04-Selam", [12, 18, 24, 27, 30, 33, 36, 33]),
            ("05-Tebessum", [12, 18, 24, 30, 36, 42]),
            ("06-Cift-Bicak", [18, 24, 30, 36, 54, 72]),
            ("03-Bekleme", [48, 54, 60, 66, 72, 78]),
            ("07-Tamoto", [12, 15, 18, 21, 24, 30, 36, 42]),
            ("07-Tamoto", [48, 60, 66, 72, 84, 96, 102, 108]),
            ("08-Hamle", [6, 12, 18, 24, 30, 36, 42, 54]),
        ],
    },
}
S = SETS[WHO]
meta = json.loads((SRC / S["json"]).read_text(encoding="utf-8"))
cw, ch = meta.get("size") or (meta["frameWidth"], meta["frameHeight"])
z, wide = S["zoom"], W // S["zoom"]
strips = {}


DARK, PINK = (0x39, 0x0F, 0x2D), (0xE5, 0x47, 0x6E)


def calm_eyes(im):
    """Skirk'ün gözünü Chiori'nin biçimine getirir: açık göz iki koyu piksel, gülen göz düz çizgi."""
    p = im.load()
    at = lambda x, y: p[x, y][:3] if 0 <= x < im.width and 0 <= y < im.height and p[x, y][3] else None
    spots = [(x, y) for y in range(im.height) for x in range(im.width) if at(x, y) == DARK]
    for x, y in spots:
        if at(x, y + 1) == PINK:
            p[x, y + 1] = p[x, y]
        elif at(x - 1, y + 1) == at(x + 1, y + 1) == DARK != at(x, y + 1):
            p[x, y], p[x, y + 1] = p[x, y + 1], p[x, y]
    return im


def loose_bits(im, left, right):
    """Pencerenin kenarında yarım kalacak, gövdeye değmeyen parçaları (Z harfi, yıldız) siler."""
    p, seen, parts = im.load(), set(), []
    for start in ((x, y) for y in range(im.height) for x in range(im.width)):
        if start in seen or not p[start][3]:
            continue
        todo, part = [start], []
        seen.add(start)
        while todo:
            x, y = todo.pop()
            part.append((x, y))
            for q in ((x + a, y + b) for a in (-1, 0, 1) for b in (-1, 0, 1)):
                if q not in seen and 0 <= q[0] < im.width and 0 <= q[1] < im.height and p[q][3]:
                    seen.add(q)
                    todo.append(q)
        parts.append(part)
    for part in sorted(parts, key=len)[:-1]:
        if any(not left <= x < right for x, _ in part):
            for q in part:
                p[q] = (0, 0, 0, 0)
    return im


def frame(name, i):
    assert i < meta["clips"][name][S["count"]], (name, i)
    if name not in strips:
        strips[name] = Image.open(SRC / f"{name}.png").convert("RGBA")
    x, y = i % 8 * cw, i // 8 * ch
    whole = strips[name].crop((x, y, x + cw, y + ch))
    left, floor = S["left"], S["floor"]
    if WHO == "skirk":
        calm_eyes(whole)
    if WHO == "layla":
        loose_bits(whole, left, left + wide)
        if name == "06-Sicrama":
            # Havada yükselmeyi program yapar; kare ayak çizgisine indirilir.
            floor = whole.getchannel("A").getbbox()[3]
    cut = whole.crop((left, max(0, floor - FOOT // z), left + wide, floor))
    seen = lambda im: sum(im.getchannel("A").histogram()[1:])
    if seen(whole) != seen(cut):
        print("kenarda kalan piksel:", name, i, seen(whole) - seen(cut))
    return cut.resize((cut.width * z, cut.height * z), Image.NEAREST)


sheet = Image.new("RGBA", (W * 8, H * len(S["rows"])))
for r, spec in enumerate(S["rows"]):
    cells = spec if isinstance(spec, list) else [(spec[0], i) for i in spec[1]]
    for c, (name, i) in enumerate(cells):
        f = frame(name, i)
        sheet.paste(f, (c * W, r * H + FOOT - f.height))
OUT.mkdir(parents=True, exist_ok=True)
sheet.save(OUT / "spritesheet.png", optimize=True)
pet = S["pet"] | {"spritesheetPath": "spritesheet.png", "license": "unspecified", "jump": "run"}
(OUT / "pet.json").write_text(json.dumps(pet, ensure_ascii=False, indent=2), encoding="utf-8")
print(WHO, sheet.size)
