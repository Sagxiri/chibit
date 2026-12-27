"""Kullanıcının Chiori karelerini programın 8 sütunlu sayfa düzenine dizer. Yeni kare çizmez.

Kullanım: python chiori_sayfa.py <Chiori-Piksel/Kareler> <karakter/chiori>
"""
import json
import sys
from pathlib import Path

from PIL import Image

SRC, OUT = Path(sys.argv[1]), Path(sys.argv[2])
W, H, FOOT, ZOOM = 192, 208, 203, 6

# Satır sırası src/types.rs içindeki Anim ile aynı: (dosya, kare numaraları).
ROWS = [
    ("03-Bekleme", [0, 2, 3, 5, 7, 9]),
    ("01-Saga-Yurume", range(0, 16, 2)),
    ("02-Sola-Yurume", range(0, 16, 2)),
    ("05-Tebessum", [4, 6, 7, 8]),
    # Zıplama karesi yok: eğilme, kollar açık gülümseme, eğilme.
    [("04-Selam", 7), ("05-Tebessum", 7), ("05-Tebessum", 8), ("05-Tebessum", 5), ("04-Selam", 7)],
    # Oturma karesi yok: gözleri kapalı eğilerek dinlenir.
    ("04-Selam", [2, 4, 6, 7, 7, 7, 6, 6]),
    ("07-Tamoto", [5, 6, 8, 10, 12, 14]),
    ("06-Cift-Bicak", [2, 4, 6, 9, 11, 13]),
    ("03-Bekleme", [6, 7, 8, 9, 10, 11]),
    # Oyuncak bebek: çağırma, tutma, kaldırma; iki satır.
    ("07-Tamoto", [1, 2, 3, 4, 5, 6, 8, 9]),
    ("07-Tamoto", [10, 11, 12, 13, 14, 17, 18, 19]),
    ("08-Hamle", [2, 4, 6, 7, 8, 9, 10, 14]),
]

meta = json.loads((SRC / "kareler.json").read_text(encoding="utf-8"))
size, cols = meta["frameWidth"], meta["columns"]
assert size == meta["frameHeight"] == W // ZOOM
strips = {}


def frame(name, i):
    assert i < meta["clips"][name]["count"], (name, i)
    if name not in strips:
        strips[name] = Image.open(SRC / f"{name}.png").convert("RGBA")
    x, y = i % cols * size, i // cols * size
    return strips[name].crop((x, y, x + size, y + size))


sheet = Image.new("RGBA", (W * 8, H * len(ROWS)))
for row, spec in enumerate(ROWS):
    cells = spec if isinstance(spec, list) else [(spec[0], i) for i in spec[1]]
    for col, (name, i) in enumerate(cells):
        f = frame(name, i)
        assert f.getchannel("A").getbbox()[3] == size, ("ayak hizası", name, i)
        f = f.resize((size * ZOOM, size * ZOOM), Image.NEAREST)
        sheet.paste(f, (col * W, row * H + FOOT - size * ZOOM))

OUT.mkdir(parents=True, exist_ok=True)
sheet.save(OUT / "spritesheet.png", optimize=True)
pet = {"id": "chiori", "displayName": "Chiori", "spritesheetPath": "spritesheet.png", "license": "unspecified", "personality": "curious", "jump": "run"}
(OUT / "pet.json").write_text(json.dumps(pet, ensure_ascii=False, indent=2), encoding="utf-8")
print("tamam", sheet.size)
