"""Layla kare sayfasına yalnız ayakta uyuklama (Idle) animasyonu ekler.

Mevcut 14 satırlık karakter/layla/spritesheet.png dosyasındaki 1..13 satırlarının
tamamını (eski Sit uyku ve Climb bulut uykusu dâhil) piksel piksel korur.
Yalnız Satır 0 (Idle, 6 kare) uykulu baş düşmesi ve irkilerek uyanma ekler;
Idle[0] karesi de menü portresi için birebir korunur.

Kullanım:
  python araclar/layla_v2.py [--preview <klasör>]
"""
import hashlib
import sys
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
SHEET_PATH = ROOT / "karakter" / "layla" / "spritesheet.png"

W, H, FOOT, ZOOM = 192, 208, 203, 6
S = 32
TOP_OFF = FOOT - S * ZOOM  # 11
COLS, ROWS = 8, 14
PRESERVED_ROWS = tuple(range(1, ROWS))


def hx(code, a=255):
    code = code.lstrip("#")
    return (int(code[0:2], 16), int(code[2:4], 16), int(code[4:6], 16), a)


P = {
    "SK": hx("#ffdcc1"),  # ten
    "EY": hx("#3d2330"),  # koyu mürdüm göz / kapalı kirpik
    "GA": hx("#c97925"),  # kehribar göz alt pikseli
    "GL": hx("#ffdb85"),  # parlak altın yıldız
    "HC": hx("#9cdaff"),  # buz camgöbeği
    "HI": hx("#c2f2ff"),  # parlak buz-beyaz
    "WP": hx("#fffaff"),  # saf parıltı beyazı
}


def extract_cell(sheet, row, col):
    return sheet.crop((col * W, row * H + TOP_OFF, col * W + S * ZOOM, row * H + FOOT)).resize(
        (S, S), Image.NEAREST
    )


def hash_preserved(sheet):
    h = hashlib.sha256()
    for r in PRESERVED_ROWS:
        h.update(sheet.crop((0, r * H, W * COLS, (r + 1) * H)).tobytes())
    return h.hexdigest()


def blend_over(dst, x, y, col):
    if not (0 <= x < S and 0 <= y < S):
        return
    sr, sg, sb, sa = col
    if sa == 0:
        return
    if sa == 255:
        dst.putpixel((x, y), col)
        return
    dr, dg, db, da = dst.getpixel((x, y))
    if da == 0:
        dst.putpixel((x, y), col)
        return
    af = sa / 255.0
    ab = da / 255.0
    out_a = af + ab * (1.0 - af)
    if out_a <= 0:
        return
    r = round((sr * af + dr * ab * (1.0 - af)) / out_a)
    g = round((sg * af + dg * ab * (1.0 - af)) / out_a)
    b = round((sb * af + db * ab * (1.0 - af)) / out_a)
    dst.putpixel((x, y), (r, g, b, round(out_a * 255)))


def draw_star(im, cx, cy, bright=True):
    core = P["WP"] if bright else P["HI"]
    edge = P["HI"] if bright else P["HC"]
    blend_over(im, cx, cy, core)
    for dx, dy in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
        blend_over(im, cx + dx, cy + dy, edge)


def set_layla_eyes(im, mode="open", dy=0):
    """Layla ön yüz gözleri (Idle0'daki kesin yer: x=13 ve x=18, y=11..12)."""
    px = im.load()
    y0, y1 = 11 + dy, 12 + dy
    if mode == "half":
        px[13, y0] = P["SK"]
        px[18, y0] = P["SK"]
        px[13, y1] = P["EY"]
        px[18, y1] = P["EY"]
    elif mode == "closed":
        px[13, y0] = P["SK"]
        px[18, y0] = P["SK"]
        px[12, y1] = P["EY"]
        px[13, y1] = P["EY"]
        px[18, y1] = P["EY"]
        px[19, y1] = P["EY"]
    elif mode == "wide":
        px[13, y0] = P["EY"]
        px[18, y0] = P["EY"]
        px[13, y1] = P["GA"]
        px[18, y1] = P["GA"]


