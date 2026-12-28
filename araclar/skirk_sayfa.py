"""Skirk (v3 model) 14 satırlık kare sayfası üreticisi.

Satır sırası src/types.rs içindeki Anim ile aynıdır (1536x2912, 8 sütun, 14 satır,
hücre 192x208, ayak hizası y=203, mantıksal 32x32 tuval, ZOOM=6):
  0  Idle       (6)  - Soğuk, vakur bekleyiş; sakin nefes, gümüş saç salınımı, ağır göz kırpma
  1  RunRight   (8)  - Ölçülü 3/4 sağa yürüyüş, uçuşan gümüş saç ve hiçlik etekleri
  2  RunLeft    (8)  - Ölçülü 3/4 sola yürüyüş (ayna)
  3  Wave       (4)  - Soğuk baş selamı, tek el kalkışı ve küçük camgöbeği kristal parıltısı
  4  Jump       (5)  - Zahmetsiz Hiçlik dikey süzülüş sıçraması
  5  Sit        (8)  - Havada uyuma: 0-2 yükselme, 3-7 havada oturarak gözleri kapalı uyku döngüsü
  6  Talk       (6)  - Sakin, ölçülü el hareketleriyle kısa anlatım
  7  Play       (6)  - Çift Hiçlik Bıçağı çevirme ve buz-mavi kesiş parıltısı
  8  Think      (6)  - Çenede el, yan bakış, soğuk taktik düşünce
  9  Doll      (16)  - 9-10. satırlar: Hiçlik Yarığı (0-4 yarığı açıp içine dalma, 5-12 yarık döngüsü, 13-15 kılıçla çıkış)
 11  Dash       (8)  - Sağa keskin Hiçlik Kılıcı hamlesi ve camgöbeği hilal kesişi
 12  ClimbRight (8)  - Hiçlik süzülüş/uçuşu (sağa 3/4): kalkış 0-1, süzülüş 2-5, iniş 6-7
 13  ClimbLeft  (8)  - Hiçlik süzülüş/uçuşu (sola 3/4 ayna)

Kullanım:
  python araclar/skirk_sayfa.py [--preview <klasör>]
"""
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = ROOT / "karakter" / "skirk"

W, H, FOOT, ZOOM = 192, 208, 203, 6
S = 32
TOP_OFF = FOOT - S * ZOOM  # 11
COLS, ROWS = 8, 14


def hx(code):
    code = code.lstrip("#")
    return (int(code[0:2], 16), int(code[2:4], 16), int(code[4:6], 16), 255)


# Onaylı Skirk v3 renk paleti
PAL = {
    ".": (0, 0, 0, 0),
    "0": hx("#b0f6ff"),  # buz-camgöbeği çekirdek parlaklık
    "1": hx("#5c62a6"),  # tepe saç konturu (yumuşak çivit)
    "2": hx("#41d3ff"),  # parlak elektrik camgöbeği (toka, yarık, kristal)
    "3": hx("#fffaff"),  # en parlak gümüş-beyaz
    "4": hx("#ececff"),  # ana gümüş-inci saç ve beyaz pelerin
    "5": hx("#4353cb"),  # kobalt hiçlik mavisi
    "6": hx("#c9cef4"),  # açık lavanta-gümüş gölge
    "7": hx("#2b2b61"),  # koyu abyss lacivert
    "8": hx("#708df7"),  # parlak kristal mavi
    "9": hx("#252041"),  # en koyu gece-mor / çizme / gölge
    "A": hx("#3c3f7a"),  # dış saç konturu
    "B": hx("#4a4f98"),  # orta koyu çivit
    "C": hx("#9b9fda"),  # orta lavanta gölge
    "D": hx("#757ac0"),  # koyu lavanta saç kenarı
    "I": hx("#ffe097"),  # altın detay
    "J": hx("#c78d58"),  # koyu altın gölge
    "K": hx("#ad9dfb"),  # parlak kozmik lila
    "L": hx("#7252db"),  # kozmik menekşe
    "V": hx("#120d26"),  # yarık içi derin uzay boşluğu
    # Onaylı Skirk v3 porselen ten ve asil yakut-kırmızı gözler
    "E": hx("#fde7da"),  # canlı soluk porselen ten
    "s": hx("#eccabc"),  # yumuşak doğal çene gölgesi
    "F": hx("#300c1e"),  # keskin koyu vişne üst kirpik / kapalı göz çizgisi
    "R": hx("#e22854"),  # asil yakut-kırmızı iris
}

# Onaylı Skirk v3 temel duruş karesi (Idle[0]) — merkez x=15.5, ayak y=31
IDLE0_GRID = [
    "................................",  # 00
    ".........................0......",  # 01
    "............1111111.....22......",  # 02
    "..........11333334411..025......",  # 03
    ".........1333334466447.18.......",  # 04
    "........13333464444467927.......",  # 05
    "........A33446444464669B02......",  # 06
    "........A44464446664C6458.......",  # 07
    "........A44644466466466B........",  # 08
    "........A464446CEEE6CA..........",  # 09
    "........A64CEFEEEEFEC4A.........",  # 10
    ".......A464CEREEEEREC64A........",  # 11
    ".......A6464sEEEEEEsC46A........",  # 12
    "........A464CsEEEEsC644A........",  # 13
    ".........ACCDD7997BDDCCA........",  # 14
    ".........A6CD43IJ34DDCCA........",  # 15
    ".........A64443773444C6A........",  # 16
    "........A464443443344464A.......",  # 17
    "........A464443JJ3344464A.......",  # 18
    "........A6KKK63II36KKKC6A.......",  # 19
    ".......A6CB5K465864DB5KC6A......",  # 20
    ".......A6BB6436IJ344CBBC6A......",  # 21
    ".......A67763365844367776A......",  # 22
    "......A6996446525564419916A.....",  # 23
    "......A1A.A69525885194A.A1A.....",  # 24
    "......91A.9A.K2K.8KK.9A.A9A.....",  # 25
    ".......AA..9LLL...LLL.99..AA....",  # 26
    ".......A9...BBB...BBB.....9A....",  # 27
    ".......9....779...779......9....",  # 28
    "............A7....A7............",  # 29
    "............A8....A8............",  # 30
    "...........979....979...........",  # 31
]


