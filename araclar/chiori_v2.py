"""Chiori V2 kare sayfası üreticisi (tahribatsız).

Mevcut 12 satırlık Chiori sayfasındaki 0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 11 satırlarını
piksel piksel %100 birebir korur. Yalnız:
  - Satır 4  (Jump, 5 kare): sakin ve zarif terzi zıplaması
  - Satır 12 (ClimbRight, 8 kare): E yeteneği (Fluttering Hasode) — hedef nokta parlar,
             Chiori altın ışık çizgisiyle oraya atılır ve gittiği yere toka çiçeği partikülleri yayar
  - Satır 13 (ClimbLeft, 8 kare): E yeteneğinin sola aynalanmış hâli
satırlarını Chiori'nin kendi kesin paleti ve baş/kimono/bot pikselleriyle ekler.

Kullanım:
  python chiori_v2.py [--preview <önizleme_klasörü>]
"""
import hashlib
import json
import math
import sys
from pathlib import Path

from PIL import Image, ImageDraw

W, H, FOOT, ZOOM = 192, 208, 203, 6
GRID = 32
TOP_OFF = FOOT - GRID * ZOOM  # 11
SHEET_W = W * 8               # 1536
TARGET_ROWS = 14
SHEET_H = H * TARGET_ROWS     # 2912

PRESERVED_ROWS = (0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 11)
EXPECTED_PRESERVED_SHA256 = "48a62e067014bd415a08bf12b0f9ffddcc41b93f61f53b9d127ea63638fca782"

ROOT = Path(__file__).resolve().parent.parent
CHIORI_DIR = ROOT / "karakter" / "chiori"
DEFAULT_SHEET = CHIORI_DIR / "spritesheet.png"
DEFAULT_PET = CHIORI_DIR / "pet.json"

# Chiori'nin mevcut spritesheet.png dosyasından birebir alınan 19 renk paleti
# + E yeteneği hedef parıltısı, altın ışık izi ve toka çiçeği partikülleri
PAL = {
    ".": (0, 0, 0, 0),
    "H": (0x3F, 0x27, 0x13, 255),  # espresso saç tabanı
    "h": (0x2B, 0x1B, 0x0D, 255),  # koyu saç gölgesi
    "L": (0x6F, 0x4D, 0x30, 255),  # sıcak saç vurgusu
    "G": (0x65, 0x57, 0x57, 255),  # gri kimono
    "g": (0x47, 0x3D, 0x3D, 255),  # koyu gri kimono gölgesi
    "a": (0x87, 0x74, 0x74, 255),  # açık gri kimono vurgusu
    "S": (0xF3, 0xCF, 0xAC, 255),  # şeftali ten
    "s": (0xD0, 0xB0, 0x8F, 255),  # sıcak ten gölgesi
    "P": (0xFD, 0xAE, 0xAF, 255),  # yanak pembesi 1
    "p": (0xFD, 0xB9, 0xBA, 255),  # yanak pembesi 2
    "Y": (0xDC, 0x8C, 0x2B, 255),  # sıcak altın/turuncu kimono
    "y": (0xBF, 0x83, 0x3B, 255),  # mat altın gölgesi
    "B": (0xB4, 0x8C, 0x4D, 255),  # pirinç / taban detayı
    "O": (0xD2, 0x59, 0x01, 255),  # parlak turuncu toka çiçeği
    "R": (0x83, 0x27, 0x27, 255),  # bordo obi / toka çekirdeği
    "r": (0xAC, 0x32, 0x32, 255),  # parlak kırmızı toka / bot şeridi
    "c": (0xD5, 0x5A, 0x45, 255),  # mercan göz alt pikseli
    "K": (0x22, 0x20, 0x34, 255),  # koyu kömür bot / çorap
    "E": (0x00, 0x00, 0x00, 255),  # göz üst pikseli
    # E yeteneği efekt tonları (yalnız 12-13. satırlarda)
    "A": (0xFF, 0x94, 0x1E, 255),  # canlı kehribar-turuncu toka yaprağı
    "F": (0xFF, 0xCB, 0x45, 255),  # parlak altın parıltı / toka kenarı
    "W": (0xFF, 0xFA, 0xDF, 255),  # yoğun beyaz-altın ışık çekirdeği
}
RGB_TO_CH = {v[:3]: k for k, v in PAL.items() if k not in (".", "A", "F", "W")}

# Yarı saydam altın/kehribar parıltı katmanları (hem koyu hem açık zeminde net görünür!)
GLOW_SOFT = (0xFF, 0xC8, 0x38, 88)
GLOW_MID  = (0xF5, 0xA6, 0x20, 170)
GLOW_HI   = (0xFF, 0xE6, 0x7A, 232)
GLOW_RIM  = (0xE0, 0x7E, 0x10, 200)
GLOW_AMB  = (0xFF, 0x94, 0x1E, 122)


