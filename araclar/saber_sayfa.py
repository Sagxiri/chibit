"""Saber (v2 kış kürk pelerinli model) 14 satırlık kare sayfası üreticisi.

Satır sırası src/types.rs içindeki Anim ile aynıdır (1536x2912, 8 sütun, 14 satır,
hücre 192x208, ayak hizası y=203, mantıksal 32x32 tuval, ZOOM=6):
  0  Idle       (6)  - Mağrur şövalye bekleyişi, ahoge salınımı, mavi kurdele dalgası, zümrüt göz kırpma
  1  RunRight   (8)  - Kararlı 3/4 sağa yürüyüş, geriye süzülen ahoge ve mavi saç kurdelesi
  2  RunLeft    (8)  - Kararlı 3/4 sola yürüyüş (ayna)
  3  Wave       (4)  - Şövalye selamı, zırhlı eldiven kalkışı, ahoge kıpırtısı
  4  Jump       (5)  - Çevik sıçrama, kabaran kürk pelerin ve sağlam iniş
  5  Sit        (8)  - 0-2 kürk eteği yayarak oturma, 3-7 gözler kapalı huzurlu dinlenme/uyku
  6  Talk       (6)  - Vakurlu konuşma el hareketleri ve canlı ahoge
  7  Play       (6)  - Sıcak çörek/ekmek atıştırma döngüsü (kısa yemek yeme)
  8  Think      (6)  - Çenede el, yana düşünceli bakış ve kıpırdayan ahoge
  9  Doll      (16)  - 9-10. satırlar: Tam yemek yeme animasyonu (çörek çıkarma, ısırma, şiş yanakla çiğneme, bitirme)
 11  Dash       (8)  - Excalibur altın kılıç hamlesi ve parlak altın ışık hilali
 12  ClimbRight (8)  - Excalibur Rüzgâr Girdabı (Invisible Air) uçuşu (sağa 3/4): kalkış 0-1, süzülüş 2-5, iniş 6-7
 13  ClimbLeft  (8)  - Excalibur Rüzgâr Girdabı uçuşu (sola 3/4 ayna)

Kullanım:
  python araclar/saber_sayfa.py [--preview <klasör>]
"""
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = ROOT / "karakter" / "saber"

W, H, FOOT, ZOOM = 192, 208, 203, 6
S = 32
TOP_OFF = FOOT - S * ZOOM  # 11
COLS, ROWS = 8, 14


def hx(code):
    code = code.lstrip("#")
    return (int(code[0:2], 16), int(code[2:4], 16), int(code[4:6], 16), 255)


# Onaylı Saber v2 renk paleti (Idle[0] birebir korunur + yemek/kılıç için 3 sıcak vurgu rengi)
PAL = {
    ".": (0, 0, 0, 0),
    # İpeksi altın-sarı saç
    "H": (255, 246, 174, 255),  # parlak tepe ışığı
    "Y": (246, 204, 76, 255),   # ana canlı Saber sarısı
    "y": (216, 160, 44, 255),   # sıcak bal-amber orta ton / üst yumuşak kenar
    "o": (162, 102, 28, 255),   # sıcak kestane-amber dış kontur
    "O": (118, 66, 20, 255),    # alt derin gölge
    # Yüz & parlak zümrüt gözler
    "S": (252, 224, 198, 255),  # temiz sıcak porselen ten
    "s": (224, 186, 158, 255),  # çene/boyun yumuşak gölge
    "P": (250, 192, 192, 255),  # çok hafif narin yanak tonu
    "E": (14, 44, 26, 255),     # göz üstü (koyu zümrüt-siyah kirpik)
    "G": (24, 194, 108, 255),   # göz altı (parlak canlı zümrüt yeşili)
    # Kraliyet mavisi pelerin, etek & saç kurdelesi
    "B": (88, 106, 188, 255),   # mavi ışık vurgusu
    "b": (54, 66, 138, 255),    # ana kraliyet mavisi
    "N": (30, 34, 80, 255),     # koyu lacivert gölge/kontur
    # Kabarık beyaz kürk & etek altı
    "W": (252, 248, 242, 255),  # sıcak beyaz kürk (parlak)
    "w": (208, 194, 188, 255),  # yumuşak kürk gölgesi
    "m": (146, 124, 120, 255),  # kürk sıcak dış konturu
    "c": (242, 210, 192, 255),  # iç etek sıcak krem-şeftali
    # Gümüş zırh, eldiven & şövalye botları
    "A": (176, 172, 180, 255),  # açık gümüş-gri zırh
    "a": (118, 110, 118, 255),  # orta çelik-gri
    "D": (62, 54, 62, 255),     # koyu metal/çizme gölgesi
    # Altın şerit & Excalibur parıltısı
    "g": (226, 176, 66, 255),   # etek/zırh altın şerit
    "d": (158, 106, 38, 255),   # koyu altın gölge
    # Yemek yeme, kılıç & Invisible Air rüzgâr uçuşu vurguları
    "k": hx("#fff2c2"),         # sıcak çörek içi (krem)
    "K": hx("#cc7628"),         # kızarmış iştah açıcı çörek kabuğu
    "r": hx("#7a3c12"),         # çörek dış konturu (beyaz kürk üstünde net okunur!)
    "M": hx("#c4545c"),         # şirin açık ağız (ısırırken)
    "L": hx("#fffce0"),         # Excalibur parlak altın ışık çekirdeği
    "e": hx("#168c4c"),         # koyu rüzgâr zümrüdü (ufak yeşil kesik konturu)
    "v": hx("#2ec878"),         # Invisible Air rüzgâr zümrüdü
    "V": hx("#b8ffda"),         # parlak rüzgâr beyaz-yeşil parıltı
}

