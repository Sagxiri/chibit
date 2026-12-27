"""Tek bir resmi karakter paketine çevirir. Yeni kare çizmez: her karede aynı resim durur.

python -I tek_resim.py <resim> <çıktı klasörü> <görünen ad>
"""
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw

W, H, COLS, ROWS, FEET, TALL = 192, 208, 8, 9, 203, 194


def clean(im):
    """En büyük parçanın dışındaki lekeleri siler."""
    a = im.getchannel("A").point(lambda v: 255 if v > 40 else 0)
    # Leke aramak küçük kopyada yapılır; büyük resimde yavaş kalır.
    k = max(1, max(im.size) // 314)
    small = a.resize((im.width // k, im.height // k), Image.BOX).point(lambda v: 255 if v else 0)
    px, best, mark = small.load(), (0, 0), 1
    for y in range(small.height):
        for x in range(small.width):
            if px[x, y] == 255:
                ImageDraw.floodfill(small, (x, y), mark)
                n = small.histogram()[mark]
                best, mark = max(best, (n, mark)), min(mark + 1, 254)
    keep = small.point(lambda v: 255 if v == best[1] else 0).resize(im.size, Image.NEAREST)
    out = Image.new("RGBA", im.size)
    out.paste(im, (0, 0), Image.composite(a, Image.new("L", im.size), keep))
    return out.crop(out.getchannel("A").getbbox())


def main(src, dst, name):
    im = clean(Image.open(src).convert("RGBA"))
    if im.height < TALL:
        k = TALL // im.height
        im = im.resize((im.width * k, im.height * k), Image.NEAREST)
    else:
        k = min(TALL / im.height, (W - 4) / im.width)
        im = im.resize((round(im.width * k), round(im.height * k)), Image.LANCZOS)
    sheet = Image.new("RGBA", (W * COLS, H * ROWS))
    for r in range(ROWS):
        for c in range(COLS):
            sheet.paste(im, (c * W + (W - im.width) // 2, r * H + FEET - im.height))
    dst = Path(dst)
    dst.mkdir(parents=True, exist_ok=True)
    sheet.save(dst / "spritesheet.png", optimize=True)
    pet = {"id": dst.name, "displayName": name, "spritesheetPath": "spritesheet.png",
           "license": "unspecified", "personality": "curious", "jump": "run"}
    (dst / "pet.json").write_text(json.dumps(pet, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(name, im.size, (dst / "spritesheet.png").stat().st_size)


main(*sys.argv[1:4])