def extract_grid(sheet, row, col):
    """Mevcut Chiori sayfasındaki bir hücreyi 32x32 harf ızgarasına çevirir."""
    g = []
    for y in range(GRID):
        line = []
        for x in range(GRID):
            p = sheet.getpixel((col * W + x * ZOOM, row * H + TOP_OFF + y * ZOOM))
            if p[3] == 0:
                line.append(".")
            else:
                ch = RGB_TO_CH.get(p[:3])
                if ch is None:
                    raise ValueError(f"Beklenmeyen Chiori rengi: {p} @ r={row} c={col} ({x},{y})")
                line.append(ch)
        g.append(line)
    return g


class Canvas32:
    """32x32 RGBA piksel tuvali (opak palet + yumuşak alfa karıştırmalı parıltı)."""

    def __init__(self):
        self.im = Image.new("RGBA", (GRID, GRID), (0, 0, 0, 0))

    def put_rgba(self, x, y, col):
        if not (0 <= x < GRID and 0 <= y < GRID):
            return
        sr, sg, sb, sa = col
        if sa == 0:
            return
        if sa == 255:
            self.im.putpixel((x, y), col)
            return
        dr, dg, db, da = self.im.getpixel((x, y))
        if da == 0:
            self.im.putpixel((x, y), col)
            return
        af = sa / 255.0
        ab = da / 255.0
        out_a = af + ab * (1.0 - af)
        if out_a <= 0:
            return
        r = round((sr * af + dr * ab * (1.0 - af)) / out_a)
        g = round((sg * af + dg * ab * (1.0 - af)) / out_a)
        b = round((sb * af + db * ab * (1.0 - af)) / out_a)
        self.im.putpixel((x, y), (r, g, b, round(out_a * 255)))

    def put(self, x, y, ch):
        if ch != "." and 0 <= x < GRID and 0 <= y < GRID:
            self.im.putpixel((x, y), PAL[ch])

    def clear(self, x, y):
        if 0 <= x < GRID and 0 <= y < GRID:
            self.im.putpixel((x, y), (0, 0, 0, 0))

    def blit_grid(self, grid, y0=0, y1=GRID, dx=0, dy=0):
        for y in range(max(0, y0), min(GRID, y1)):
            for x in range(GRID):
                ch = grid[y][x]
                if ch != ".":
                    self.put(x + dx, y + dy, ch)

    def blit(self, rows, ox=0, oy=0):
        for dy, line in enumerate(rows):
            for dx, ch in enumerate(line):
                if ch != ".":
                    self.put(ox + dx, oy + dy, ch)

    def hflip(self):
        c = Canvas32()
        c.im = self.im.transpose(Image.FLIP_LEFT_RIGHT)
        return c

    def to_image(self):
        return self.im.copy()


def hash_preserved(sheet):
    h = hashlib.sha256()
    for r in PRESERVED_ROWS:
        h.update(sheet.crop((0, r * H, SHEET_W, (r + 1) * H)).tobytes())
    return h.hexdigest()


# ---------------------------------------------------------------------------
# Satır 4: Jump (5 kare) — Sakin, zarif ve dengeli terzi sıçrayışı
# ---------------------------------------------------------------------------