class Canvas:
    """32x32 mantıksal piksel tuvali."""

    def __init__(self, rows=None):
        if rows is None:
            self.g = [["."] * S for _ in range(S)]
        else:
            assert len(rows) == S
            self.g = [list(r) for r in rows]
            for i, r in enumerate(self.g):
                assert len(r) == S, f"satır {i} uzunluğu {len(r)}"

    def copy(self):
        c = Canvas()
        c.g = [row[:] for row in self.g]
        return c

    def put(self, x, y, ch):
        if ch != "." and 0 <= x < S and 0 <= y < S:
            self.g[y][x] = ch

    def clear(self, x, y):
        if 0 <= x < S and 0 <= y < S:
            self.g[y][x] = "."

    def get(self, x, y):
        if 0 <= x < S and 0 <= y < S:
            return self.g[y][x]
        return "."

    def blit(self, rows, ox=0, oy=0, transparent="."):
        for dy, line in enumerate(rows):
            for dx, ch in enumerate(line):
                if ch != transparent and ch != " ":
                    self.put(ox + dx, oy + dy, ch)

    def blit_canvas(self, other, y0=0, y1=S, dx=0, dy=0, x0=0, x1=S):
        for y in range(max(0, y0), min(S, y1)):
            for x in range(max(0, x0), min(S, x1)):
                ch = other.g[y][x]
                if ch != ".":
                    self.put(x + dx, y + dy, ch)

    def hflip(self):
        c = Canvas()
        for y in range(S):
            for x in range(S):
                c.g[y][S - 1 - x] = self.g[y][x]
        return c

    def line(self, x0, y0, x1, y1, ch):
        steps = max(abs(x1 - x0), abs(y1 - y0), 1)
        for i in range(steps + 1):
            t = i / steps
            self.put(round(x0 + (x1 - x0) * t), round(y0 + (y1 - y0) * t), ch)

    def sparkle(self, cx, cy, core="0", edge="2"):
        self.put(cx, cy, core)
        for dx, dy in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
            self.put(cx + dx, cy + dy, edge)

    def to_image(self):
        im = Image.new("RGBA", (S, S), (0, 0, 0, 0))
        px = im.load()
        for y in range(S):
            for x in range(S):
                ch = self.g[y][x]
                if ch != ".":
                    px[x, y] = PAL[ch]
        return im


IDLE0 = Canvas(IDLE0_GRID)


def set_eyes(c, mode="open", dx=0, dy=0):
    """Ön yüz Skirk v3 gözlerini ayarlar (open, blink, half, left, right)."""
    lx, rx, ey = 13 + dx, 18 + dx, 10 + dy
    if mode == "open":
        c.put(lx, ey, "F")
        c.put(lx, ey + 1, "R")
        c.put(rx, ey, "F")
        c.put(rx, ey + 1, "R")
    elif mode == "blink":
        c.put(lx, ey, "E")
        c.put(rx, ey, "E")
        c.put(lx, ey + 1, "F")
        c.put(lx - 1, ey + 1, "s")
        c.put(rx, ey + 1, "F")
        c.put(rx + 1, ey + 1, "s")
    elif mode == "half":
        c.put(lx, ey, "s")
        c.put(rx, ey, "s")
        c.put(lx, ey + 1, "F")
        c.put(rx, ey + 1, "F")
    elif mode == "right":
        c.put(lx, ey, "E")
        c.put(lx, ey + 1, "E")
        c.put(rx, ey, "E")
        c.put(rx, ey + 1, "E")
        c.put(lx + 1, ey, "F")
        c.put(lx + 1, ey + 1, "R")
        c.put(rx + 1, ey, "F")
        c.put(rx + 1, ey + 1, "R")
    elif mode == "left":
        c.put(lx, ey, "E")
        c.put(lx, ey + 1, "E")
        c.put(rx, ey, "E")
        c.put(rx, ey + 1, "E")
        c.put(lx - 1, ey, "F")
        c.put(lx - 1, ey + 1, "R")
        c.put(rx - 1, ey, "F")
        c.put(rx - 1, ey + 1, "R")


def sway_lower_hair(c, dx):
    """Alt saç ve pelerin uçlarını (y=23..28) nazikçe kaydırır."""
    if dx == 0:
        return
    src = c.copy()
    for y in range(23, 29):
        for x in range(4, 11):
            c.clear(x, y)
        for x in range(21, 28):
            c.clear(x, y)
    for y in range(23, 29):
        for x in range(4, 11):
            ch = src.get(x, y)
            if ch != ".":
                c.put(x + dx, y, ch)
        for x in range(21, 28):
            ch = src.get(x, y)
            if ch != ".":
                c.put(x + dx, y, ch)


# ---------------------------------------------------------------------------
# 3/4 SAĞA DÖNÜK SKIRK v3 BAŞ BİLEŞENLERİ (Run, Sit-Sleep, Dash, Glide)
# Pürüzsüz yuvarlak yanak, onaylı yakut-kırmızı gözler ve huzurlu 2px kapalı uyku gözleri!
# ---------------------------------------------------------------------------
HEAD_R_OPEN = [
    "..............0.................",  # 00
    "........1111122.................",  # 01
    "......1133334025................",  # 02
    ".....13333446678................",  # 03
    "....1333464444692...............",  # 04
    "...A334644464466B0..............",  # 05
    "...A4464446644665A..............",  # 06: yumuşak sağ saç kenarı
    "...A4644466C6EE66A..............",  # 07: serin diyagonal alın
    "..A464466C6EFEEEFC..............",  # 08: gözler (x+11, x+16) — çıkıntısız pürüzsüz yanak!
    "..A6466C6C4EREEERC..............",  # 09: yakut-kırmızı gözler!
    "..A646646C4sEEEEsC..............",  # 10: narin ince yanak (allıksız, soğuk)
    "...A646464CCEEEECC..............",  # 11: yumuşak temiz çene
]

HEAD_R_CLOSED = [
    "..............0.................",  # 00
    "........1111122.................",  # 01
    "......1133334025................",  # 02
    ".....13333446678................",  # 03
    "....1333464444692...............",  # 04
    "...A334644464466B0..............",  # 05
    "...A4464446644665A..............",  # 06
    "...A4644466C6EE66A..............",  # 07
    "..A464466C6EsEEEsC..............",  # 08: hafif düşük üst göz kapağı
    "..A6466C6C4FFEsFFC..............",  # 09: 2px genişliğinde huzurlu KAPALI kirpik çizgisi!
    "..A646646C4sEEEEsC..............",  # 10: dingin porselen yanak
    "...A646464CCEEEECC..............",  # 11: yumuşak çene
]

HEAD_R_HALF = [
    "..............0.................",  # 00
    "........1111122.................",  # 01
    "......1133334025................",  # 02
    ".....13333446678................",  # 03
    "....1333464444692...............",  # 04
    "...A334644464466B0..............",  # 05
    "...A4464446644665A..............",  # 06
    "...A4644466C6EE66A..............",  # 07
    "..A464466C6EsEEEsC..............",  # 08
    "..A6466C6C4FREERFC..............",  # 09: yarı kısılmış uykulu yakut bakış
    "..A646646C4sEEEEsC..............",  # 10
    "...A646464CCEEEECC..............",  # 11
]


def draw_head_r(c, ox=2, oy=2, eyes="open"):
    tpl = {"open": HEAD_R_OPEN, "closed": HEAD_R_CLOSED, "half": HEAD_R_HALF}[eyes]
    c.blit(tpl, ox, oy)


# ---------------------------------------------------------------------------
# SATIR 0: Idle (6 kare)
# ---------------------------------------------------------------------------
def build_idle():
    frames = []
    # 0: Temel onaylı duruş
    frames.append(IDLE0.copy())

    # 1: Hafif sağa saç salınımı + toka parıltısı
    f1 = IDLE0.copy()
    sway_lower_hair(f1, 1)
    f1.put(25, 0, "0")
    frames.append(f1)

    # 2: Sakin nefes + ince camgöbeği kıvılcım
    f2 = IDLE0.copy()
    sway_lower_hair(f2, 1)
    f2.put(25, 1, "2")
    f2.put(6, 21, "0")
    frames.append(f2)

    # 3: Ağır, soğuk göz kırpma
    f3 = IDLE0.copy()
    set_eyes(f3, "blink")
    frames.append(f3)

    # 4: Gözler yeniden açılır, saç sola hafif salınır
    f4 = IDLE0.copy()
    sway_lower_hair(f4, -1)
    f4.put(26, 20, "2")
    frames.append(f4)

    # 5: Duruşa dingin dönüş
    f5 = IDLE0.copy()
    f5.put(25, 1, "0")
    frames.append(f5)
    return frames