def build_idle(idle0):
    """Satır 0 (Idle, 6 kare): Ayakta uyuklayıp baş düşmesi ve irkilerek uyanma."""
    frames = []
    # 0: Orijinal Idle[0] piksel piksel korunur (menü portresi)
    frames.append(idle0.copy())

    # 1: Göz kapakları ağırlaşır (uyku bastırıyor)
    f1 = idle0.copy()
    set_layla_eyes(f1, "half", dy=0)
    blend_over(f1, 24, 6, P["HI"])
    frames.append(f1)

    # 2: Ayakta uyuklama! Baş 1px aşağı düşer, gözler kapanır, buz yıldızı belirir
    f2 = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    f2.paste(idle0.crop((0, 15, S, S)), (0, 15))
    head = idle0.crop((0, 0, S, 15))
    f2.paste(head, (0, 1), head)
    set_layla_eyes(f2, "closed", dy=1)
    draw_star(f2, 25, 5, bright=True)
    frames.append(f2)

    # 3: En derin uyuklama anı (baş düşmüş, sol yanda küçük altın yıldız)
    f3 = f2.copy()
    blend_over(f3, 6, 7, P["GL"])
    draw_star(f3, 26, 4, bright=False)
    frames.append(f3)

    # 4: İrkiliş! Baş hızla dikilir, gözler açılır, tepede küçük uyanma parıltısı
    f4 = idle0.copy()
    set_layla_eyes(f4, "wide", dy=0)
    blend_over(f4, 24, 2, P["WP"])
    blend_over(f4, 25, 3, P["GL"])
    blend_over(f4, 23, 3, P["HI"])
    frames.append(f4)

    # 5: Uykulu bir nefesle temel duruşa dönüş
    f5 = idle0.copy()
    blend_over(f5, 25, 4, P["HI"])
    frames.append(f5)
    return frames


def save_previews(preview_dir, idle_frames, sheet):
    preview_dir.mkdir(parents=True, exist_ok=True)
    z = 6
    cw = S * z
    pad = 10
    lw = 140
    sit_old = [extract_cell(sheet, 5, c) for c in range(8)]
    rows_show = [("00 Idle (Uyuklama)", idle_frames), ("05 Sit (Eski Uyku)", sit_old)]
    rh = cw + pad
    board = Image.new("RGBA", (lw + 8 * (cw + pad) + pad, rh * 4 + pad), (26, 29, 40, 255))
    board.paste(Image.new("RGBA", (board.width, rh * 2 + pad), (242, 244, 248, 255)), (0, rh * 2))
    d = ImageDraw.Draw(board)
    for b, tc in [(0, (226, 232, 240, 255)), (1, (32, 36, 50, 255))]:
        for ri, (nm, fs) in enumerate(rows_show):
            y = (b * 2 + ri) * rh + pad
            d.text((10, y + cw // 2 - 6), nm, fill=tc)
            for ci, im in enumerate(fs):
                up = im.resize((cw, cw), Image.NEAREST)
                board.paste(up, (lw + ci * (cw + pad), y), up)
    board.save(preview_dir / "layla_idle_only_closeup.png")
    print("Layla önizlemesi kaydedildi:", preview_dir)


def main():
    src = Image.open(SHEET_PATH).convert("RGBA")
    assert src.size == (W * COLS, H * ROWS), f"Beklenmeyen Layla boyutu: {src.size}"
    orig_hash = hash_preserved(src)

    idle0 = extract_cell(src, 0, 0)
    idle_frames = build_idle(idle0)

    out = src.copy()
    out.paste(Image.new("RGBA", (W * COLS, H), (0, 0, 0, 0)), (0, 0))
    for c_idx, im in enumerate(idle_frames):
        up = im.resize((S * ZOOM, S * ZOOM), Image.NEAREST)
        out.paste(up, (c_idx * W, TOP_OFF), up)

    assert hash_preserved(out) == orig_hash, "Korunan 1..13 satırları değişmiş!"
    out.save(SHEET_PATH, optimize=True)
    print(f"Layla kaydedildi (yalnız Idle yenilendi, 1..13 korundu): {SHEET_PATH} sha256={orig_hash[:12]}")

    if "--preview" in sys.argv:
        pdir = Path(sys.argv[sys.argv.index("--preview") + 1])
        save_previews(pdir, idle_frames, out)


if __name__ == "__main__":
    main()