def build_jump(idle0):
    frames = []

    # 0: Çömelme / hazırlık (ayakta y=31)
    f0 = Canvas32()
    f0.blit_grid(idle0, 0, 14, dx=0, dy=2)
    f0.blit([
        "....YYSGGSYG....",  # y=16
        "...YYYaaaaSYG...",  # y=17
        "..aGYYaaOOYGGa..",  # y=18
        ".aaGYRRKOORGGaa.",  # y=19
        ".GaGYRRKKRRGaaG.",  # y=20
        "KaayYYRRYYKKyaaK",  # y=21
        "GKgyYYYYYKKaKgKG",  # y=22
        "GGgyKKGKKKKKKgGG",  # y=23
        ".gyOaa....aaKyg.",  # y=24
        ".gYOGG....GGgyg.",  # y=25
        ".gYgGG....GGgyg.",  # y=26
        ".gYgG......Ggyg.",  # y=27
        "...KB......BK...",  # y=28
        "..rGG......GGr..",  # y=29
        ".GKrK......KrKG.",  # y=30
        ".KKB........BKK.",  # y=31
    ], 8, 16)
    f0.blit_grid(idle0, 11, 14, dx=0, dy=2)
    frames.append(f0)

    # 1: Çevik yükselme
    f1 = Canvas32()
    f1.blit([
        ".....YYSGGSYG.....",  # y=15
        "....YYYaaaaSYG....",  # y=16
        "...GYYYaaOOYGGa...",  # y=17
        "..aGYRRKOORGGaaG..",  # y=18
        ".aaGYRRKKRRGaaGY..",  # y=19
        "KagyYYRRYYKKyaaKy.",  # y=20
        "GgyYYYYYYKKaKgKgg.",  # y=21
        "gggyKKGKKKKKKgGGg.",  # y=22
        "gygOaa....aaKygYg.",  # y=23
        "gYOGG......GGgygY.",  # y=24
        "gYgGG......GGgyg..",  # y=25
        ".ggGG......GGgy...",  # y=26
        "...KB......BK.....",  # y=27
        "...rG......Gr.....",  # y=28
        "..GKrK....KrKG....",  # y=29
        "..KKB......BKK....",  # y=30
        "..KK........KK....",  # y=31
    ], 7, 15)
    f1.blit(["S..", "Ya.", "GYa", "gGa"], 7, 15)
    f1.blit(["..S", ".aY", "GYG", "Gg."], 22, 14)
    f1.blit_grid(idle0, 0, 15, dx=0, dy=0)
    frames.append(f1)

    # 2: Havada sakin zarif zirve
    f2 = Canvas32()
    f2.blit([
        "......YGssGY......",  # y=13
        "......YGGGGY......",  # y=14
        ".....YYSGGSYG.....",  # y=15
        "....YYYaaaaSYG....",  # y=16
        "...GYYYaaOOYGGa...",  # y=17
        "..aGYRRKOORGGaaG..",  # y=18
        ".aaGYRRKKRRGaaGa..",  # y=19
        "KggyYYRRYYKKyaaKg.",  # y=20
        "gYgyYYYYYKKaKgKgg.",  # y=21
        "gygyKKGKKKKKKgGG..",  # y=22
        "gYgOaa....aaKyg...",  # y=23
        "gYOGG......GGgyg..",  # y=24
        ".ggGG..KK..GGgy...",  # y=25
        "..gG..KB..BK..g...",  # y=26
    ], 7, 13)
    f2.blit([".GKG.", ".KBG.", "rGG..", "KrK..", "KKB.."], 10, 25)
    f2.blit([".GKG.", ".GBK.", "..GGr", "..KrK", "..BKK"], 17, 25)
    f2.blit(["S...", "Ya..", "YGGG", ".gGG"], 6, 15)
    f2.blit(["...S", "..aY", "GGGY", "GGg."], 22, 15)
    f2.blit_grid(idle0, 0, 14, dx=0, dy=-1)
    f2.blit([".Y.", "YSY", ".Y."], 26, 6)
    frames.append(f2)

    # 3: Yumuşak iniş
    f3 = Canvas32()
    f3.blit([
        "......YGssGY......",  # y=15
        ".....YYSGGSYG.....",  # y=16
        "....YYYaaaaSYG....",  # y=17
        "...GYYYaaOOYGGa...",  # y=18
        "..aGYRRKOORGGaaG..",  # y=19
        ".aaGYRRKKRRGaaGa..",  # y=20
        "KagyYYRRYYKKaaKKg.",  # y=21
        "GGgyYYYYYKKaKgGgg.",  # y=22
        "gYgyKKGKKKKKKgGGg.",  # y=23
        ".gyOaa....aaKygYg.",  # y=24
        ".gYOGG....GGgygY..",  # y=25
        ".gYgGG....GGgyg...",  # y=26
        "..YgGG....GGgy....",  # y=27
        "....KB....BK......",  # y=28
        "...rGG....GGr.....",  # y=29
        "..GKrK....KrKG....",  # y=30
        "..KKB......BKK....",  # y=31
    ], 7, 15)
    f3.blit(["S..", "aG.", "GYa"], 7, 16)
    f3.blit(["..S", ".Ga", "aYG"], 22, 16)
    f3.blit_grid(idle0, 0, 14, dx=0, dy=1)
    frames.append(f3)

    # 4: Sakin yere konma (y=31)
    f4 = Canvas32()
    f4.blit([
        "....YYSGGSYG....",  # y=16
        "...YYYaaaaSGG...",  # y=17
        "..GYYYaaOOYGGG..",  # y=18
        ".aaGYRRKOORGGa..",  # y=19
        ".aGYRRKKRRGaaa..",  # y=20
        "KaayYYRRYYKKyaK.",  # y=21
        "GKgyYYYYYKKaKgG.",  # y=22
        "GGgyKKGKKKKKKgG.",  # y=23
        ".gyOaa....aaKyg.",  # y=24
        ".gYOGG....GGgyg.",  # y=25
        ".gYgGG....GGgyg.",  # y=26
        ".gYgGG....GGgyg.",  # y=27
        "...KB......BK...",  # y=28
        "..rGG......GGr..",  # y=29
        ".GKrK......KrKG.",  # y=30
        ".KKB........BKK.",  # y=31
    ], 8, 16)
    f4.blit_grid(idle0, 0, 14, dx=0, dy=2)
    frames.append(f4)

    return frames


# ---------------------------------------------------------------------------
# Satır 12-13: ClimbRight / ClimbLeft (8'er kare)
# Chiori E Yeteneği — Fluttering Hasode:
#   0-1: Chiori nişan duruşunda, gideceği yer parlak altın küre/halka ile parlıyor
#   2-4: Chiori altın ışık iziyle o parlak noktaya atılıyor ve hedefe toka çiçeği partikülleri yayıyor
#   5  : Hedef noktada altın halka & yayılan 5 yapraklı toka partikülleri
#   6-7: Zarif iniş ve çevrede süzülen son toka partikülleri
# ---------------------------------------------------------------------------