# ---------------------------------------------------------------------------
# SATIR 1 & 2: RunRight (8 kare) & RunLeft (8 kare)
# ---------------------------------------------------------------------------
def build_run_right():
    frames = []
    # 8 fazlı ölçülü, asil 3/4 yürüyüş/koşu: (bob, stride, hair_wave)
    phases = [
        (0,  3, 0),  # 0: sağ ayak ileri temas
        (1,  2, 1),  # 1: hafif çöküş
        (0,  0, 1),  # 2: geçiş
        (-1, -2, 0), # 3: yükselme
        (0, -3, -1), # 4: sol ayak ileri temas
        (1, -2, 0),  # 5: hafif çöküş
        (0,  0, -1), # 6: geçiş
        (-1, 2, 1),  # 7: yükselme
    ]
    for idx, (bob, st, hw) in enumerate(phases):
        c = Canvas()
        # Arkaya uçuşan uzun gümüş saç kuyruğu (sola doğru)
        tail = [
            "....A46444......",
            "...A464446......",
            "..A6464466......",
            ".A6464C646......",
            "A699C64646......",
            "A19A.A646.......",
            ".9A...A9........",
        ]
        c.blit(tail, 2 + (hw if hw < 0 else 0), 15 + bob)
        if hw > 0:
            c.blit(["A46", "9A."], 1, 18 + bob)

        # Gövde (3/4 sağa dönük beyaz/lacivert/lila abyssal kıyafet)
        torso = [
            "....AC7997B.....",  # 14
            "...A6C3IJ34C....",  # 15
            "...A64377346A...",  # 16
            "..A464344346A...",  # 17
            "..A6KK3JJ3K6A...",  # 18
            "..A6CB4II45KA...",  # 19
            "..A6BB4584BKA...",  # 20
            "..A6763IJ367A...",  # 21
            ".A6996525569A...",  # 22
            ".A1A.9525885A...",  # 23
            ".9A..9L2K8KL9...",  # 24
        ]
        c.blit(torso, 8, 14 + bob)

        # Kol salınımı (kozmik lila-lacivert eldiven)
        arm_dx = -1 if st > 0 else (1 if st < 0 else 0)
        c.blit(["KK", "B5", "79"], 16 + arm_dx, 19 + bob)
        c.blit(["K6", "5B", "97"], 10 - arm_dx, 19 + bob)

        # Bacaklar ve çizmeler (y=25..31, temas karelerinde y=31'de!)
        ly = 25 + bob
        foot_y = 31
        if st >= 2:
            # Sağ ileri, sol geri
            c.blit(["LLL", "BBB", "779"], 16, ly)
            c.blit(["A7.", "A8.", "979"], 17, min(foot_y - 2, ly + 3))
            c.blit(["LLL", "BBB", "779"], 11, ly)
            c.blit(["A7.", "A8.", "979"], 10, min(foot_y - 2, ly + 3))
        elif st <= -2:
            # Sol ileri, sağ geri
            c.blit(["LLL", "BBB", "779"], 16, ly)
            c.blit(["A7.", "A8.", "979"], 15, min(foot_y - 2, ly + 3))
            c.blit(["LLL", "BBB", "779"], 12, ly)
            c.blit(["A7.", "A8.", "979"], 13, min(foot_y - 2, ly + 3))
        else:
            # Geçiş: bacaklar birbirine yakın, arka ayak hafif kalkık
            c.blit(["LLL", "BBB", "779"], 14, ly)
            c.blit(["A7.", "A8.", "979"], 14, foot_y - 2)
            c.blit(["LL.", "BB.", "79."], 12, ly)
            c.blit(["A7", "97"], 11, foot_y - 3)

        # 3/4 sağa dönük onaylı v3 baş
        draw_head_r(c, ox=2, oy=2 + bob, eyes="open")

        # İnce hareket parıltısı
        if idx in (0, 4):
            c.put(5, 22 + bob, "2")
        frames.append(c)
    return frames


def build_run_left(run_right):
    return [f.hflip() for f in run_right]


# ---------------------------------------------------------------------------
# SATIR 3: Wave (4 kare) — Soğuk selam + küçük camgöbeği parıltı
# ---------------------------------------------------------------------------
def build_wave():
    frames = []
    for i in range(4):
        c = IDLE0.copy()
        # Sağ kol (izleyiciye göre sağda, x=21..25) nazikçe yükselir
        for y in range(18, 25):
            for x in range(21, 27):
                if c.get(x, y) in ("K", "5", "B", "7", "9", "A", "6", "1"):
                    if x >= 22:
                        c.clear(x, y)
        if i == 0:
            c.blit(["KK6", "5BK", "79."], 21, 18)
            c.put(24, 16, "2")
        elif i == 1:
            c.blit(["..K", ".5K", "KB6", "79."], 21, 15)
            c.sparkle(25, 13, "0", "2")
        elif i == 2:
            c.blit(["..0", ".5K", "KB6", "79."], 21, 14)
            c.sparkle(25, 11, "0", "2")
            sway_lower_hair(c, 1)
        else:
            c.blit([".5K", "KB6", "79."], 21, 16)
            c.put(25, 13, "2")
        frames.append(c)
    return frames


# ---------------------------------------------------------------------------
# SATIR 4: Jump (5 kare) — Zahmetsiz Hiçlik dikey süzülüş sıçraması
# ---------------------------------------------------------------------------
def build_jump():
    frames = []
    # 0: Hafif hazırlık (y=31'de sabit, ayak altında camgöbeği ışıltı)
    f0 = Canvas()
    f0.blit_canvas(IDLE0, 0, 27, dx=0, dy=1)
    f0.blit_canvas(IDLE0, 28, 32, dx=0, dy=0)
    f0.blit(["..202..202.."], 10, 31)
    frames.append(f0)

    # 1: Zahmetsiz yükseliş (dy=-2, bacaklar hafif açık, saç ve etek süzülür)
    f1 = Canvas()
    f1.blit_canvas(IDLE0, 0, 26, dx=0, dy=-2)
    f1.blit(["..9LLL..LLL9.."], 9, 24)
    f1.blit(["...BBB..BBB..."], 9, 25)
    f1.blit(["...779..779..."], 9, 26)
    f1.blit(["....A7..A7...."], 9, 27)
    f1.blit(["....97..97...."], 9, 28)
    f1.blit(["..208802.."], 11, 30)
    f1.sparkle(6, 22, "0", "2")
    frames.append(f1)

    # 2: Zirve süzülüş (dy=-3, tek diz hafif bükülü, camgöbeği aura halkası)
    f2 = Canvas()
    f2.blit_canvas(IDLE0, 0, 25, dx=0, dy=-3)
    f2.blit(["..9LLL...LLL9."], 9, 22)
    f2.blit(["..BBB.....BBB."], 9, 23)
    f2.blit(["..779....779.."], 9, 24)
    f2.blit(["..A8.....A7..."], 9, 25)
    f2.blit(["..97.....A8..."], 9, 26)
    f2.blit([".........97..."], 9, 27)
    f2.blit([".28000082."], 11, 29)
    f2.sparkle(26, 17, "0", "2")
    f2.sparkle(5, 19, "0", "2")
    frames.append(f2)

    # 3: Süzülerek iniş (dy=-1, saçlar hafif kabarık)
    f3 = Canvas()
    f3.blit_canvas(IDLE0, 0, 29, dx=0, dy=-1)
    f3.blit(["...A8...A8..."], 9, 28)
    f3.blit(["..979...979.."], 9, 29)
    f3.blit(["...20802..."], 11, 31)
    frames.append(f3)

    # 4: Sessiz iniş (y=31)
    f4 = IDLE0.copy()
    f4.put(10, 31, "2")
    f4.put(21, 31, "2")
    frames.append(f4)
    return frames