# Onaylı Saber v2 temel duruş karesi (Idle[0]) — tek piksel değiştirilmeden korunur!
IDLE0_GRID = [
    ".........yHYYy..................",  # 00
    "........yY....y.................",  # 01
    "..........yYYYYYYy..............",  # 02
    "........oyYHHHHHHYy.yy..........",  # 03
    ".......oYHHHHHHHHYYoYYy.........",  # 04
    "......oYYHYYYYYYYYYyoHYo........",  # 05
    "......oYYYYYYYYYYYYyoYYo........",  # 06
    "......oYYYyYYyYYyYYYoNbN........",  # 07
    "......oYYyYYSYYSYYyYoNBbN.......",  # 08
    "......oYYyYSSYYSSYyYoNbBN.......",  # 09
    "......oYYySESSSSESyYoNb.N.......",  # 10
    ".......oYySGSSSSGSyYo.NbN.......",  # 11
    ".......oYYSPSSSSPSYYo.N.N.......",  # 12
    "........oYySSSSSSyYo............",  # 13
    ".........oYmwsSSswmYo...........",  # 14
    ".........mWWWbNNbWWWm...........",  # 15
    "........mWbbNbNbNbbbWm..........",  # 16
    ".......mNbbNbbNNbbNbbNm.........",  # 17
    "......aDbNbbNbAAbNbbNbDa........",  # 18
    "......aDWwWWwaAAawWWwWDa........",  # 19
    ".......DaWmWWgbbgWWmWaD.........",  # 20
    ".......aADdgNBBBBNgdDAa.........",  # 21
    ".......DAadNgBbbBgNdaAD.........",  # 22
    "......mDabNggBbbBggNbaDm........",  # 23
    ".....mWWNbbNgBbbBgNbbNWWm.......",  # 24
    "....mWWWWwWWgNbbNgWWwWWWWm......",  # 25
    "....mWWWWWcWWwwwwWWcWWWWWm......",  # 26
    ".....mmwwWWwccwwccwWWwwmm.......",  # 27
    "...........mDa..aDm.............",  # 28
    "...........DAa..aAD.............",  # 29
    "...........DAa..aAD.............",  # 30
    "...........DDa..aDD.............",  # 31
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

    def sparkle(self, cx, cy, core="L", edge="H"):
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


def set_ahoge(c, mode="normal", dx=0, dy=0):
    """Ön yüzdeki ahoge kıvrımını canlı biçimde hareket ettirir."""
    for y in range(0, 2):
        for x in range(7, 18):
            c.clear(x + dx, y + dy)
    if mode == "normal":
        c.blit(["..yHYYy..", ".yY....y."], 7 + dx, 0 + dy)
    elif mode == "perk":
        c.blit(["...yHYY..", "..yY...y."], 7 + dx, 0 + dy)
    elif mode == "wag_r":
        c.blit(["....yHYYy", "....y..Yy"], 7 + dx, 0 + dy)
    elif mode == "wag_l":
        c.blit([".yHYYy...", "yY....y.."], 7 + dx, 0 + dy)
    elif mode == "droop":
        c.blit([".........", ".yHYYy.y."], 7 + dx, 0 + dy)


def set_ribbon_sway(c, dx=0):
    """Sağdaki mavi saç kurdelesi uçlarını (y=10..12) hafifçe dalgalandırır."""
    if dx == 0:
        return
    for y in range(10, 13):
        for x in range(21, 27):
            c.clear(x, y)
    if dx > 0:
        c.blit(["Nb.N", ".NbN", "..NN"], 21, 10)
    else:
        c.blit(["NbN.", "NbN.", "N.N."], 21, 10)


def set_eyes(c, mode="open", dx=0, dy=0):
    """Ön yüz Saber gözleri (IDLE0'daki gerçek konum: x=11 ve x=16, y=10..11)."""
    lx, rx, ey = 11 + dx, 16 + dx, 10 + dy
    if mode == "open":
        c.put(lx, ey, "E")
        c.put(lx, ey + 1, "G")
        c.put(rx, ey, "E")
        c.put(rx, ey + 1, "G")
    elif mode == "blink":
        c.put(lx, ey, "S")
        c.put(rx, ey, "S")
        c.put(lx, ey + 1, "E")
        c.put(rx, ey + 1, "E")
    elif mode == "happy":
        # Mutlu kapalı kavisli yemek/keyif gözleri (^-^)
        c.put(lx, ey, "E")
        c.put(lx, ey + 1, "S")
        c.put(lx + 1, ey, "S")
        c.put(lx - 1, ey + 1, "E")
        c.put(rx, ey, "E")
        c.put(rx, ey + 1, "S")
        c.put(rx + 1, ey + 1, "E")
    elif mode == "sleep":
        c.put(lx, ey, "S")
        c.put(rx, ey, "S")
        c.put(lx, ey + 1, "E")
        c.put(lx + 1, ey + 1, "E")
        c.put(rx, ey + 1, "E")
        c.put(rx - 1, ey + 1, "E")
    elif mode == "right":
        c.put(lx, ey, "S")
        c.put(lx, ey + 1, "S")
        c.put(rx, ey, "S")
        c.put(rx, ey + 1, "S")
        c.put(lx + 1, ey, "E")
        c.put(lx + 1, ey + 1, "G")
        c.put(rx + 1, ey, "E")
        c.put(rx + 1, ey + 1, "G")
    elif mode == "left":
        c.put(lx, ey, "S")
        c.put(lx, ey + 1, "S")
        c.put(rx, ey, "S")
        c.put(rx, ey + 1, "S")
        c.put(lx - 1, ey, "E")
        c.put(lx - 1, ey + 1, "G")
        c.put(rx - 1, ey, "E")
        c.put(rx - 1, ey + 1, "G")


# ---------------------------------------------------------------------------
# 3/4 SAĞA DÖNÜK SABER v2 BAŞI (RunRight, Dash, ClimbRight)
# Topuz ve mavi kurdele arkada (solda), parlak zümrüt gözler & ahoge sağa bakar!
# ---------------------------------------------------------------------------
HEAD_R = [
    ".........yHYYy..................",  # 00: açık kıvrımlı geriye süzülen altın ahoge
    "........yY....y.................",  # 01: solda açık ince uç, ortada kök
    "..........yYYYYYYy..............",  # 02: tepe
    "......yy.yYHHHHHHYo.............",  # 03: arkada yuvarlak altın topuz + kubbe
    ".....yYYoYYHHHHHHYYo............",  # 04
    ".....oYHoYYYYYYYYYYo............",  # 05
    ".....oYYoYYYYYYYYYYo............",  # 06
    "....NbNoYYYYyYYyYYYo............",  # 07: arkada mavi fiyonk + temiz kakül
    "...NbBN.oYYyYYSYYSYo............",  # 08: kurdele + alın
    "..Nb.N..oYYyYSSYYSSo............",  # 09
    "..N..N..oYYySESSSESo............",  # 10: 3/4 zümrüt gözler (x=13 ve x=17)
    "........oYyYSGSSSGSy............",  # 11: parlak zümrüt iris!
    ".........oYYSPSSSPSy............",  # 12: narin yanak
    "..........oYySSSSSy.............",  # 13: temiz ince çene
]


def draw_head_r(c, ox=0, oy=0, ahoge_shift=0):
    c.blit(HEAD_R, ox, oy)
    if ahoge_shift != 0:
        for y in (0, 1):
            for x in range(7, 19):
                c.clear(x + ox, y + oy)
        c.blit(["..yHYYy..", ".yY....y."], 7 + ox + ahoge_shift, oy)


# ---------------------------------------------------------------------------
# SATIR 0: Idle (6 kare) — Onaylı Saber v2 mağrur duruşu
# ---------------------------------------------------------------------------
def build_idle():
    frames = []
    # 0: Birebir onaylı IDLE0
    frames.append(IDLE0.copy())

    # 1: Hafif ahoge kıpırtısı & kurdele salınımı
    f1 = IDLE0.copy()
    set_ahoge(f1, "perk")
    set_ribbon_sway(f1, 1)
    frames.append(f1)

    # 2: Sakin nefes + hafif kurdele dönüşü
    f2 = IDLE0.copy()
    set_ahoge(f2, "perk")
    frames.append(f2)

    # 3: Zümrüt göz kırpma
    f3 = IDLE0.copy()
    set_eyes(f3, "blink")
    frames.append(f3)

    # 4: Gözler açılır, ahoge sola nazikçe sallanır
    f4 = IDLE0.copy()
    set_ahoge(f4, "wag_l")
    set_ribbon_sway(f4, -1)
    frames.append(f4)

    # 5: Duruşa yumuşak dönüş
    frames.append(IDLE0.copy())
    return frames


# ---------------------------------------------------------------------------
# SATIR 1 & 2: RunRight (8 kare) & RunLeft (8 kare)
# ---------------------------------------------------------------------------
def build_run_right():
    frames = []
    # (bob, stride, ribbon_shift)
    phases = [
        (0,  3, -1),
        (1,  2,  0),
        (0,  0,  0),
        (-1, -2, 1),
        (0, -3,  0),
        (1, -2, -1),
        (0,  0,  0),
        (-1, 2,  1),
    ]
    for bob, st, rs in phases:
        c = Canvas()
        # Kürk yakalı kraliyet mavisi kış pelerini + zırh + kabarık beyaz kürk etek (3/4 sağa)
        body = [
            "......mWWWbNNbWWWm......",  # 14
            ".....mWbbNbNbNbbbWm.....",  # 15
            "....mNbbNbbNNbbNbbNm....",  # 16
            "....aDbNbbNAAbNbbNDa....",  # 17
            "....aDWwWWwAAwWWwWDa....",  # 18
            ".....DaWmWgbbgWmWaD.....",  # 19
            ".....aADdgBBBBgdDAa.....",  # 20
            ".....DAadgBbbBgdaAD.....",  # 21
            "....mDabNgBbbBgNbaDm....",  # 22
            "...mWWNbbgBbbBgbbNWWm...",  # 23
            "..mWWWWwWgNbbNgWwWWWWm..",  # 24
            "..mWWWWWcWwwwwWcWWWWWm..",  # 25
            "...mmwwWWwccccwWWwwmm...",  # 26
        ]
        c.blit(body, 3, 15 + bob)

        # Şövalye çizmeleri (y=28..31)
        if st >= 2:
            c.blit(["DAa", "DAa", "DDa"], 17, 29)
            c.blit(["aAD", "aAD", "aDD"], 10, 29)
        elif st <= -2:
            c.blit(["DAa", "DAa", "DDa"], 16, 29)
            c.blit(["aAD", "aAD", "aDD"], 12, 29)
        else:
            c.blit(["DAa", "DAa", "DDa"], 14, 29)
            c.blit(["aAD", "aDD"], 11, 28)

        # 3/4 sağa dönük onaylı Saber v2 başı
        draw_head_r(c, ox=1, oy=1 + bob, ahoge_shift=rs)
        frames.append(c)
    return frames


def build_run_left(run_right):
    return [f.hflip() for f in run_right]


# ---------------------------------------------------------------------------
# SATIR 3: Wave (4 kare) — Mağrur şövalye selamı
# ---------------------------------------------------------------------------
def build_wave():
    frames = []
    for i in range(4):
        c = IDLE0.copy()
        # Sağ zırhlı eldiven yukarı kalkıp zarifçe selam verir (x=21..26)
        if i == 0:
            set_ahoge(c, "perk")
            c.blit(["..AA", ".AaD", "Da.."], 22, 16)
        elif i == 1:
            set_ahoge(c, "wag_r")
            c.blit(["..AA", ".aAD", "aD..", "D..."], 22, 13)
            c.sparkle(26, 11, "L", "H")
        elif i == 2:
            set_ahoge(c, "perk")
            c.blit(["...AA", "..aAD", ".aD..", "D...."], 22, 12)
            set_ribbon_sway(c, 1)
        else:
            set_ahoge(c, "normal")
            c.blit([".AA", "aAD", "D.."], 22, 15)
        frames.append(c)
    return frames


# ---------------------------------------------------------------------------
# SATIR 4: Jump (5 kare) — Çevik şövalye zıplaması
# ---------------------------------------------------------------------------
def build_jump():
    frames = []
    # 0: Çömelme (y=31 zemin)
    f0 = Canvas()
    f0.blit_canvas(IDLE0, 0, 27, dx=0, dy=2)
    f0.blit(["..DAa..aAD..", "..DDa..aDD.."], 9, 30)
    set_ahoge(f0, "droop", dy=2)
    frames.append(f0)

    # 1: Çevik yükseliş (dy=-2, kürk pelerin ve kurdele uçuşur)
    f1 = Canvas()
    f1.blit_canvas(IDLE0, 0, 28, dx=0, dy=-2)
    f1.blit(["..DAa..aAD..", "..DDa..aDD.."], 9, 26)
    set_ahoge(f1, "perk", dy=-2)
    frames.append(f1)

    # 2: Zirve (dy=-3, dizler toplu, şövalye altın parıltısı)
    f2 = Canvas()
    f2.blit_canvas(IDLE0, 0, 28, dx=0, dy=-3)
    f2.blit(["..DAa....aAD..", "..DDa....aDD.."], 8, 25)
    f2.sparkle(26, 16, "L", "H")
    frames.append(f2)

    # 3: Kontrollü iniş (dy=-1)
    f3 = Canvas()
    f3.blit_canvas(IDLE0, 0, 29, dx=0, dy=-1)
    f3.blit(["..DDa..aDD.."], 9, 29)
    frames.append(f3)

    # 4: Sağlam iniş (y=31)
    f4 = IDLE0.copy()
    set_ahoge(f4, "wag_l")
    frames.append(f4)
    return frames


# ---------------------------------------------------------------------------
# SATIR 5: Sit (8 kare) — Kürk etekleri yayarak oturma ve huzurlu uyuma
# 0-2: oturma geçişi | 3-7: gözleri kapalı huzurlu uyku döngüsü
# ---------------------------------------------------------------------------
def build_sit():
    frames = []
    # 0: Hafif diz kırma
    f0 = Canvas()
    f0.blit_canvas(IDLE0, 0, 28, dx=0, dy=1)
    f0.blit(["..DAa..aAD..", "..DDa..aDD.."], 9, 30)
    frames.append(f0)

    # 1: Alçalma (dy=3)
    f1 = Canvas()
    f1.blit_canvas(IDLE0, 0, 27, dx=0, dy=3)
    f1.blit(["..mWWWWWcWWwwwwWWcWWWWWm.."], 2, 29)
    f1.blit(["...mmwwWWwccwwccwWWwwmm..."], 2, 30)
    f1.blit([".....DDa..........aDD....."], 2, 31)
    set_eyes(f1, "blink", dy=3)
    frames.append(f1)

    # 2: Yere düzgünce oturmuş (dy=4, kürk etek y=31'de yumuşakça yayılır)
    f2 = _draw_saber_sit(dy=4, breath=0, eyes="sleep", ahoge="droop", z_phase=0)
    frames.append(f2)

    # 3-7: 5 karelik huzurlu uyuma döngüsü (gözler kapalı, sakin nefes, sarkan ahoge)
    for idx, (br, ah) in enumerate([
        (0, "droop"),
        (1, "droop"),
        (1, "droop"),
        (0, "droop"),
        (0, "droop"),
    ]):
        frames.append(_draw_saber_sit(dy=4, breath=br, eyes="sleep", ahoge=ah, z_phase=idx + 1))
    return frames


def _draw_saber_sit(dy, breath, eyes, ahoge, z_phase):
    c = Canvas()
    # Yere genişçe yayılan kabarık beyaz kürk etek (y=25..31)
    c.blit([
        "......mWWWbNNbWWWm......",  # 19
        ".....mWbbNbNbNbbbWm.....",  # 20
        "....mNbbNbbNNbbNbbNm....",  # 21
        "....aDbNbbNAAbNbbNDa....",  # 22
        "....aDWwWWwaawWWwWDa....",  # 23
        "...mDabNggBbbBggNbaDm...",  # 24
        "..mWWNbbNgBbbBgNbbNWWm..",  # 25
        ".mWWWWwWWgNbbNgWWwWWWWm.",  # 26
        ".mWWWWWcWWwwwwWWcWWWWWm.",  # 27
        "mWWWWWWcWWWwwWWWcWWWWWWm",  # 28
        "mWWWWWccWWWWWWWWccWWWWWm",  # 29
        ".mmwwWWwccwwwwccwWWwwmm.",  # 30
        "...DDa..mmmmmmmm..aDD...",  # 31
    ], 3, 19)
    # Baş (nefes fazına göre 0 veya +1px nazikçe iner)
    head_dy = dy + breath
    c.blit_canvas(IDLE0, 0, 15, dx=0, dy=head_dy)
    set_eyes(c, eyes, dy=head_dy)
    set_ahoge(c, ahoge, dy=head_dy)
    # Yumuşak küçük uyku parıltısı (3-7)
    if z_phase in (2, 3):
        c.put(24, 9 - (z_phase - 2), "H")
        c.put(25, 8 - (z_phase - 2), "Y")
    elif z_phase == 4:
        c.put(26, 6, "H")
    return c


# ---------------------------------------------------------------------------
# SATIR 6: Talk (6 kare) — Vakurlu konuşma
# ---------------------------------------------------------------------------
def build_talk():
    frames = []
    for i in range(6):
        c = IDLE0.copy()
        if i in (1, 2, 3):
            c.blit(["AA", "aD"], 22, 17 if i == 2 else 18)
            set_ahoge(c, "perk" if i == 2 else "normal")
        if i in (1, 3):
            # Konuşma ağzı (tam yüz ortası x=13..14, y=12)
            c.put(13, 12, "M")
            c.put(14, 12, "M")
        elif i == 4:
            set_eyes(c, "blink")
            set_ahoge(c, "wag_l")
        frames.append(c)
    return frames


# ---------------------------------------------------------------------------
# YEMEK YEME YARDIMCISI (saber_eat_ref.mp4: çörek/ekmek tutma, ısırma, çiğneme!)
# ---------------------------------------------------------------------------
def _draw_eating_frame(bun_state="hold", mouth="closed", eyes="open",
                       puff=False, ahoge="normal", hand_dy=0, sparkle=False):
    """saber_eat_ref.mp4 referansına göre Saber'ın yemek yeme karesini çizer.
    bun_state: 'none' | 'low' | 'hold' | 'bite' | 'half' | 'small' | 'wipe'
    mouth:     'closed' | 'open' | 'chew1' | 'chew2' | 'smile'
    """
    c = IDLE0.copy()
    set_ahoge(c, ahoge)
    set_eyes(c, eyes)

    # Çiğnerken hafifçe şişen tatlı yanaklar (yüz x=10..17, gözler x=11 & x=16!)
    if puff:
        c.put(10, 12, "P")
        c.put(11, 12, "P")
        c.put(16, 12, "P")
        c.put(17, 12, "P")

    # Ağız ifadeleri (tam yüz ortası x=13..14, y=12..13)
    if mouth == "open":
        c.put(13, 12, "M")
        c.put(14, 12, "M")
        c.put(13, 13, "s")
    elif mouth == "chew1":
        c.put(13, 12, "s")
        c.put(14, 12, "s")
    elif mouth == "chew2":
        c.put(13, 13, "s")
        c.put(14, 13, "s")
    elif mouth == "smile":
        c.put(13, 12, "M")
        c.put(14, 12, "M")

    # Kızarmış net konturlu sıcak çörek/ekmek (beyaz kürk üstünde jilet gibi okunur!)
    if bun_state == "low":
        c.blit([
            ".rrr.",
            "rKKKr",
            "rKkkK",
            ".rAr.",
            "..aD.",
        ], 14, 16 + hand_dy)
    elif bun_state == "hold":
        # Çöreği tam ağzının önünde tutuyor (video 00:00-00:04 & 00:11!)
        c.blit([
            ".rrr.",
            "rKKKr",
            "rkkkK",
            ".rAr.",
            "..aD.",
        ], 12, 13 + hand_dy)
    elif bun_state == "bite":
        # Çöreği ağzına götürüp ISIRIYOR! (video 00:05.0 & 00:13.0!)
        c.blit([
            ".rrr.",
            "rKkkK",
            ".rAr.",
            "..aD.",
        ], 12, 12 + hand_dy)
    elif bun_state == "half":
        # Yarım ısırılmış çörek elinde, Saber mutlu mutlu çiğniyor! (video 00:06.0)
        c.blit([
            "r.r.r",
            "rKkkK",
            ".rAr.",
            "..aD.",
        ], 14, 15 + hand_dy)
    elif bun_state == "small":
        # Son lokma kalmış çörek (video 00:13.5)
        c.blit([
            ".rr.",
            "rkkK",
            ".AA.",
            "..aD",
        ], 13, 14 + hand_dy)
    elif bun_state == "wipe":
        # Ağzını zarifçe siliyor
        c.blit(["AA", "aD"], 15, 13)

    if sparkle:
        c.sparkle(25, 7, "L", "H")
    return c


# ---------------------------------------------------------------------------
# SATIR 7: Play (6 kare) — Kısa atıştırma döngüsü (masaüstünde sık sık yer!)
# ---------------------------------------------------------------------------
def build_play():
    return [
        # 0: Çöreği kaldırıp ağzını açar
        _draw_eating_frame("hold", mouth="open", eyes="open", ahoge="perk"),
        # 1: Büyük tatlı bir ısırık!
        _draw_eating_frame("bite", mouth="open", eyes="blink", ahoge="wag_r"),
        # 2: Şiş yanaklarla mutlu çiğneme 1 (^-^)
        _draw_eating_frame("half", mouth="chew1", eyes="happy", puff=True, ahoge="wag_l", sparkle=True),
        # 3: Şiş yanaklarla mutlu çiğneme 2 (^-^)
        _draw_eating_frame("half", mouth="chew2", eyes="happy", puff=True, ahoge="wag_r"),
        # 4: Çiğneme 3 — gözler parlayarak açılır
        _draw_eating_frame("half", mouth="chew1", eyes="open", puff=True, ahoge="perk"),
        # 5: Çöreği tekrar kaldırmaya hazır
        _draw_eating_frame("hold", mouth="closed", eyes="open", ahoge="normal"),
    ]


# ---------------------------------------------------------------------------
# SATIR 8: Think (6 kare) — Düşünceli şövalye
# ---------------------------------------------------------------------------
def build_think():
    frames = []
    for i in range(6):
        c = IDLE0.copy()
        if i in (1, 2, 3, 4):
            set_eyes(c, "right" if i in (1, 2) else "left")
            c.blit(["AA", "aD"], 17, 13)
            set_ahoge(c, "wag_l" if i in (1, 3) else "perk")
        if i in (2, 3):
            c.sparkle(25, 6, "L", "H")
        frames.append(c)
    return frames


# ---------------------------------------------------------------------------
# SATIR 9-10: Doll (16 kare) — TAM YEMEK YEME ANİMASYONU (saber_eat_ref.mp4)
#   0-4 : Çöreği çıkarır, ağzına yaklaştırır, ilk lokmayı ısırır
#   5-12: 8 karelik kusursuz çiğneme & ikinci lokma yeme döngüsü
#  13-15: Son lokmayı yutar, ağzını siler, mağrur duruşuna döner
# ---------------------------------------------------------------------------
def build_doll():
    return [
        # 0-4: Açılış — çöreği çıkarıp ilk lokmayı alma
        _draw_eating_frame("low",   mouth="closed", eyes="open",  ahoge="normal", hand_dy=1),
        _draw_eating_frame("low",   mouth="closed", eyes="open",  ahoge="perk",   hand_dy=0),
        _draw_eating_frame("hold",  mouth="closed", eyes="open",  ahoge="perk"),
        _draw_eating_frame("hold",  mouth="open",   eyes="open",  ahoge="wag_r"),
        _draw_eating_frame("bite",  mouth="open",   eyes="blink", ahoge="wag_r"),

        # 5-12: 8 karelik kusursuz çiğneme & ısırma döngüsü!
        _draw_eating_frame("half",  mouth="chew1",  eyes="happy", puff=True, ahoge="wag_l", sparkle=True),
        _draw_eating_frame("half",  mouth="chew2",  eyes="happy", puff=True, ahoge="wag_r"),
        _draw_eating_frame("half",  mouth="chew1",  eyes="happy", puff=True, ahoge="wag_l"),
        _draw_eating_frame("hold",  mouth="closed", eyes="open",  ahoge="perk"),
        _draw_eating_frame("hold",  mouth="open",   eyes="open",  ahoge="wag_r"),
        _draw_eating_frame("bite",  mouth="open",   eyes="blink", ahoge="wag_r"),
        _draw_eating_frame("small", mouth="chew1",  eyes="happy", puff=True, ahoge="wag_l", sparkle=True),
        _draw_eating_frame("small", mouth="chew2",  eyes="happy", puff=True, ahoge="wag_r"),

        # 13-15: Kapanış — bitiriş, ağız silme ve mağrur duruşa dönüş
        _draw_eating_frame("none",  mouth="smile",  eyes="happy", puff=False, ahoge="perk", sparkle=True),
        _draw_eating_frame("wipe",  mouth="closed", eyes="open",  puff=False, ahoge="normal"),
        IDLE0.copy(),
    ]


# ---------------------------------------------------------------------------
# SATIR 11: Dash (8 kare) — İki Elle Yukarıdan Aşağıya Kılıç Savurma + Yeşil Rüzgâr Kesiği
# Tam boy (Idle ile aynı oran), 0-1 iki elle kavrayıp baş üstüne kaldırma,
# 2-3 bir adım öne atıp yukarıdan aşağıya savurma + ufak yeşil rüzgâr kesiği,
# 4-5 kesiğin ileri süzülüp dağılması, 6-7 mağrur duruşa dönüş.
# ---------------------------------------------------------------------------
def _saber_dash_body(c, ox, oy, stance="stand"):
    """Idle ile aynı tam boyda 3/4 sağa dönük Saber gövdesi (etek-bot kopukluğu yok!)."""
    body_y = 14 + oy
    c.blit([
        "......mWWWbNNbWWWm......",  # +0 (y=15)
        ".....mWbbNbNbNbbbWm.....",  # +1
        "....mNbbNbbNNbbNbbNm....",  # +2
        "....aDbNbbNAAbNbbNDa....",  # +3
        "....aDWwWWwAAwWWwWDa....",  # +4
        ".....DaWmWgbbgWmWaD.....",  # +5
        ".....aADdgBBBBgdDAa.....",  # +6
        ".....DAadgBbbBgdaAD.....",  # +7
        "....mDabNgBbbBgNbaDm....",  # +8
        "...mWWNbbgBbbBgbbNWWm...",  # +9
        "..mWWWWwWgNbbNgWwWWWWm..",  # +10
        "..mWWWWWcWwwwwWcWWWWWm..",  # +11
        "...mmwwWWwccccwWWwwmm...",  # +12 (y=27)
    ], 1 + ox, body_y)

    # Ayaklar y=28..31 (adım atarken bacaklar belirgin açılır!)
    if stance == "step_prep":
        # Arka ayak sabit, ön ayak öne adım için hafif kalkar
        c.blit(["mDa", "DAa", "DAa", "DDa"], 8 + ox, 28)
        c.blit(["aDm", "aAD", "aDD"], 15 + ox, 28)
    elif stance == "lunge":
        # Kararlı bir adım öne! (arka ayak solda, ön ayak belirgin ileride)
        c.blit(["mDa", "DAa", "DAa", "DDa"], 7 + ox, 28)
        c.blit(["aDm", "aAD", "aAD", "aDD"], 16 + ox, 28)
    else:
        c.blit(["mDa", "DAa", "DAa", "DDa"], 9 + ox, 28)
        c.blit(["aDm", "aAD", "aAD", "aDD"], 14 + ox, 28)

    draw_head_r(c, ox=ox, oy=oy, ahoge_shift=-1 if stance == "lunge" else 0)


def build_dash():
    frames = []

    # 0: Kılıcı önünde İKİ ELİYLE kavrar, hazırlık duruşu (yüz tamamen açık!)
    f0 = Canvas()
    _saber_dash_body(f0, ox=0, oy=1, stance="stand")
    # İki zırhlı kol omuzdan öne uzanıp kabzada birleşir (x=17..21, y=17..20)
    f0.blit(["..AA", "aAAa", "DaD."], 17, 17)
    f0.put(20, 18, "b")
    f0.put(21, 17, "g")
    # İleri-yukarı eğimli Excalibur + ucunda yeşil rüzgâr kıvılcımı
    f0.line(21, 16, 27, 10, "d")
    f0.line(21, 15, 26, 10, "g")
    f0.line(22, 15, 26, 11, "L")
    f0.put(27, 9, "V")
    f0.put(28, 10, "v")
    frames.append(f0)

    # 1: İKİ ELİYLE kılıcı BAŞ ÜSTÜNE/ÖNÜNE YÜKSELTİR + ön ayak adım için kalkar!
    # Kollar yüzün SAĞINDAN omuzdan yukarı çıkar (yüz ve gözler tertemiz kalır!)
    f1 = Canvas()
    _saber_dash_body(f1, ox=0, oy=1, stance="step_prep")
    f1.blit([
        "..AA",   # y=10 (iki zırhlı el kabzada!)
        ".aAA",   # y=11
        ".DaA",   # y=12 (ön ve arka kol omuza kesintisiz bağlanır)
        "DaD.",   # y=13
        "D...",   # y=14
    ], 19, 10)
    f1.put(21, 10, "b")
    f1.put(22, 9, "g")
    # Yukarı-hafif geri dikilen uzun Excalibur + ince yeşil rüzgâr sarmalı
    f1.line(22, 8, 25, 1, "d")
    f1.line(21, 8, 24, 1, "g")
    f1.line(22, 7, 24, 2, "L")
    f1.put(20, 5, "v")
    f1.put(25, 4, "V")
    f1.put(26, 3, "v")
    frames.append(f1)

    # 2: BİR ADIM ÖNE ATAR (ox=+2, geniş hamle!) ve kılıcı yukarıdan hızla indirir!
    f2 = Canvas()
    _saber_dash_body(f2, ox=2, oy=1, stance="lunge")
    f2.blit([
        "..AA",   # y=13
        ".aAA",   # y=14
        "DaD.",   # y=15
    ], 19, 13)
    f2.put(22, 13, "b")
    f2.put(23, 13, "g")
    f2.line(23, 12, 29, 9, "d")
    f2.line(23, 11, 29, 8, "g")
    f2.line(24, 11, 28, 9, "L")
    # Yukarıdan kılıca inen pürüzsüz yeşil rüzgâr akımı izi
    f2.blit([
        "ev.....",  # y=3
        ".eVv...",  # 4
        "...eVv.",  # 5
        ".....eV",  # 6
        "......v",  # 7
    ], 22, 3)
    frames.append(f2)

    # 3: ZİRVE! Öne ağırlık verip (oy=2) iki elle yukarıdan AŞAĞIYA savurur -> UFAK YEŞİL RÜZGÂR KESİĞİ!
    f3 = Canvas()
    _saber_dash_body(f3, ox=3, oy=2, stance="lunge")
    f3.blit([
        "Da..",   # y=18
        ".aAA",   # y=19 (iki zırhlı el aşağı vurmuş kabzada!)
        "..AA",   # y=20
    ], 18, 18)
    f3.put(21, 20, "b")
    f3.put(22, 21, "g")
    f3.line(22, 22, 27, 27, "d")
    f3.line(22, 21, 27, 26, "g")
    f3.line(23, 21, 26, 25, "L")
    # UFAK, KESKİN YEŞİL RÜZGÂR KESİĞİ (x=23..30, y=10..21)
    wind_cut = [
        "..ev....",  # y=10
        "...eVv..",  # 11
        "....eVv.",  # 12
        ".....eVv",  # 13
        ".....evV",  # 14
        "......vV",  # 15
        "......vV",  # 16
        ".....evV",  # 17
        ".....eVv",  # 18
        "....eVv.",  # 19
        "...eVv..",  # 20
        "..ev....",  # 21
    ]
    f3.blit(wind_cut, 23, 10)
    f3.put(29, 15, "L")
    frames.append(f3)

    # 4: Ufak yeşil rüzgâr kesiği kılıcın önünden ileri süzülür, Saber hamleyi tutar
    f4 = Canvas()
    _saber_dash_body(f4, ox=3, oy=1, stance="lunge")
    f4.blit(["Da..", ".aAA", "..AA"], 18, 18)
    f4.put(21, 20, "b")
    f4.line(22, 21, 27, 26, "d")
    f4.line(22, 20, 27, 25, "g")
    f4.line(23, 20, 26, 24, "L")
    wind_travel = [
        "..ev...",  # y=12
        "...eVv.",  # 13
        "....vV.",  # 14
        "....vVe",  # 15
        "....vVe",  # 16
        "....vV.",  # 17
        "...eVv.",  # 18
        "..ev...",  # 19
    ]
    f4.blit(wind_travel, 25, 12)
    f4.put(25, 15, "V")
    f4.put(26, 17, "v")
    frames.append(f4)

    # 5: Yeşil rüzgâr kesiği ince akımlara dağılır, Saber doğrulmaya başlar
    f5 = Canvas()
    _saber_dash_body(f5, ox=2, oy=1, stance="stand")
    f5.blit(["AA", "aD"], 19, 19)
    f5.line(21, 20, 26, 25, "d")
    f5.line(21, 19, 26, 24, "g")
    f5.put(28, 13, "v")
    f5.put(29, 15, "V")
    f5.put(30, 16, "e")
    f5.put(28, 18, "v")
    frames.append(f5)

    # 6: Kılıcı indirip duruşa geri adım atar
    f6 = IDLE0.copy()
    f6.line(22, 20, 27, 25, "d")
    f6.line(22, 19, 26, 24, "g")
    f6.put(28, 16, "V")
    f6.put(29, 17, "v")
    frames.append(f6)

    # 7: Dingin temel duruşa dönüş
    frames.append(IDLE0.copy())
    return frames


# ---------------------------------------------------------------------------
# SATIR 12 & 13: ClimbRight & ClimbLeft (8'er kare)
# Saber'a özgün Excalibur + Invisible Air (Rüzgâr Kralı Girdabı) Uçuşu!
#   0-1: Excalibur'u çekip ayak altında zümrüt-altın rüzgâr girdabıyla havalanma
#   2-5: 4 karelik pürüzsüz rüzgâr girdabı süzülüş döngüsü (parlayan Excalibur + dönen rüzgâr akımları)
#   6-7: Kontrollü alçalış ve şövalye inişi
# ---------------------------------------------------------------------------
def build_climb_right():
    frames = []
    # (bob, stage, vortex_phase)
    # stage: 'prep' | 'launch' | 'fly' | 'land_hi' | 'land'
    specs = [
        (0,  "prep",    0),  # 0: hazırlık — Excalibur parlar, rüzgâr halkası oluşur
        (-2, "launch",  1),  # 1: havalanma — zümrüt-altın girdap patlar
        (-3, "fly",     0),  # 2: uçuş döngüsü 1
        (-4, "fly",     1),  # 3: uçuş döngüsü 2 (zirve)
        (-3, "fly",     2),  # 4: uçuş döngüsü 3
        (-2, "fly",     3),  # 5: uçuş döngüsü 4
        (-1, "land_hi", 2),  # 6: kontrollü alçalış
        (0,  "land",    3),  # 7: sağlam şövalye inişi (y=31)
    ]

    for bob, stage, vp in specs:
        c = Canvas()

        # 1) Arka rüzgâr akımı (uçuş ve havalanmada soldan sağa sarmal rüzgâr şeritleri)
        if stage in ("launch", "fly"):
            wy = 22 + bob
            if vp % 2 == 0:
                c.line(1, wy + 2, 11, wy - 1, "v")
                c.line(2, wy + 1, 10, wy - 1, "V")
                c.line(3, wy + 5, 15, wy + 3, "g")
                c.line(4, wy + 4, 13, wy + 3, "L")
            else:
                c.line(1, wy + 3, 12, wy, "v")
                c.line(2, wy + 2, 11, wy, "V")
                c.line(3, wy + 6, 15, wy + 3, "g")
                c.line(4, wy + 5, 13, wy + 4, "v")

        # 2) Tam boy 13 satırlı kabarık kürklü kış gövdesi (etek-çizme kopukluğu SIFIR!)
        body_y = 15 + bob
        c.blit([
            "......mWWWbNNbWWWm......",  # +0
            ".....mWbbNbNbNbbbWm.....",  # +1
            "....mNbbNbbNNbbNbbNm....",  # +2
            "....aDbNbbNAAbNbbNDa....",  # +3
            "....aDWwWWwAAwWWwWDa....",  # +4
            ".....DaWmWgbbgWmWaD.....",  # +5
            ".....aADdgBBBBgdDAa.....",  # +6
            ".....DAadgBbbBgdaAD.....",  # +7
            "....mDabNgBbbBgNbaDm....",  # +8
            "...mWWNbbgBbbBgbbNWWm...",  # +9
            "..mWWWWwWgNbbNgWwWWWWm..",  # +10
            "..mWWWWWcWwwwwWcWWWWWm..",  # +11
            "...mmwwWWwccccwWWwwmm...",  # +12 (y=27+bob -> hemen altına botlar oturur!)
        ], 2, body_y)

        # 3) Eteğe tam bitişik şövalye çizmeleri (y=28+bob..31+bob!)
        if stage == "fly":
            c.blit(["DAa", "DDa"], 9, body_y + 13)
            c.blit(["aAD", "aDD"], 15, body_y + 12)
        elif stage in ("launch", "land_hi"):
            c.blit(["DAa", "DAa", "DDa"], 10, min(29, body_y + 13))
            c.blit(["aAD", "aAD", "aDD"], 15, min(29, body_y + 13))
        else:
            c.blit(["mDa", "DAa", "DAa", "DDa"], 10, 28)
            c.blit(["aDm", "aAD", "aAD", "aDD"], 15, 28)

        # 4) 3/4 sağa dönük onaylı Saber v2 başı (açık kıvrımlı ahoge)
        draw_head_r(c, ox=1, oy=1 + bob, ahoge_shift=-1 if stage in ("launch", "fly") else 0)

        # 5) Sağ elde açık ve koyu zeminde net okunan altın-zümrüt EXCALIBUR!
        if stage in ("launch", "fly"):
            c.put(20, 19 + bob, "N")
            c.put(21, 19 + bob, "g")
            c.put(20, 20 + bob, "b")
            # Koyu altın alt kenar + parlak altın/beyaz çekirdek + zümrüt rüzgâr sarmalı
            c.line(21, 19 + bob, 29, 12 + bob, "d")
            c.line(21, 18 + bob, 29, 11 + bob, "g")
            c.line(22, 17 + bob, 28, 11 + bob, "L")
            if vp in (0, 2):
                c.put(24, 14 + bob, "v")
                c.put(26, 13 + bob, "V")
                c.put(27, 15 + bob, "v")
                c.sparkle(29, 11 + bob, "L", "v")
            else:
                c.put(23, 15 + bob, "v")
                c.put(26, 12 + bob, "v")
                c.put(27, 14 + bob, "V")
                c.sparkle(29, 11 + bob, "L", "g")
        elif stage == "prep":
            c.put(20, 20, "N")
            c.put(21, 20, "g")
            c.line(21, 20, 28, 15, "d")
            c.line(21, 19, 28, 14, "g")
            c.line(22, 18, 27, 14, "L")
            c.sparkle(28, 14, "L", "v")
        elif stage == "land_hi":
            c.put(20, 19 + bob, "N")
            c.line(21, 20 + bob, 28, 23 + bob, "d")
            c.line(21, 19 + bob, 28, 22 + bob, "g")
            c.line(22, 19 + bob, 27, 21 + bob, "L")
        else:
            c.put(20, 20, "N")
            c.line(21, 21, 27, 26, "d")
            c.line(21, 20, 27, 25, "g")
            c.line(22, 20, 26, 24, "L")

        # 6) Ayak altında dönen zümrüt-altın Rüzgâr Kralı girdabı (y=28..31)
        if stage == "prep":
            c.blit(["..vVLLVv.."], 9, 30)
            c.blit([".gvvVVvvg."], 9, 31)
        elif stage == "launch":
            c.blit(["..vVLLVv.."], 9, 29)
            c.blit([".gvvVVvvg."], 9, 31)
        elif stage == "fly":
            ry = min(29, 29 + bob)
            if vp == 0:
                c.blit(["..vVLLVVv.."], 8, ry)
                c.blit(["...gvvVg..."], 8, min(31, ry + 2))
                c.put(5, ry - 2, "v")
                c.put(23, ry, "g")
            elif vp == 1:
                c.blit([".vVVLLVVv.."], 7, ry)
                c.blit(["..gvVVvg..."], 8, min(31, ry + 2))
                c.put(4, ry - 1, "v")
                c.put(24, ry - 1, "g")
            elif vp == 2:
                c.blit(["..vVLLVVv.."], 9, ry)
                c.blit(["..gVvvVg..."], 8, min(31, ry + 2))
                c.put(6, ry + 1, "g")
                c.put(22, ry - 2, "v")
            else:
                c.blit([".gVVLLVVg.."], 8, ry)
                c.blit(["...vVVv...."], 8, min(31, ry + 2))
                c.put(5, ry, "g")
                c.put(23, ry, "v")
        elif stage == "land_hi":
            c.blit(["..vVLLVv.."], 9, 31)
            c.put(6, 28, "v")
            c.put(23, 28, "g")
        else:
            c.put(7, 31, "v")
            c.put(8, 30, "V")
            c.put(22, 30, "g")
            c.put(23, 31, "v")

        frames.append(c)
    return frames


def build_climb_left(climb_right):
    return [f.hflip() for f in climb_right]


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
    climb_r = build_climb_right()
    climb_l = build_climb_left(climb_r)

    return [
        ("00 Idle", idle),
        ("01 RunRight", run_r),
        ("02 RunLeft", run_l),
        ("03 Wave", wave),
        ("04 Jump", jump),
        ("05 Sit (Uyuma)", sit),
        ("06 Talk", talk),
        ("07 Play (Atistirma)", play),
        ("08 Think", think),
        ("09 Doll (Yemek 1)", doll[:8]),
        ("10 Doll (Yemek 2)", doll[8:]),
        ("11 Dash (Excalibur)", dash),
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
        "id": "saber",
        "displayName": "Saber",
        "personality": "stern",
        "greeting": "Benim ustam sen misin?",
        "spritesheetPath": "spritesheet.png",
        "license": "unspecified",
        "rise": "glide",
        "trail": ["#f6d25c", "#3fb87a"],
        "show": "Yemek ye",
        "showing": "Yemek yiyor",
        "climb": True,
    }
    (out_dir / "pet.json").write_text(
        json.dumps(pet, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    print(f"Saber v2 kaydedildi: {sheet_path} ({sheet.size[0]}x{sheet.size[1]})")
    return sheet


def export_preview(rows, preview_dir):
    preview_dir.mkdir(parents=True, exist_ok=True)
    z = 4
    cw = S * z
    lbl_w = 145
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
        out_p = preview_dir / f"saber_v2_all_rows_{tag}.png"
        board.save(out_p)
        print("önizleme:", out_p)

    # Yakın çekim: Play (atıştırma) + Doll (tam yemek yeme)
    z2 = 6
    cw2 = S * z2
    hl_rows = [rows[7], rows[9], rows[10]]
    hl = Image.new("RGBA", (lbl_w + COLS * (cw2 + pad) + pad, len(hl_rows) * (cw2 + pad) + pad), (242, 244, 248, 255))
    d2 = ImageDraw.Draw(hl)
    for r_i, (name, frames) in enumerate(hl_rows):
        y = pad + r_i * (cw2 + pad)
        d2.text((10, y + cw2 // 2 - 6), name, fill=(32, 36, 50, 255))
        for c_i, cv in enumerate(frames):
            x = lbl_w + c_i * (cw2 + pad)
            up = cv.to_image().resize((cw2, cw2), Image.NEAREST)
            hl.paste(up, (x, y), up)
    hl.save(preview_dir / "saber_v2_eating_closeup.png")


def main():
    rows = build_all_rows()
    export_sheet(rows, OUT_DIR)
    if "--preview" in sys.argv:
        idx = sys.argv.index("--preview")
        export_preview(rows, Path(sys.argv[idx + 1]))


if __name__ == "__main__":
    main()