def draw_thick_line(c, x0, y0, x1, y1, col_main, col_shade):
    steps = max(abs(x1 - x0), abs(y1 - y0)) * 2 + 1
    prev = None
    for i in range(steps + 1):
        t = i / steps
        x = round(x0 + (x1 - x0) * t)
        y = round(y0 + (y1 - y0) * t)
        if prev is not None and x != prev[0] and y != prev[1]:
            c.put(x, prev[1], col_shade)
        c.put(x, y, col_main)
        if y + 1 < GRID:
            c.put(x, y + 1, col_shade)
        prev = (x, y)


def draw_blade(c, x0, y0, x1, y1, core="W", edge="a", hilt="Y"):
    """Temiz, kesintisiz katana kılıcı."""
    steps = max(abs(x1 - x0), abs(y1 - y0)) * 2 + 1
    for i in range(steps + 1):
        t = i / steps
        x = round(x0 + (x1 - x0) * t)
        y = round(y0 + (y1 - y0) * t)
        c.put(x, y, core if i > 1 else hilt)
        if i > 1 and y + 1 < GRID:
            c.put(x, y + 1, edge)


def draw_leg(c, side, hip_x, hip_y, foot_x, foot_y):
    knee_x = (hip_x + foot_x) // 2 + (1 if foot_y < 29 else 0)
    knee_y = (hip_y + foot_y) // 2
    col_main = "K" if side == "near" else "g"
    col_hi = "G" if side == "near" else "g"
    draw_thick_line(c, hip_x, hip_y, knee_x, knee_y, col_main, "K")
    draw_thick_line(c, hip_x + 1, hip_y, knee_x + 1, knee_y, "K", "K")
    draw_thick_line(c, knee_x, knee_y, foot_x, foot_y - 2, col_hi, "K")
    c.blit([
        "KB.",
        "rGG" if side == "near" else "GrG",
        "KrK",
        "KKB" if side == "near" else "KKK",
    ], foot_x - 1, foot_y - 3)


def draw_target_beacon(c, cx, cy, stage):
    """Gideceği yerin parlaması (video 3.25-3.83s: parlak altın hedef küresi ve halkası)."""
    if stage == 0:
        # Hedef noktada altın-kehribar ışık beliriyor
        for y in range(cy - 5, cy + 6):
            for x in range(cx - 5, cx + 6):
                d = math.hypot(x - cx, y - cy)
                if d <= 4.3:
                    c.put_rgba(x, y, GLOW_SOFT)
                if 2.6 <= d <= 3.5:
                    c.put_rgba(x, y, GLOW_RIM)
                elif d <= 1.9:
                    c.put_rgba(x, y, GLOW_HI)
        c.put(cx, cy, "W")
        for dx, dy in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
            c.put(cx + dx, cy + dy, "F")
        for dx, dy in [(-3, 0), (3, 0), (0, -3), (0, 3)]:
            c.put(cx + dx, cy + dy, "A")
    elif stage == 1:
        # Hedef noktası maksimum parlaklığa ulaşıyor! (atılmadan hemen önce)
        for y in range(cy - 6, cy + 7):
            for x in range(cx - 6, cx + 7):
                d = math.hypot(x - cx, y - cy)
                if d <= 5.6:
                    c.put_rgba(x, y, GLOW_SOFT)
                if 4.0 <= d <= 4.9:
                    c.put_rgba(x, y, GLOW_RIM)
                elif 3.2 <= d < 4.0:
                    c.put_rgba(x, y, GLOW_HI)
                elif d <= 2.3:
                    c.put_rgba(x, y, GLOW_MID)
        # Parlayan 4 köşeli altın hedef yıldızı + iç çiçek kıvılcımı
        c.put(cx, cy, "W")
        for dx, dy in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
            c.put(cx + dx, cy + dy, "W")
        for dx, dy in [(-2, 0), (2, 0), (0, -2), (0, 2)]:
            c.put(cx + dx, cy + dy, "F")
        for dx, dy in [(-1, -1), (1, -1), (-1, 1), (1, 1)]:
            c.put(cx + dx, cy + dy, "A")
        for dx, dy in [(-4, 0), (4, 0), (0, -4), (0, 4)]:
            c.put(cx + dx, cy + dy, "F")
    else:
        # Atılma anında genişleyen altın-kehribar varış halkası
        for y in range(cy - 7, cy + 8):
            for x in range(cx - 7, cx + 8):
                d = math.hypot(x - cx, y - cy)
                if 4.5 <= d <= 5.5:
                    c.put_rgba(x, y, GLOW_RIM)
                elif 5.5 < d <= 6.4:
                    c.put_rgba(x, y, GLOW_SOFT)


