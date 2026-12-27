"""Chiori V2 kare sayfası üreticisi (tahribatsız).

Mevcut 12 satırlık Chiori sayfasındaki 0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 11 satırlarını
piksel piksel %100 birebir korur. Yalnız:
  - Satır 4  (Jump, 5 kare): sakin ve zarif terzi zıplaması
  - Satır 12 (ClimbRight, 8 kare): sağdaki ipek ipe el üstüne el tırmanma (ip x=24..25)
  - Satır 13 (ClimbLeft, 8 kare): soldaki ipek ipe aynalanmış tırmanma (ip x=6..7)
satırlarını Chiori'nin kendi kesin paleti ve baş/kimono/bot pikselleriyle ekler.

Kullanım:
  python chiori_v2.py [--preview <önizleme_klasörü>]
"""
import hashlib
import json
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
    "O": (0xD2, 0x59, 0x01, 255),  # parlak turuncu çiçek / vurgu
    "R": (0x83, 0x27, 0x27, 255),  # bordo obi / toka
    "r": (0xAC, 0x32, 0x32, 255),  # parlak kırmızı toka / bot şeridi
    "c": (0xD5, 0x5A, 0x45, 255),  # mercan göz alt pikseli
    "K": (0x22, 0x20, 0x34, 255),  # koyu kömür bot / çorap
    "E": (0x00, 0x00, 0x00, 255),  # göz üst pikseli
}
RGB_TO_CH = {v[:3]: k for k, v in PAL.items() if k != "."}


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
    """32x32 mantıksal piksel tuvali."""

    def __init__(self):
        self.g = [["."] * GRID for _ in range(GRID)]

    def put(self, x, y, ch):
        if ch != "." and 0 <= x < GRID and 0 <= y < GRID:
            self.g[y][x] = ch

    def clear(self, x, y):
        if 0 <= x < GRID and 0 <= y < GRID:
            self.g[y][x] = "."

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
        for y in range(GRID):
            for x in range(GRID):
                c.g[y][GRID - 1 - x] = self.g[y][x]
        return c

    def to_image(self):
        im = Image.new("RGBA", (GRID, GRID), (0, 0, 0, 0))
        px = im.load()
        for y in range(GRID):
            for x in range(GRID):
                ch = self.g[y][x]
                if ch != ".":
                    px[x, y] = PAL[ch]
        return im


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

    # 0: Çömelme / hazırlık (dizler bükük, etek iki yana açılır, ayaklar tam y=31'de)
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

    # 1: Çevik yükselme — omuzdan bağlı açık kollar, uçuşan kimono kuyruğu, itiş yapan botlar (y=31)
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
    # Omuzdan bağlantılı zarif yükselen kollar (4-bağlı)
    f1.blit([
        "S..",
        "Ya.",
        "GYa",
        "gGa",
    ], 7, 15)
    f1.blit([
        "..S",
        ".aY",
        "GYG",
        "Gg.",
    ], 22, 14)
    f1.blit_grid(idle0, 0, 15, dx=0, dy=0)
    frames.append(f1)

    # 2: Havada sakin zarif zirve — baş ve gövde dy=-1 tam bağlı (sıfır boşluk!), dizler toplu
    f2 = Canvas32()
    f2.blit([
        "......YGssGY......",  # y=13 (çene altına birebir bitişik!)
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
    # Kıvrık, etekle tam bitişik havada asılı botlar (üstleri y=24..25 etekle birleşik!)
    f2.blit([
        ".GKG.",  # y=25
        ".KBG.",  # y=26
        "rGG..",  # y=27
        "KrK..",  # y=28
        "KKB..",  # y=29
    ], 10, 25)
    f2.blit([
        ".GKG.",  # y=25
        ".GBK.",  # y=26
        "..GGr",  # y=27
        "..KrK",  # y=28
        "..BKK",  # y=29
    ], 17, 25)
    # Gövdeden kopmayan zarif açık kollar (omuz y=17..18'e 4-bağlı!)
    f2.blit([
        "S...",
        "Ya..",
        "YGGG",
        ".gGG",
    ], 6, 15)
    f2.blit([
        "...S",
        "..aY",
        "GGGY",
        "GGg.",
    ], 22, 15)
    f2.blit_grid(idle0, 0, 14, dx=0, dy=-1)
    # Zarif küçük altın parıltı (dikiş ışıltısı)
    f2.blit([".Y.", "YSY", ".Y."], 26, 6)
    frames.append(f2)

    # 3: Yumuşak iniş — kimono etekleri hafifçe kabarır, kollar omuzdan açık, botlar yere iner (y=31)
    f3 = Canvas32()
    f3.blit([
        "......YGssGY......",  # y=15 (baş dy=1 -> y=14'e tam bitişik)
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
    # Omuzdan bağlantılı zarif denge kolları
    f3.blit([
        "S..",
        "aG.",
        "GYa",
    ], 7, 16)
    f3.blit([
        "..S",
        ".Ga",
        "aYG",
    ], 22, 16)
    f3.blit_grid(idle0, 0, 14, dx=0, dy=1)
    frames.append(f3)

    # 4: Sakin yere konma — yumuşak diz büküşü, ayaklar tam y=31'de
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
# Satır 12-13: ClimbRight / ClimbLeft (8'er kare) — İpek ipe tırmanma
# brain.rs HAND = 54.0 -> 96 + 54 = 150 -> x = 24..25 mantıksal sütun!
# Aynalanınca ClimbLeft için ip tam x = 6..7 (42px = 96 - 54)!
# ---------------------------------------------------------------------------

def draw_thick_line(c, x0, y0, x1, y1, col_main, col_shade):
    """4-bağlı kalın kol çizgisi çizer (asla kopuk piksel bırakmaz)."""
    steps = max(abs(x1 - x0), abs(y1 - y0)) * 2 + 1
    prev = None
    for i in range(steps + 1):
        t = i / steps
        x = round(x0 + (x1 - x0) * t)
        y = round(y0 + (y1 - y0) * t)
        if prev is not None and x != prev[0] and y != prev[1]:
            # Çapraz atlamada köşe dolgusu
            c.put(x, prev[1], col_shade)
        c.put(x, y, col_main)
        if y + 1 < GRID:
            c.put(x, y + 1, col_shade)
        prev = (x, y)


def draw_arm_reach(c, side, hand_y, dy=0):
    """Chiori'nin kimono kolunu omuzdan ip üzerindeki kavrayan ele (x=24..25, hand_y) kadar kesintisiz çizer."""
    if side == "near":
        sx, sy = 19, 17 + dy
        elbow_x = 22 if hand_y < 14 else 21
        elbow_y = (sy + hand_y) // 2 + (1 if hand_y > 16 else 0)
        sleeve, shade, cuff = "Y", "y", "R"
    else:
        sx, sy = 18, 16 + dy
        elbow_x = 22
        elbow_y = (sy + hand_y) // 2
        sleeve, shade, cuff = "G", "g", "a"

    # İki segmentli doğal bükümlü kol (omuz -> dirsek -> bilek)
    draw_thick_line(c, sx, sy, elbow_x, elbow_y, sleeve, shade)
    draw_thick_line(c, elbow_x, elbow_y, 23, hand_y, sleeve, shade)

    # Manşet ve ipi saran şeftali el (merkez x=24..25 = HAND!)
    c.put(22, hand_y, cuff)
    c.put(22, hand_y + 1, shade)
    c.put(23, hand_y, "S" if side == "near" else "s")
    c.put(23, hand_y + 1, "s")
    c.put(24, hand_y, "S")
    c.put(25, hand_y, "s")
    c.put(24, hand_y + 1, "s")
    c.put(25, hand_y + 1, "S")


def draw_climb_leg(c, side, hip_x, hip_y, foot_x, foot_y):
    """Etek altından (hip_x, hip_y) bota (foot_x, foot_y) kadar kesintisiz bacak/tayt ve bot çizer."""
    # Kalça -> diz -> ayak bileği (4-bağlı koyu kömür tayt/gri etek içi -> sıfır kopukluk!)
    knee_x = max(hip_x, foot_x) + (1 if foot_y < 29 else 0)
    knee_y = (hip_y + foot_y) // 2
    col_main = "K" if side == "near" else "g"
    col_hi = "G" if side == "near" else "g"
    draw_thick_line(c, hip_x, hip_y, knee_x, knee_y, col_main, "K")
    draw_thick_line(c, knee_x, knee_y, foot_x, foot_y - 2, col_hi, "K")
    # Bilek ve kırmızı şeritli Chiori botu
    c.blit([
        "KB.",
        "rGG" if side == "near" else "GrG",
        "KrK",
        "KKB" if side == "near" else "KKK",
    ], foot_x - 1, foot_y - 3)


def draw_chiori_climb_body(c, dy, front_foot_y, back_foot_y, tail_sway):
    """Chiori'nin 3/4 gövdesini, obi'sini, akan kimono kuyruklarını ve bağlı diz/botlarını çizer."""
    # 1. Arka bacak (sol) önce çizilir — daima y=22 kalçaya kesintisiz bağlı!
    back_fx = 15 if back_foot_y >= 30 else (16 if back_foot_y >= 28 else 18)
    draw_climb_leg(c, "far", 14, 22 + dy, back_fx, back_foot_y)

    # 2. Ön bacak (sağ) — diz yukarı kalktıkça öne (ipe doğru) gider!
    front_fx = 19 if front_foot_y >= 30 else (20 if front_foot_y >= 28 else 21)
    draw_climb_leg(c, "near", 17, 22 + dy, front_fx, front_foot_y)

    # 3. Üst gövde & kimono (bacak bağlantılarının üstünde temiz oturur!)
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
    ], 10, 14 + dy)

    # 4. İpek ipin ters tarafına süzülen akan kimono etek kuyrukları (eteğe tam bağlı!)
    tx = 9 + tail_sway
    c.blit([
        ".gyGGg",  # y=24
        ".gYGGg",  # y=25
        "gY.GGg",  # y=26
        "gY..g.",  # y=27
    ], tx, 23 + dy)


def build_climb_right(run_r0):
    """Sağdaki ipek ipe (x=24..25) tırmanan 8 karelik sakin el üstüne el döngü."""
    # (dy, near_hand_y, far_hand_y, front_foot_y, back_foot_y, tail_sway)
    poses = [
        (0,  11, 19, 27, 31,  0),  # 0: Sağ el üstte, sol el aşağıda, sağ diz kalkık, sol ayak y=31
        (-1, 14, 21, 29, 31, -1),  # 1: Güçlü çekiş, gövde 1px yükselir (bacaklar kalçaya TAM bağlı!)
        (0,  15, 19, 29, 30,  0),  # 2: Dengeli tutuş (brain.rs kayma/Slide karesi!)
        (0,  18, 14, 31, 29,  1),  # 3: Sol kol yukarı uzanır, sol diz kalkmaya başlar
        (0,  20, 11, 31, 27,  0),  # 4: Karşı zirve! Sol el üstte, sağ el aşağıda, sol diz kalkık
        (-1, 21, 14, 31, 29, -1),  # 5: İkinci çekiş, gövde yükselir (bacaklar TAM bağlı!)
        (0,  19, 16, 30, 29,  0),  # 6: Dengeli geçiş
        (0,  14, 18, 29, 31,  1),  # 7: Sağ el tekrar yukarı uzanır -> kare 0'a kesintisiz döner
    ]
    frames = []
    for dy, nh, fh, ff, bf, sway in poses:
        c = Canvas32()
        # 1. Arka (sol) kol en altta
        draw_arm_reach(c, "far", fh, dy=dy)
        # 2. Gövde + etek kuyruğu + kesintisiz bağlı bacaklar/botlar
        draw_chiori_climb_body(c, dy, ff, bf, sway)
        # 3. Chiori'nin birebir 3/4 başı (RunR0'dan kopya, gözler/toka/çiçek %100 aynı!)
        c.blit_grid(run_r0, 0, 14, dx=0, dy=dy)
        c.blit(["YGssY"], 13, 14 + dy)
        # 4. Ön (sağ) kol en üstte, ipe sıkıca uzanır
        draw_arm_reach(c, "near", nh, dy=dy)
        # Yüzü ve gözleri kolla örtme
        c.blit_grid(run_r0, 8, 13, dx=0, dy=dy)
        # Sağdaki el her zaman önde görünsün (x=23..25)
        if nh < 14:
            c.put(23, nh, "S")
            c.put(24, nh, "S")
            c.put(25, nh, "s")
            c.put(24, nh + 1, "s")
            c.put(25, nh + 1, "S")
        frames.append(c)
    return frames


def overlay_silk_rope(img, rope_x_px, frame_idx=0):
    """Önizleme için view.rs paint_rope ile aynı bordo-altın ipek ipi çizer."""
    draw = ImageDraw.Draw(img)
    u = ZOOM
    w, h = img.size
    y = 0
    i = 0
    while y < h:
        sway = 0
        twist = -u // 2 if (i % 4 < 2) else u // 2
        rgb = (214, 74, 66, 255) if i % 2 == 0 else (248, 214, 140, 255)
        draw.rectangle([rope_x_px - u, y, rope_x_px + u - 1, y + u - 1], fill=(84, 26, 34, 255))
        draw.rectangle([rope_x_px + twist - u // 2, y, rope_x_px + twist + u // 2 - 1, y + u - 1], fill=rgb)
        y += u
        i += 1


def draw_sprite_on(dst, cell, ox, oy):
    up = cell.to_image().resize((GRID * ZOOM, GRID * ZOOM), Image.NEAREST)
    dst.paste(up, (ox, oy + TOP_OFF), up)


def save_previews(preview_dir, jump, climb_r, climb_l, sheet):
    preview_dir.mkdir(parents=True, exist_ok=True)
    bg_light = (242, 245, 250, 255)
    bg_dark = (30, 34, 44, 255)

    # 1. chiori_jump_climb_v2.png:
    #    Satır 0: Eski Idle0 + Jump (5 kare) — açık zemin
    #    Satır 1: Jump (5 kare) — koyu zemin (siluet kontrast kontrolü)
    #    Satır 2: ClimbRight (8 kare) — ipek ip x=25 ile açık zemin
    #    Satır 3: ClimbLeft (8 kare) — ipek ip x=7 ile açık zemin
    sheet_p = Image.new("RGBA", (W * 8, H * 4), bg_light)
    draw_p = ImageDraw.Draw(sheet_p)
    draw_p.rectangle([0, H, W * 8, H * 2], fill=bg_dark)

    # Idle0 referans + Jump 5 kare
    idle0_crop = sheet.crop((0, 0, W, H))
    sheet_p.paste(idle0_crop, (0, 0), idle0_crop)
    for i, c in enumerate(jump):
        draw_sprite_on(sheet_p, c, (i + 1) * W, 0)
        draw_sprite_on(sheet_p, c, (i + 1) * W, H)

    # Koyu satırda da Idle0 referans
    sheet_p.paste(idle0_crop, (0, H), idle0_crop)

    # ClimbRight + ipek ip (x=24..25 -> merkez 150px)
    for i, c in enumerate(climb_r):
        cell_im = Image.new("RGBA", (W, H), bg_light)
        overlay_silk_rope(cell_im, 150, i)
        draw_sprite_on(cell_im, c, 0, 0)
        sheet_p.paste(cell_im, (i * W, H * 2))

    # ClimbLeft + ipek ip (x=6..7 -> merkez 42px)
    for i, c in enumerate(climb_l):
        cell_im = Image.new("RGBA", (W, H), bg_light)
        overlay_silk_rope(cell_im, 42, i)
        draw_sprite_on(cell_im, c, 0, 0)
        sheet_p.paste(cell_im, (i * W, H * 3))

    sheet_p.save(preview_dir / "chiori_jump_climb_v2.png")

    # 2. chiori_climb.gif: Sağ ve sol ipek ip tırmanışı yan yana (2xW x H)
    gif_frames = []
    for i in range(8):
        fr = Image.new("RGBA", (W * 2, H), bg_light)
        left_im = Image.new("RGBA", (W, H), bg_light)
        overlay_silk_rope(left_im, 150, i)
        draw_sprite_on(left_im, climb_r[i], 0, 0)
        right_im = Image.new("RGBA", (W, H), bg_dark)
        overlay_silk_rope(right_im, 42, i)
        draw_sprite_on(right_im, climb_l[i], 0, 0)
        fr.paste(left_im, (0, 0))
        fr.paste(right_im, (W, 0))
        gif_frames.append(fr.convert("P", palette=Image.ADAPTIVE))
    gif_frames[0].save(
        preview_dir / "chiori_climb.gif",
        save_all=True,
        append_images=gif_frames[1:],
        duration=150,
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
    # 11 satırı birebir kopyala
    for r in PRESERVED_ROWS:
        crop = src.crop((0, r * H, SHEET_W, (r + 1) * H))
        out.paste(crop, (0, r * H))

    # Yeni satırları yerleştir: 4 (Jump), 12 (ClimbRight), 13 (ClimbLeft)
    for r, row in ((4, jump), (12, climb_r), (13, climb_l)):
        for c_idx, cell in enumerate(row):
            up = cell.to_image().resize((GRID * ZOOM, GRID * ZOOM), Image.NEAREST)
            out.paste(up, (c_idx * W, r * H + TOP_OFF), up)

    # Piksel piksel koruma doğrulaması!
    for r in PRESERVED_ROWS:
        orig_row = src.crop((0, r * H, SHEET_W, (r + 1) * H)).tobytes()
        new_row = out.crop((0, r * H, SHEET_W, (r + 1) * H)).tobytes()
        assert orig_row == new_row, f"Satır {r} değişmiş!"
    assert hash_preserved(out) == EXPECTED_PRESERVED_SHA256
    assert out.size == (SHEET_W, SHEET_H)

    # Zorunlu boş kare kontrolü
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
        "rise": "rope",
        "climb": True,
    }
    DEFAULT_PET.write_text(json.dumps(pet, ensure_ascii=False, indent=2), encoding="utf-8")

    # Diskten tekrar okuyup doğrula
    saved = Image.open(DEFAULT_SHEET).convert("RGBA")
    assert saved.size == (SHEET_W, SHEET_H)
    assert hash_preserved(saved) == EXPECTED_PRESERVED_SHA256
    print("chiori", saved.size, "rows=14", "preserved_11_rows=EXACT_MATCH", f"sha256={EXPECTED_PRESERVED_SHA256[:12]}")

    if preview:
        save_previews(preview, jump, climb_r, climb_l, saved)
        print("preview saved:", preview)


if __name__ == "__main__":
    main()