# ---------------------------------------------------------------------------
# SATIR 5: Sit (8 kare) — HAVADA UYUMA (skirk_ref.mp4 00:11-00:27)
# Kare 0-2: Yerden havalanıp havada oturma pozuna geçiş (SitDown / tersi SitUp)
# Kare 3-7: Gözleri kapalı havada uyuma döngüsü (havada bükülü sol diz, sarkan
#           sağ bacak, kucakta havada süzülen mavi kristal, uçuşan gümüş saçlar)
# ---------------------------------------------------------------------------
def build_sit():
    frames = []

    # 0: Yerden ayrılma başlangıcı — botların altında hiçlik ışıltısı, saçlar hafif havalanır
    f0 = IDLE0.copy()
    sway_lower_hair(f0, -1)
    f0.blit(["2802", "...."], 14, 30)
    f0.put(11, 31, "8")
    f0.put(20, 31, "8")
    f0.sparkle(23, 22, "0", "2")
    frames.append(f0)

    # 1: Havalanma & 3/4 dönüş (dy=-2) — sol diz kalkmaya başlar, gümüş saçlar sola savrulur
    f1 = Canvas()
    f1.blit([
        "...A464446...",
        "..A4644466...",
        ".A6464466C...",
        "A699C64646...",
        "A19A.A646....",
    ], 3, 14)
    f1.blit([
        "...AC7997B...",
        "..A6C3IJ34C..",
        "..A64377346A.",
        ".A464344346A.",
        ".A6KK3JJ3K6A.",
        ".A6CB4II45KA.",
        ".A6BB4584BKA.",
        ".A6763IJ367A.",
        "A6996525569A.",
    ], 10, 12)
    # Bacaklar: sol bacak hafif öne kalkık, sağ bacak aşağı süzülür
    f1.blit(["..LLL9", ".BBB..", ".779..", "A8....", "97...."], 14, 21)
    f1.blit(["LLL.", "BBB.", "779.", ".A8.", ".97."], 19, 20)
    draw_head_r(f1, ox=3, oy=1, eyes="open")
    f1.blit(["..820028.."], 12, 30)
    f1.sparkle(24, 18, "0", "2")
    frames.append(f1)

    # 2: Tam havada oturma pozuna geçiş (dy=-4), gözler yarı kapalı, kristal oluşuyor
    f2 = _draw_floating_sleep(bob=0, eyes="half", hair_phase=0, shard_dy=0, glow=1)
    frames.append(f2)

    # 3-7: 5 karelik kusursuz HAVADA UYUMA döngüsü (gözler huzurla KAPALI!)
    loop_specs = [
        (0,  0,  0, 1),  # 3
        (-1, 1, -1, 2),  # 4: nazikçe 1px yükselir, kristal parlar
        (-1, 2, -1, 2),  # 5: zirvede dingin süzülüş
        (0,  1,  0, 1),  # 6: hafifçe alçalır
        (1,  0,  1, 1),  # 7: yumuşak dip, 3'e akıcı bağlanır
    ]
    for bob, hp, sdy, gl in loop_specs:
        frames.append(_draw_floating_sleep(bob=bob, eyes="closed", hair_phase=hp, shard_dy=sdy, glow=gl))
    return frames