def draw_dash_beam(c, x0, y0, x1, y1, intense=True):
    """Chiori'nin hedefe atılırken arkasında bıraktığı keskin altın ışık izi."""
    steps = max(abs(x1 - x0), abs(y1 - y0), 1) * 2
    for i in range(steps + 1):
        t = i / steps
        px = round(x0 + (x1 - x0) * t)
        py = round(y0 + (y1 - y0) * t)
        if intense:
            c.put_rgba(px, py - 2, GLOW_SOFT)
            c.put_rgba(px, py + 2, GLOW_SOFT)
            c.put_rgba(px, py - 1, GLOW_MID if t > 0.2 else GLOW_SOFT)
            c.put_rgba(px, py + 1, GLOW_RIM if t > 0.25 else GLOW_MID)
            c.put(px, py, "W" if t > 0.35 else "F")
        else:
            c.put_rgba(px, py - 1, GLOW_SOFT)
            c.put_rgba(px, py + 1, GLOW_SOFT)
            c.put_rgba(px, py, GLOW_MID)


def draw_toka_particle(c, cx, cy, size="big", rot=0):
    """Chiori'nin saç tokası biçiminde parlayan turuncu-altın 5 yapraklı çiçek partikülü!
    Video 4.58-4.83s: parlak sarı kenar (F/W), canlı turuncu yapraklar (A/O), bordo çekirdek (r/R).
    """
    if size == "big":
        # Hafif altın-kehribar çevre parıltısı (hem açık hem koyu zeminde parlar!)
        for dy in range(-2, 3):
            for dx in range(-2, 3):
                if abs(dx) + abs(dy) <= 3:
                    c.put_rgba(cx + dx, cy + dy, GLOW_AMB)
        if rot % 2 == 0:
            pat = [
                "..W..",
                ".FAF.",
                "FArAF",
                ".AOA.",
                ".F.F.",
            ]
        else:
            pat = [
                ".F.F.",
                "FAWAF",
                ".OrO.",
                "FA.AF",
                "..O..",
            ]
        c.blit(pat, cx - 2, cy - 2)
    elif size == "med":
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                c.put_rgba(cx + dx, cy + dy, GLOW_SOFT)
        if rot % 2 == 0:
            pat = [
                ".W.",
                "ArA",
                "F.F",
            ]
        else:
            pat = [
                "F.W",
                ".r.",
                "A.F",
            ]
        c.blit(pat, cx - 1, cy - 1)
    else:
        c.put_rgba(cx - 1, cy, GLOW_SOFT)
        c.put_rgba(cx + 1, cy, GLOW_SOFT)
        c.put(cx, cy, "W")
        c.put(cx + 1, cy + 1, "A")
        c.put(cx, cy + 1, "F")


def draw_chiori_body(c, dx, dy, stage):
    """Chiori'nin E yeteneği gövde/bacak duruşu — her pozda bacaklar gövdeye kesintisiz bağlı."""
    # 1) Bacaklar & botlar
    if stage == "aim0":
        # Alçak nişan duruşu (solda, geriye hafif yaslı, ayaklar y=31)
        draw_leg(c, "far",  13 + dx, 22 + dy, 10 + dx, 31)
        draw_leg(c, "near", 17 + dx, 22 + dy, 20 + dx, 31)
    elif stage == "aim1":
        # İleri yaylanmış fırlama anı (ön diz bükük, arka ayak itişte, y=31)
        draw_leg(c, "far",  13 + dx, 22 + dy, 9 + dx, 31)
        draw_leg(c, "near", 17 + dx, 22 + dy, 21 + dx, 31)
    elif stage in ("lunge1", "lunge2"):
        # Hızlı çapraz atılma! Arka bacak tamamen geriye uzanır, ön diz çevikçe ileri kırılır
        draw_leg(c, "far",  13 + dx, 22 + dy, 8 + dx, 28 + dy)
        draw_leg(c, "near", 17 + dx, 22 + dy, 21 + dx, 26 + dy)
    elif stage == "burst":
        # Hedef noktada patlayıcı kesiş pozu (havada dinamik açık bacaklar)
        draw_leg(c, "far",  13 + dx, 22 + dy, 10 + dx, 29 + dy)
        draw_leg(c, "near", 17 + dx, 22 + dy, 20 + dx, 28 + dy)
    elif stage == "after":
        draw_leg(c, "far",  13 + dx, 22 + dy, 11 + dx, 29 + dy)
        draw_leg(c, "near", 17 + dx, 22 + dy, 19 + dx, 29 + dy)
    elif stage == "descend":
        draw_leg(c, "far",  13 + dx, 22 + dy, 12 + dx, 30)
        draw_leg(c, "near", 17 + dx, 22 + dy, 19 + dx, 30)
    else:
        # Zarif iniş (ortalı, ayaklar tam y=31)
        draw_leg(c, "far",  14 + dx, 22, 13 + dx, 31)
        draw_leg(c, "near", 17 + dx, 22, 19 + dx, 31)

    # 2) Kimono üst gövde + kırmızı-altın obi
    c.blit([
        "...YGssY....",  # y=14
        "...YGGGYG...",  # y=15
        "..YYGGGSY...",  # y=16
        "..aGGaaaa...",  # y=17
        ".aaGYaaOOg..",  # y=18
        ".gaYYRRKOO..",  # y=19
        ".gaYYRRKKR..",  # y=20
        "gKKGYYYRRK..",  # y=21
        "gyGKYYYYYKK.",  # y=22
        "gggyKKGKKKK.",  # y=23
    ], 10 + dx, 14 + dy)

    # 3) Rüzgârda savrulan kimono kuyruğu
    tail_dx = -2 if stage in ("lunge1", "lunge2", "burst") else (-1 if stage == "aim1" else 0)
    c.blit([
        "..gyGGg",
        ".gYGGg.",
        "gY.GG..",
        "Y..g...",
    ], 8 + dx + tail_dx, 22 + dy)


def draw_chiori_head(c, run_r0, dx, dy):
    """Chiori'nin birebir 3/4 başını çizer; dy=-2 iken üst toka pikseli kırpılmaz."""
    c.blit_grid(run_r0, 0, 14, dx=dx, dy=dy)
    if dy <= -2:
        # y=1'deki tek kırmızı kanzashi ucunu y=0'a temizce yerleştir
        c.put(18 + dx, 0, "R")
    c.blit(["YGssY"], 13 + dx, 14 + dy)


def build_climb_right(run_r0):
    """Satır 12 (ClimbRight): Chiori E Yeteneği — Fluttering Hasode (8 kare).
      0: Chiori solda nişan duruşunda -> sağ-üstte gideceği yer parlamaya başlar
      1: Gideceği yer iyice parlar (altın küre + halka + kılavuz ışıltı), Chiori atılmaya hazır
      2: Altın ışık çizgisiyle hedefe doğru fırlama! İlk toka partikülleri belirir
      3: Tam hız atılma — Chiori parlak noktaya girerken toka partikülleri hedefe yayılır
      4: Hedef noktada altın halka & kesiş patlaması — 5 yapraklı toka partikülleri her yana saçılır
      5: Hedef noktada savuruş tamamlanır, toka partikülleri dönerek süzülür
      6: Zarif iniş başlangıcı, toka partikülleri yavaşça dağılır
      7: Dengeli terzi inişi (y=31), son küçük toka kıvılcımları
    """
    specs = [
        # (dx, dy, stage)
        (-4,  1, "aim0"),     # 0: hedef parlıyor (Chiori solda nişan duruşunda)
        (-4,  0, "aim1"),     # 1: hedef parlama zirvesi (fırlamadan hemen önce)
        (-1, -1, "lunge1"),   # 2: hedefe patlayıcı atılma başlangıcı!
        ( 1, -2, "lunge2"),   # 3: hedefe tam hız atılma + toka saçılımı
        ( 2, -2, "burst"),    # 4: hedefte patlama + yoğun toka partikülleri
        ( 2, -1, "after"),    # 5: toparlanma + dönen toka partikülleri
        ( 1,  0, "descend"),  # 6: zarif iniş
        ( 0,  0, "land"),     # 7: sağlam iniş (y=31)
    ]

    frames = []
    for dx, dy, stage in specs:
        c = Canvas32()

        # --- ARKA PLAN EFEKTLERİ (hedef parıltısı, ışık izi, varış halkası) ---
        if stage == "aim0":
            draw_target_beacon(c, 26, 8, stage=0)
        elif stage == "aim1":
            draw_target_beacon(c, 26, 7, stage=1)
        elif stage == "lunge1":
            # Çıkış noktasından parlak hedefe patlayan altın hız ışını!
            draw_dash_beam(c, 2, 28, 25, 8, intense=True)
            draw_target_beacon(c, 26, 7, stage=2)
        elif stage == "lunge2":
            # Arkadan öne fırlama hız çizgisi + hedefte büyüyen altın halka
            draw_dash_beam(c, 1, 28, 23, 10, intense=True)
            draw_dash_beam(c, 4, 29, 17, 19, intense=False)
            draw_target_beacon(c, 25, 11, stage=2)
        elif stage == "burst":
            # Hedefte geniş altın-kehribar Geo çemberi (video 4.41-4.58s)
            cx_r, cy_r = 18, 14
            for y in range(2, 28):
                for x in range(4, 31):
                    d = math.hypot(x - cx_r, y - cy_r)
                    if 9.6 <= d <= 10.7:
                        c.put_rgba(x, y, GLOW_RIM)
                    elif 8.5 <= d < 9.6:
                        c.put_rgba(x, y, GLOW_HI)
                    elif 7.4 <= d < 8.5:
                        c.put_rgba(x, y, GLOW_SOFT)
            draw_dash_beam(c, 2, 27, 13, 19, intense=False)
        elif stage == "after":
            # Sönen yumuşak altın iz
            draw_dash_beam(c, 3, 26, 12, 20, intense=False)

        # --- CHIORI GÖVDE & BAŞ ---
        draw_chiori_body(c, dx, dy, stage)
        draw_chiori_head(c, run_r0, dx, dy)

        # --- ÖN PLAN: KILIÇLAR, HEDEF PARILTISI VE TOKA PARTİKÜLLERİ ---
        if stage == "aim0":
            # Nişan pozu: kılıç kısa ve temiz tutulur (hedef küresiyle arasında net hava boşluğu!)
            draw_blade(c, 14 + dx, 18 + dy, 20 + dx, 15 + dy, core="W", edge="a")
            draw_blade(c, 9 + dx, 20 + dy, 5 + dx, 24 + dy, core="a", edge="K")
        elif stage == "aim1":
            # Kılıç atılmaya hazır öne eğilir ama hedef küresine değmez!
            draw_blade(c, 15 + dx, 18 + dy, 21 + dx, 14 + dy, core="W", edge="F")
            draw_blade(c, 9 + dx, 20 + dy, 5 + dx, 23 + dy, core="F", edge="O")
            # Hedef küresinin hemen altında ilk minik toka kıvılcımı
            draw_toka_particle(c, 28, 14, size="small", rot=0)
        elif stage == "lunge1":
            # Atılma hamlesi: kılıç ileri-yukarı parlak altın hamle + hedefe ilk büyük toka!
            draw_blade(c, 17 + dx, 17 + dy, 25 + dx, 12 + dy, core="W", edge="F")
            draw_blade(c, 10 + dx, 20 + dy, 4 + dx, 24 + dy, core="F", edge="O")
            draw_toka_particle(c, 27, 7, size="big", rot=0)
            draw_toka_particle(c, 25, 19, size="med", rot=1)
            draw_toka_particle(c, 5, 16, size="small", rot=0)
        elif stage == "lunge2":
            # Hedefe girerken kılıç ileri savrulur + toka partikülleri açık alana saçılır!
            draw_blade(c, 18 + dx, 17 + dy, 26 + dx, 13 + dy, core="W", edge="F")
            draw_toka_particle(c, 28, 16, size="big", rot=1)
            draw_toka_particle(c, 27, 5, size="med", rot=0)
            draw_toka_particle(c, 5, 16, size="big", rot=0)
            draw_toka_particle(c, 8, 27, size="small", rot=1)
        elif stage == "burst":
            # Hedef noktada altın yay kesişi + her yana yayılan 5 yapraklı toka partikülleri!
            slash_arc = [
                "..WO..",
                "...WF.",
                "....WF",
                "....WF",
                "...WF.",
                "..WO..",
            ]
            c.blit(slash_arc, 24, 13)
            draw_blade(c, 18 + dx, 18 + dy, 25 + dx, 22 + dy, core="W", edge="F")
            draw_toka_particle(c, 28, 6, size="big", rot=0)
            draw_toka_particle(c, 4, 11, size="big", rot=1)
            draw_toka_particle(c, 28, 24, size="med", rot=1)
            draw_toka_particle(c, 5, 25, size="med", rot=0)
        elif stage == "after":
            # Çift kılıç temiz savuruş + saçtan kopuk açık alanda dönen toka partikülleri
            draw_blade(c, 18 + dx, 18 + dy, 24 + dx, 22 + dy, core="W", edge="a")
            draw_blade(c, 10 + dx, 19 + dy, 5 + dx, 16 + dy, core="a", edge="K")
            draw_toka_particle(c, 28, 15, size="big", rot=1)
            draw_toka_particle(c, 4, 15, size="big", rot=0)
            draw_toka_particle(c, 7, 4, size="med", rot=0)
            draw_toka_particle(c, 27, 26, size="small", rot=1)
        elif stage == "descend":
            # Zarif iniş: kılıçlar sakinleşir, toka partikülleri kılıçtan uzakta süzülür
            draw_blade(c, 19 + dx, 20 + dy, 23 + dx, 24 + dy, core="a", edge="K")
            draw_toka_particle(c, 28, 17, size="med", rot=1)
            draw_toka_particle(c, 4, 20, size="med", rot=0)
            draw_toka_particle(c, 27, 6, size="small", rot=0)
        else:
            # Sakin iniş (y=31): kılıç yanda dingin, iki küçük toka yaprağı açık havada süzülür
            draw_blade(c, 20, 21, 24, 24, core="a", edge="K")
            draw_toka_particle(c, 28, 21, size="med", rot=0)
            draw_toka_particle(c, 4, 24, size="small", rot=1)

        frames.append(c)
    return frames