def _draw_floating_sleep(bob, eyes, hair_phase, shard_dy, glow):
    """skirk_ref.mp4 00:13-00:24 havada uyuma pozu:
    Sağa 3/4 eğimli, sol diz yukarı bükülü, sağ bacak zarifçe aşağı sarkık,
    eller kucakta havada süzülen mavi kristal tutuyor, gümüş saçlar sola dalgalanıyor.
    """
    c = Canvas()
    by = 1 + bob  # 4-5px yerden yüksekte!

    # 1) Arkaya sıfır yerçekiminde dalgalanan uzun gümüş saçlar ve beyaz pelerin kuyrukları
    hair_waves = [
        [
            ".....A334464..",
            "...AA4464446..",
            "..A44644466C..",
            ".A464466466C..",
            "A64664C6464C..",
            "A69C6464C64...",
            ".A9A.A6466....",
            "..9...A69.....",
            ".......9......",
        ],
        [
            "....A334464...",
            "..AA4464446...",
            ".A44644466C...",
            "A464466466C...",
            "A64664C6464C..",
            ".A69C6464C64..",
            "..A9A.A6466...",
            "...9...A69....",
            "........9.....",
        ],
        [
            "......A334464.",
            "....AA4464446.",
            "..A44644466C..",
            ".A464466466C..",
            "A64664C6464C..",
            "A69C6464C64...",
            ".A9A..A6466...",
            "..9....A69....",
            "........9.....",
        ],
    ]
    c.blit(hair_waves[hair_phase % 3], 1, 10 + by)

    # 2) Havada hafif geriye yaslı gövde (beyaz elbise + altın kolye + koyu boyunluk)
    torso = [
        "...AC7997B....",  # y=12+by
        "..A6C3IJ34C...",  # 13
        "..A64377346A..",  # 14
        ".A464344346A..",  # 15
        ".A6443JJ346A..",  # 16
        ".A6KK4II4K6A..",  # 17: kucakta kavuşan kozmik lila kollar
        ".A6CB5KK5BKA..",  # 18: kavuşuk eller (kristalin altı)
        ".A664458466A..",  # 19: beyaz etek katı
        "A69643IJ349A..",  # 20: etek açılımı
    ]
    c.blit(torso, 9, 12 + by)

    # 3) Havada bükülü yüksek sol bacak + aşağı sarkan zarif sağ bacak (video 00:14-00:22!)
    # Sağ bacak (arkada, zarifçe aşağı çapraz sarkan ince çizmeli bacak)
    c.blit([
        "LLL..",  # 21
        "BBB..",  # 22
        "779..",  # 23
        ".A8..",  # 24
        ".97..",  # 25
    ], 15, 21 + by)
    # Sol bacak (önde, diz yüksekçe bükülü — görünmez tahtta oturur gibi!)
    c.blit([
        ".KLL88.",  # 19: diz öne yükselir
        "LLBB5L.",  # 20: uyluk + bükülü diz
        "...BBB.",  # 21: incik aşağı iner
        "...779.",  # 22
        "..A89..",  # 23
        "..97...",  # 24: zarif sivri bot ucu havada!
    ], 18, 19 + by)

    # 4) Kucak/el üstünde süzülen parlayan mavi-camgöbeği Hiçlik Kristali
    cx, cy = 22, 15 + by + shard_dy
    c.put(cx, cy - 1, "0")
    c.put(cx, cy, "2")
    c.put(cx, cy + 1, "8")
    if glow >= 2:
        c.put(cx - 1, cy, "2")
        c.put(cx + 1, cy, "2")

    # 5) 3/4 sağa dönük, hafif eğik, gözleri HUZURLA KAPALI Skirk v3 başı
    draw_head_r(c, ox=2, oy=by, eyes=eyes)

    # 6) Etrafta yavaşça süzülen küçük geometrik kristal parçacıkları (video 00:15-00:23)
    sh_off = hair_phase % 3
    c.blit([".2", "85"], 25, 19 + by - sh_off)
    c.put(7, 23 + by + (1 if sh_off == 1 else 0), "K")
    c.put(26, 13 + by + (sh_off // 2), "0" if glow >= 2 else "2")

    # 7) Zemin hizasında (y=30..31) hafif hiçlik gölgesi/parıltısı (havada duruşu belirginleştirir!)
    c.blit(["...758202857..."], 9, 31)
    if glow >= 2:
        c.blit([".....202....."], 10, 30)
    return c


# ---------------------------------------------------------------------------
# SATIR 6: Talk (6 kare) — Ölçülü, sakin konuşma
# ---------------------------------------------------------------------------
def build_talk():
    frames = []
    for i in range(6):
        c = IDLE0.copy()
        # Konuşurken hafif tek el jesti (x=21..25)
        if i in (1, 2, 3):
            for y in range(19, 25):
                for x in range(22, 26):
                    c.clear(x, y)
            if i == 1:
                c.blit(["K6", "5B", "79"], 22, 18)
            elif i == 2:
                c.blit([".K", "5K", "B7"], 22, 17)
                c.put(24, 15, "2")
            else:
                c.blit(["K6", "5B", "79"], 22, 18)
        elif i == 4:
            set_eyes(c, "half")
        if i in (2, 4):
            sway_lower_hair(c, 1)
        frames.append(c)
    return frames


# ---------------------------------------------------------------------------
# SATIR 7: Play (6 kare) — Çift Hiçlik Bıçağı + Keskin Çapraz Kesiş Gösterisi
# ---------------------------------------------------------------------------
def build_play():
    frames = []

    # 0: İki elde kalın kabzalı kristal Hiçlik Bıçağı (koldan kesintisiz bağlı)
    f0 = IDLE0.copy()
    sway_lower_hair(f0, -1)
    # Sol elden dışa-aşağı uzanan kristal bıçak
    f0.line(8, 20, 3, 24, "5")
    f0.line(8, 21, 4, 24, "2")
    f0.line(7, 21, 3, 23, "0")
    f0.put(8, 20, "I")
    # Sağ elden dışa-aşağı uzanan kristal bıçak
    f0.line(23, 20, 28, 24, "5")
    f0.line(23, 21, 27, 24, "2")
    f0.line(24, 21, 28, 23, "0")
    f0.put(23, 20, "I")
    frames.append(f0)

    # 1: İki kol yana açılır, ikiz bıçaklar yukarı kavisle savrulur (kopuk değil, bileğe bağlı!)
    f1 = IDLE0.copy()
    sway_lower_hair(f1, 1)
    # Sol kol & yukarı açılan kavisli bıçak + hareket izi
    f1.blit(["..K5", ".5BI", "7B.."], 6, 17)
    f1.line(7, 17, 2, 11, "V")
    f1.line(7, 16, 3, 11, "2")
    f1.line(6, 16, 3, 12, "0")
    f1.blit(["02", "5."], 2, 10)
    # Sağ kol & yukarı açılan kavisli bıçak + hareket izi
    f1.blit(["5K..", "IB5.", "..B7"], 22, 17)
    f1.line(24, 17, 29, 11, "V")
    f1.line(24, 16, 28, 11, "2")
    f1.line(25, 16, 28, 12, "0")
    f1.blit(["20", ".5"], 28, 10)
    frames.append(f1)

    # 2: ZİRVE X-KESİŞ! İki bıçak önünde parlak çok katmanlı Hiçlik X-kesişi patlatır!
    f2 = IDLE0.copy()
    sway_lower_hair(f2, -1)
    f2.line(4, 9, 27, 25, "V")
    f2.line(5, 9, 28, 25, "5")
    f2.line(4, 10, 27, 26, "2")
    f2.line(5, 10, 26, 25, "0")
    f2.line(27, 9, 4, 25, "V")
    f2.line(26, 9, 3, 25, "5")
    f2.line(27, 10, 4, 26, "2")
    f2.line(26, 10, 5, 25, "0")
    f2.blit([
        "..0..",
        ".030.",
        "03330",
        ".030.",
        "..0..",
    ], 13, 15)
    frames.append(f2)

    # 3: Çift bıçak dışa geniş yayla savrulup tamamlanır (koldan kesintisiz bıçak + yay izi)
    f3 = IDLE0.copy()
    sway_lower_hair(f3, 1)
    f3.line(8, 20, 2, 17, "5")
    f3.line(8, 21, 3, 18, "2")
    f3.line(7, 20, 3, 17, "0")
    f3.put(8, 20, "I")
    f3.blit(["20", "52", "L."], 1, 14)
    f3.line(23, 20, 29, 17, "5")
    f3.line(23, 21, 28, 18, "2")
    f3.line(24, 20, 28, 17, "0")
    f3.put(23, 20, "I")
    f3.blit(["02", "25", ".L"], 29, 14)
    f3.put(15, 12, "0")
    frames.append(f3)

    # 4: Bıçakları soğukkanlılıkla aşağı indirir, buz kıvılcımları süzülür
    f4 = IDLE0.copy()
    f4.line(8, 20, 4, 24, "8")
    f4.line(8, 21, 5, 24, "2")
    f4.put(8, 20, "I")
    f4.line(23, 20, 27, 24, "8")
    f4.line(23, 21, 26, 24, "2")
    f4.put(23, 20, "I")
    f4.put(4, 17, "0")
    f4.put(27, 17, "0")
    frames.append(f4)

    # 5: Bıçaklar ince parıltılara dağılır, vakur bekleyişe dönüş
    f5 = IDLE0.copy()
    f5.put(6, 22, "2")
    f5.put(25, 22, "2")
    f5.put(7, 25, "8")
    f5.put(24, 25, "8")
    frames.append(f5)
    return frames


# ---------------------------------------------------------------------------
# SATIR 8: Think (6 kare) — Soğuk taktik düşünce, yan bakış
# ---------------------------------------------------------------------------
def build_think():
    frames = []
    for i in range(6):
        c = IDLE0.copy()
        if i in (1, 2, 3, 4):
            set_eyes(c, "right" if i in (1, 2) else "left")
            # Çene altına gelen tek eldivenli el
            c.blit(["5K", "7B"], 18, 14)
        if i == 2:
            c.sparkle(26, 8, "0", "2")
        elif i == 3:
            c.sparkle(27, 7, "0", "8")
        elif i == 4:
            c.put(26, 8, "2")
        frames.append(c)
    return frames


# ---------------------------------------------------------------------------
# SATIR 9-10: Doll (16 kare) — UZAY YARIĞINA GİRİŞ/ÇIKIŞ (skirk_ref.mp4 00:02-00:09)
#   0-4 : Yarığı yatay kesip açar ve yarığın içine dalar!
#   5-12: Yalnız parçalanmış cam-kristal görünümlü Hiçlik Yarığı döngüsü
#  13-15: Parçalanmış yarıktan buz kılıcıyla adım atıp çıkar ve yarık kapanır
# ---------------------------------------------------------------------------
def _draw_shattered_rift(c, phase=0, wide=True):
    """skirk_ref.mp4 00:06-00:08'deki kırık cam görünümlü koyu uzay yarığı."""
    if wide:
        core = [
            "..............2...............",  # y=6
            ".............252..............",  # 7
            "............25V52.............",  # 8
            "...........25VVV52............",  # 9
            ".........25VVVVVV52...........",  # 10
            "....202255VVVVVVVV552202......",  # 11
            ".02255VVVVVVVVVVVVVVVV55220...",  # 12
            "2055VVVVVVVVVVVVVVVVVVVV5502..",  # 13
            ".02255VVVVVVVVVVVVVVVV55220...",  # 14
            "....202255VVVVVVVV552202......",  # 15
            ".........25VVVVVV52...........",  # 16
            "..........25VVVV52............",  # 17
            "...........25VV52.............",  # 18
            "............2552..............",  # 19
            ".............22...............",  # 20
        ]
        c.blit(core, 1, 6)
        # Kırık cam çatlak kolları (fazla hafifçe titreşir)
        c.line(8, 8, 13, 11, "0" if phase % 4 == 0 else "2")
        c.line(23, 8, 18, 11, "0" if phase % 4 == 2 else "2")
        c.line(9, 19, 13, 16, "2" if phase % 4 == 1 else "8")
        c.line(22, 19, 18, 16, "2" if phase % 4 == 3 else "8")
        c.line(15, 4, 15, 7, "0" if phase % 2 == 0 else "2")
        # Karanlık hiçlik çekirdeğinde yavaşça dönen derin uzay yıldızları
        stars = [(12, 13), (18, 12), (15, 15), (14, 11), (19, 14), (11, 12), (16, 10), (17, 15)]
        st1 = stars[phase % 8]
        st2 = stars[(phase + 4) % 8]
        c.put(st1[0], st1[1], "8")
        c.put(st2[0], st2[1], "L")
        c.put(15, 13, "5" if phase % 2 == 0 else "7")
    else:
        slit = [
            ".........202.........",
            "....02255VVV55220....",
            "02255VVVVVVVVVVV55220",
            "....02255VVV55220....",
            ".........202.........",
        ]
        c.blit(slit, 5, 12)

    # Dış kenarda dolaşan elektrik camgöbeği kıvılcımları
    sparks = [
        (6, 9), (25, 10), (10, 18), (22, 17),
        (4, 15), (27, 14), (14, 5), (17, 21),
    ]
    sx1, sy1 = sparks[phase % len(sparks)]
    sx2, sy2 = sparks[(phase + 3) % len(sparks)]
    c.put(sx1, sy1, "0")
    c.put(sx2, sy2, "2")


def build_doll():
    frames = []

    # 0: Kolunu yana kaldırır, parmak ucunda parlak kesik kıvılcımı belirir (video 00:02)
    f0 = IDLE0.copy()
    sway_lower_hair(f0, -1)
    f0.blit(["..02", ".2K.", "5B.."], 22, 14)
    f0.sparkle(25, 13, "0", "2")
    frames.append(f0)

    # 1: Havada jilet gibi parlak yatay beyaz-camgöbeği uzay kesiği çizer! (video 00:03)
    f1 = IDLE0.copy()
    sway_lower_hair(f1, -2)
    f1.line(2, 14, 29, 14, "0")
    f1.line(5, 13, 26, 13, "2")
    f1.line(5, 15, 26, 15, "2")
    f1.sparkle(16, 14, "0", "2")
    frames.append(f1)

    # 2: Yarık genişler, Skirk öne eğilip yarığa doğru hamle yapar (video 00:04 başı)
    f2 = Canvas()
    _draw_shattered_rift(f2, phase=0, wide=False)
    f2.blit(["..A46444", ".A646446", "A699C646"], 1, 14)
    f2.blit([
        "..AC7997B..",
        ".A6C3IJ34C.",
        ".A64377346A",
        "A6KK3JJ3K6A",
        "A6CB4II45KA",
        "..9LLL.LLL9",
        "..BBB...BBB",
        "..779...779",
        "..A8.....A8",
        ".979....979",
    ], 8, 16)
    draw_head_r(f2, ox=2, oy=5, eyes="open")
    f2.line(18, 13, 29, 13, "0")
    f2.line(19, 14, 28, 14, "2")
    frames.append(f2)

    # 3: Skirk BAŞ ÖNDE YARIĞIN İÇİNE DALAR! (video 00:04)
    f3 = Canvas()
    _draw_shattered_rift(f3, phase=1, wide=True)
    # Gövdenin önü yarığa girmiş, uzun gümüş saç ve bacaklar arkadan içeri süzülüyor
    f3.blit([
        "..A44644....",
        ".A4644466...",
        "A6464466C...",
        ".A69C646....",
        "...9LLL.....",
        "...BBB......",
        "...779......",
    ], 16, 11)
    f3.sparkle(16, 13, "0", "2")
    frames.append(f3)

    # 4: Son gümüş saç parıltısı da yarığa çekilip kaybolur (video 00:05)
    f4 = Canvas()
    _draw_shattered_rift(f4, phase=2, wide=True)
    f4.sparkle(16, 13, "0", "2")
    f4.put(20, 12, "4")
    f4.put(21, 13, "6")
    frames.append(f4)

    # 5-12: 8 karelik KESİNTİSİZ Kırık Uzay Yarığı döngüsü (Skirk içeride — zıplama/kırpma yok!)
    for p in range(8):
        f = Canvas()
        _draw_shattered_rift(f, phase=p, wide=True)
        frames.append(f)

    # 13: Parçalanmış yarıktan Skirk'ün tüm gövdesi parlayarak öne adım atar! (video 00:06-00:07)
    f13 = Canvas()
    _draw_shattered_rift(f13, phase=3, wide=True)
    f13.blit_canvas(IDLE0, 0, 32, dx=0, dy=-1)
    f13.blit(["20802"], 13, 28)
    f13.sparkle(9, 13, "0", "2")
    f13.sparkle(22, 13, "0", "2")
    frames.append(f13)

    # 14: Skirk yarığın önünde tam durur, sağ elinde buz-kristal Hiçlik Kılıcı parlar! (video 00:08)
    f14 = Canvas()
    _draw_shattered_rift(f14, phase=4, wide=True)
    f14.blit_canvas(IDLE0, 0, 32, dx=0, dy=0)
    f14.line(24, 19, 29, 27, "2")
    f14.line(24, 20, 28, 27, "0")
    f14.put(23, 19, "I")
    f14.sparkle(29, 27, "0", "2")
    frames.append(f14)

    # 15: Yarık ince kıvılcımlara dağılıp kapanır, Skirk dingin duruşuna döner (video 00:09)
    f15 = IDLE0.copy()
    f15.put(5, 11, "2")
    f15.put(26, 12, "2")
    f15.put(8, 16, "8")
    f15.put(24, 17, "8")
    f15.put(15, 6, "0")
    frames.append(f15)

    return frames


# ---------------------------------------------------------------------------
# SATIR 11: Dash (8 kare) — Çift Vuruşlu Hiçlik Kılıcı Kombo Hamlesi (sağa)
# Idle[0] ile birebir aynı boyda (oy=2..3, y=31 tam bacak), 2 farklı kavisli
# çok katmanlı Hiçlik Hilal Kesişi (aşağı iniş + ters yukarı kesiş)!
# ---------------------------------------------------------------------------
def _dash_body(c, ox, oy, stance="lunge"):
    """Idle ile aynı boyda 3/4 sağa dönük savaş duruşu gövdesi."""
    # Arkaya yatay savrulan uzun gümüş saç
    c.blit([
        "A334464446..",
        "A44644466C..",
        ".A6464466C..",
        "..A69C646...",
        "...A9A......",
    ], max(0, ox - 2), oy + 12)
    # Tam boy gövde (y=oy+12..oy+29 -> y=31 zemin!)
    c.blit([
        "..AC7997B..",   # +12 (boyun)
        ".A6C3IJ34C.",   # +13
        ".A64377346A",   # +14
        "A464344346A",   # +15
        "A6KK3JJ3K6A",   # +16
        "A6CB4II45KA",   # +17
        "A6BB4584BKA",   # +18
        "A6763IJ367A",   # +19
        "A699652556A",   # +20
    ], ox + 6, oy + 12)
    if stance == "crouch":
        c.blit([
            "..9LLL.LLL9",
            "..BBB...BBB",
            ".779.....779",
            ".A8.......A8",
            "979......979",
        ], ox + 6, oy + 21)
    elif stance == "lunge":
        c.blit([
            "..9LLL..LL9.",
            ".BBB.....BBB",
            "779.......79",
            "A8........A8",
            "97........97",
        ], ox + 6, oy + 21)
    else:
        c.blit([
            "..9LLL.LLL9",
            "..BBB...BBB",
            "..779...779",
            "..A7.....A7",
            "..A8.....A8",
            ".979....979",
        ], ox + 6, oy + 21)
    draw_head_r(c, ox=ox, oy=oy, eyes="open")


def build_dash():
    frames = []

    # 0: Alçak kılıç çekme hazırlığı (oy=3) — kalın Hiçlik Kılıcı geride enerji topluyor
    f0 = Canvas()
    _dash_body(f0, ox=1, oy=3, stance="crouch")
    f0.line(10, 20, 2, 25, "V")
    f0.line(10, 21, 3, 25, "5")
    f0.line(9, 21, 2, 24, "2")
    f0.line(9, 20, 3, 24, "0")
    f0.put(10, 20, "I")
    f0.sparkle(2, 24, "3", "2")
    frames.append(f0)

    # 1: Kılıcı başının üstüne keskinçe kaldırır — parlak kristal kılıç doğrudan yukarı-sağa uzanır!
    f1 = Canvas()
    _dash_body(f1, ox=1, oy=2, stance="lunge")
    f1.line(18, 17, 27, 6, "V")
    f1.line(19, 17, 28, 7, "5")
    f1.line(18, 16, 27, 5, "2")
    f1.line(19, 16, 27, 6, "0")
    f1.line(20, 15, 26, 7, "3")
    f1.put(17, 17, "I")
    f1.put(18, 18, "J")
    f1.sparkle(27, 6, "3", "2")
    frames.append(f1)

    # 2: ZİRVE 1. VURUŞ — DEV ÇOK KATMANLI AŞAĞI HİÇLİK HİLAL KESİŞİ!
    f2 = Canvas()
    _dash_body(f2, ox=2, oy=2, stance="lunge")
    crescent1 = [
        "...202.........",  # y=4
        "....5202.......",  # 5
        ".....V5202.....",  # 6
        "......LV5202...",  # 7
        ".......LV5200..",  # 8
        "........LV5230.",  # 9
        ".........V52302",  # 10
        ".........V52330",  # 11
        "..........52330",  # 12
        "..........52330",  # 13
        "..........52330",  # 14
        "..........52330",  # 15
        ".........V52330",  # 16
        ".........V52302",  # 17
        "........LV5230.",  # 18
        ".......LV5200..",  # 19
        "......LV5202...",  # 20
        ".....V5202.....",  # 21
        "....5202.......",  # 22
        "...202.........",  # 23
        "..2............",  # 24
    ]
    f2.blit(crescent1, 17, 4)
    f2.put(19, 19, "I")
    f2.line(20, 19, 28, 22, "0")
    frames.append(f2)

    # 3: Kesiş ileri fırlayıp uzayı çatlatır (parçalanan hiçlik kıvılcımları)
    f3 = Canvas()
    _dash_body(f3, ox=3, oy=2, stance="lunge")
    shatter = [
        "....02.........",  # 5
        ".....25........",  # 6
        "......V520.....",  # 7
        ".......LV520...",  # 8
        "........V5202..",  # 9
        ".........V5230.",  # 10
        "........2V52302",  # 11
        ".........V52302",  # 12
        "........0.52302",  # 13
        ".........V52302",  # 14
        "........2V52302",  # 15
        ".........V5230.",  # 16
        "........V5202..",  # 17
        ".......LV520...",  # 18
        "......V520.....",  # 19
        ".....25........",  # 20
        "....02.........",  # 21
    ]
    f3.blit(shatter, 17, 5)
    f3.sparkle(29, 13, "3", "2")
    frames.append(f3)

    # 4: ZİRVE 2. VURUŞ — KAVİSLİ TERS YUKARI YAY KESİŞİ (Akıcı Çift Kombo!)
    f4 = Canvas()
    _dash_body(f4, ox=3, oy=2, stance="stand")
    crescent2 = [
        ".........20302.",  # y=5
        ".......5203302.",  # 6
        ".....LV523302..",  # 7
        "....LV52302....",  # 8
        "...V52302......",  # 9
        "..V5202........",  # 10
        "..520..........",  # 11
        ".202...........",  # 12
        ".2.............",  # 13
    ]
    f4.blit(crescent2, 17, 5)
    # Alttan yukarıya kavisli mor-camgöbeği takip izi
    f4.line(18, 25, 29, 8, "V")
    f4.line(19, 25, 30, 9, "L")
    f4.line(19, 24, 30, 8, "2")
    f4.line(20, 23, 29, 9, "0")
    f4.sparkle(29, 7, "3", "2")
    frames.append(f4)

    # 5: Soğukkanlı bitiriş duruşu — kılıç aşağı-sağa sabit, ucundan buz kıvılcımları süzülür
    f5 = IDLE0.copy()
    sway_lower_hair(f5, -1)
    f5.line(22, 19, 29, 26, "V")
    f5.line(23, 19, 30, 26, "5")
    f5.line(22, 20, 29, 27, "2")
    f5.line(23, 20, 29, 26, "0")
    f5.put(22, 19, "I")
    f5.sparkle(29, 26, "3", "2")
    f5.put(28, 11, "2")
    f5.put(26, 14, "K")
    frames.append(f5)

    # 6: Kılıç ince camgöbeği parçacıklara dağılır
    f6 = IDLE0.copy()
    f6.put(24, 21, "0")
    f6.put(26, 23, "2")
    f6.put(28, 25, "8")
    f6.put(25, 18, "K")
    f6.put(29, 20, "2")
    frames.append(f6)

    # 7: Dingin temel duruşa dönüş
    frames.append(IDLE0.copy())
    return frames


# ---------------------------------------------------------------------------
# SATIR 12 & 13: ClimbRight & ClimbLeft (8'er kare) — Hiçlik Uçuşu (glide)
# 0-1 kalkış, 2-5 pürüzsüz süzülüş döngüsü, 6-7 iniş
# ---------------------------------------------------------------------------
def build_glide_right():
    frames = []
    # (bob, hair_wave, leg_bend, sparkle_phase)
    specs = [
        (0,  0, 0, 0),  # 0: kalkış başı
        (-2, 1, 1, 1),  # 1: yükseliş
        (-3, 0, 2, 2),  # 2: süzülüş döngüsü 1
        (-4, 1, 2, 3),  # 3: süzülüş döngüsü 2
        (-3, 2, 2, 4),  # 4: süzülüş döngüsü 3
        (-2, 1, 2, 5),  # 5: süzülüş döngüsü 4
        (-1, 0, 1, 6),  # 6: alçalış
        (0,  0, 0, 7),  # 7: yumuşak iniş
    ]
    for bob, hw, lb, sp in specs:
        c = Canvas()
        # Arkaya uçuşan uzun gümüş saç ve pelerin
        tail_x = 1 + (1 if hw == 2 else 0)
        c.blit([
            "....A3344644..",
            "..AA44644466..",
            ".A44644466C...",
            "A464466466C...",
            "A69C6464C6....",
            ".A9A.A646.....",
        ], tail_x, 12 + bob)

        # Süzülen gövde
        c.blit([
            "...AC7997B...",
            "..A6C3IJ34C..",
            "..A64377346A.",
            ".A464344346A.",
            ".A6KK3JJ3K6A.",
            ".A6CB4II45KA.",
            ".A6BB4584BKA.",
            ".A6763IJ367A.",
            "A6996525569A.",
        ], 10, 14 + bob)

        # Bacaklar: uçarken zarifçe arkaya eğimli, inişte düz
        if lb == 2:
            c.blit(["LLL.", "BBB.", "779.", "A8..", "97.."], 12, 23 + bob)
            c.blit(["LLL.", "BBB.", "779.", "A8..", "97.."], 17, 22 + bob)
        elif lb == 1:
            c.blit(["LLL.", "BBB.", "779.", "A8..", "97.."], 13, 23 + bob)
            c.blit(["LLL.", "BBB.", "779.", ".A8.", ".97."], 17, 23 + bob)
        else:
            c.blit(["LLL...LLL", "BBB...BBB", "779...779", ".A8....A8", "979...979"], 12, 23)

        # 3/4 sağa dönük onaylı v3 baş
        draw_head_r(c, ox=3, oy=2 + bob, eyes="open")

        # Hiçlik uçuş izi & camgöbeği parçacıklar
        if lb >= 1:
            c.line(2, 21 + bob, 9, 23 + bob, "8")
            c.put(3 + (sp % 4), 19 + bob, "2")
            c.put(5 + (sp % 3), 25 + bob, "0")
        if sp in (1, 3, 5):
            c.sparkle(25, 16 + bob, "0", "2")
        frames.append(c)
    return frames


def build_glide_left(glide_right):
    return [f.hflip() for f in glide_right]


# ---------------------------------------------------------------------------
# SAYFA BİRLEŞTİRME & ÖNİZLEME
# ---------------------------------------------------------------------------
def build_all_rows():
    idle = build_idle()
    run_r = build_run_right()
    run_l = build_run_left(run_r)
    wave = build_wave()
    jump = build_jump()
    sit = build_sit()
    talk = build_talk()
    play = build_play()
    think = build_think()
    doll = build_doll()
    dash = build_dash()
    climb_r = build_glide_right()
    climb_l = build_glide_left(climb_r)

    return [
        ("00 Idle", idle),
        ("01 RunRight", run_r),
        ("02 RunLeft", run_l),
        ("03 Wave", wave),
        ("04 Jump", jump),
        ("05 Sit (Uyuma)", sit),
        ("06 Talk", talk),
        ("07 Play", play),
        ("08 Think", think),
        ("09 Doll (Yarik 1)", doll[:8]),
        ("10 Doll (Yarik 2)", doll[8:]),
        ("11 Dash", dash),
        ("12 ClimbRight", climb_r),
        ("13 ClimbLeft", climb_l),
    ]


def export_sheet(rows, out_dir):
    sheet = Image.new("RGBA", (W * COLS, H * ROWS), (0, 0, 0, 0))
    for r_idx, (_, frames) in enumerate(rows):
        for c_idx, cv in enumerate(frames):
            im = cv.to_image().resize((S * ZOOM, S * ZOOM), Image.NEAREST)
            sheet.paste(im, (c_idx * W, r_idx * H + TOP_OFF), im)
    out_dir.mkdir(parents=True, exist_ok=True)
    sheet_path = out_dir / "spritesheet.png"
    sheet.save(sheet_path, optimize=True)

    pet = {
        "id": "skirk",
        "displayName": "Skirk",
        "personality": "stern",
        "spritesheetPath": "spritesheet.png",
        "license": "unspecified",
        "rise": "glide",
        "climb": True,
    }
    (out_dir / "pet.json").write_text(
        json.dumps(pet, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    print(f"Skirk v3 kaydedildi: {sheet_path} ({sheet.size[0]}x{sheet.size[1]})")
    return sheet


def export_preview(rows, preview_dir):
    preview_dir.mkdir(parents=True, exist_ok=True)
    z = 4
    cw = S * z
    lbl_w = 130
    pad = 8
    im_w = lbl_w + COLS * (cw + pad) + pad
    im_h = ROWS * (cw + pad) + pad

    for tag, bg, fg in [
        ("light", (242, 244, 248, 255), (32, 36, 50, 255)),
        ("dark", (26, 29, 40, 255), (226, 232, 240, 255)),
    ]:
        board = Image.new("RGBA", (im_w, im_h), bg)
        d = ImageDraw.Draw(board)
        for r_idx, (name, frames) in enumerate(rows):
            y = pad + r_idx * (cw + pad)
            d.text((10, y + cw // 2 - 6), name, fill=fg)
            for c_idx, cv in enumerate(frames):
                x = lbl_w + c_idx * (cw + pad)
                up = cv.to_image().resize((cw, cw), Image.NEAREST)
                board.paste(up, (x, y), up)
        out_p = preview_dir / f"skirk_v3_all_rows_{tag}.png"
        board.save(out_p)
        print("önizleme:", out_p)

    # Yakın çekim: Sit (Havada Uyuma) ve Doll (Yarık)
    z2 = 6
    cw2 = S * z2
    hl_rows = [rows[5], rows[9], rows[10]]
    hl = Image.new("RGBA", (lbl_w + COLS * (cw2 + pad) + pad, len(hl_rows) * (cw2 + pad) + pad), (26, 29, 40, 255))
    d2 = ImageDraw.Draw(hl)
    for r_i, (name, frames) in enumerate(hl_rows):
        y = pad + r_i * (cw2 + pad)
        d2.text((10, y + cw2 // 2 - 6), name, fill=(226, 232, 240, 255))
        for c_i, cv in enumerate(frames):
            x = lbl_w + c_i * (cw2 + pad)
            up = cv.to_image().resize((cw2, cw2), Image.NEAREST)
            hl.paste(up, (x, y), up)
    hl.save(preview_dir / "skirk_v3_sleep_and_rift.png")


def main():
    rows = build_all_rows()
    export_sheet(rows, OUT_DIR)
    if "--preview" in sys.argv:
        idx = sys.argv.index("--preview")
        export_preview(rows, Path(sys.argv[idx + 1]))


if __name__ == "__main__":
    main()