def draw_sprite_on(dst, cell, ox, oy):
    up = cell.to_image().resize((GRID * ZOOM, GRID * ZOOM), Image.NEAREST)
    dst.paste(up, (ox, oy + TOP_OFF), up)


def save_previews(preview_dir, jump, climb_r, climb_l, sheet):
    preview_dir.mkdir(parents=True, exist_ok=True)
    bg_light = (242, 245, 250, 255)
    bg_dark = (26, 29, 40, 255)

    # 1. chiori_hasode_e_v3.png: ClimbRight (8 kare) açık ve koyu zeminde yan yana
    sheet_p = Image.new("RGBA", (W * 8, H * 2), bg_dark)
    for i, c in enumerate(climb_r):
        cell_d = Image.new("RGBA", (W, H), bg_dark)
        draw_sprite_on(cell_d, c, 0, 0)
        sheet_p.paste(cell_d, (i * W, 0))
        cell_l = Image.new("RGBA", (W, H), bg_light)
        draw_sprite_on(cell_l, c, 0, 0)
        sheet_p.paste(cell_l, (i * W, H))
    sheet_p.save(preview_dir / "chiori_hasode_e_v3.png")

    # 2. chiori_hasode.gif: Sağ (koyu) ve Sol (açık) yan yana
    gif_frames = []
    for i in range(8):
        fr = Image.new("RGBA", (W * 2, H), bg_dark)
        left_im = Image.new("RGBA", (W, H), bg_dark)
        draw_sprite_on(left_im, climb_r[i], 0, 0)
        right_im = Image.new("RGBA", (W, H), bg_light)
        draw_sprite_on(right_im, climb_l[i], 0, 0)
        fr.paste(left_im, (0, 0))
        fr.paste(right_im, (W, 0))
        gif_frames.append(fr.convert("P", palette=Image.ADAPTIVE))
    gif_frames[0].save(
        preview_dir / "chiori_hasode.gif",
        save_all=True,
        append_images=gif_frames[1:],
        duration=165,
        loop=0,
    )


def main():
    preview = None
    if "--preview" in sys.argv:
        preview = Path(sys.argv[sys.argv.index("--preview") + 1])

    src = Image.open(DEFAULT_SHEET).convert("RGBA")
    if src.width != SHEET_W or src.height < 12 * H or src.height % H != 0:
        raise ValueError(f"Beklenmeyen kaynak Chiori boyutu: {src.size}")

    src_hash = hash_preserved(src)
    assert src_hash == EXPECTED_PRESERVED_SHA256, (
        f"Kaynak Chiori korunacak 11 satır hash uyuşmuyor: {src_hash} != {EXPECTED_PRESERVED_SHA256}"
    )

    idle0 = extract_grid(src, 0, 0)
    run_r0 = extract_grid(src, 1, 0)

    jump = build_jump(idle0)
    climb_r = build_climb_right(run_r0)
    climb_l = [c.hflip() for c in climb_r]

    out = Image.new("RGBA", (SHEET_W, SHEET_H), (0, 0, 0, 0))
    for r in PRESERVED_ROWS:
        crop = src.crop((0, r * H, SHEET_W, (r + 1) * H))
        out.paste(crop, (0, r * H))

    for r, row in ((4, jump), (12, climb_r), (13, climb_l)):
        for c_idx, cell in enumerate(row):
            up = cell.to_image().resize((GRID * ZOOM, GRID * ZOOM), Image.NEAREST)
            out.paste(up, (c_idx * W, r * H + TOP_OFF), up)

    for r in PRESERVED_ROWS:
        orig_row = src.crop((0, r * H, SHEET_W, (r + 1) * H)).tobytes()
        new_row = out.crop((0, r * H, SHEET_W, (r + 1) * H)).tobytes()
        assert orig_row == new_row, f"Satır {r} değişmiş!"
    assert hash_preserved(out) == EXPECTED_PRESERVED_SHA256
    assert out.size == (SHEET_W, SHEET_H)

    counts = {
        0: 6, 1: 8, 2: 8, 3: 4, 4: 5, 5: 8, 6: 6, 7: 6,
        8: 6, 9: 8, 10: 8, 11: 8, 12: 8, 13: 8,
    }
    for r, n in counts.items():
        for c_idx in range(n):
            cell = out.crop((c_idx * W, r * H, (c_idx + 1) * W, (r + 1) * H))
            assert cell.getbbox() is not None, f"Boş kare: satır {r} sütun {c_idx}"

    out.save(DEFAULT_SHEET, optimize=True)

    pet = {
        "id": "chiori",
        "displayName": "Chiori",
        "spritesheetPath": "spritesheet.png",
        "license": "unspecified",
        "personality": "curious",
        "rise": "glide",
        "trail": ["#ffc842", "#d25901"],
        "climb": True,
    }
    DEFAULT_PET.write_text(json.dumps(pet, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")

    saved = Image.open(DEFAULT_SHEET).convert("RGBA")
    assert saved.size == (SHEET_W, SHEET_H)
    assert hash_preserved(saved) == EXPECTED_PRESERVED_SHA256
    print("chiori", saved.size, "rows=14", "preserved_11_rows=EXACT_MATCH", f"sha256={EXPECTED_PRESERVED_SHA256[:12]}")

    if preview:
        save_previews(preview, jump, climb_r, climb_l, saved)
        print("preview saved:", preview)


if __name__ == "__main__":
    main()
