"""Nilou V2 tam kare sayfası üreticisi (17 satır, 1536x3536).

Kullanıcının yüklediği 32x32 Nilou PNG'sine sadık Idle 0 karesi,
Chiori düzeyinde 20 renkli gölgelendirme, 3/4 ön-açılı sevimli chibi
koşu/hamle/zıplama, 16 karelik Hydro su-adımı tırmanışı (ClimbRight/ClimbLeft)
ve 24 karelik Akademiya solo dansını üretir.

Kullanım:
  python nilou_sayfa.py [çıktı_klasörü] [--preview <önizleme_klasörü>]
"""
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw

W, H, FOOT, ZOOM = 192, 208, 203, 6
GRID = 32
TOP_OFF = FOOT - GRID * ZOOM  # 11
ROWS = 17
SHEET_W = W * 8               # 1536
SHEET_H = H * ROWS            # 3536

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_OUT = ROOT / "karakter" / "nilou"

# 20 renkli Chiori-düzeyi zengin palet (kullanıcının PNG'sinden + derin gölge/vurgular)
PAL = {
    ".": (0, 0, 0, 0),
    "G": (246, 204, 104, 255),  # parlak altın (taç uçları, alın mücevheri)
    "g": (216, 162, 72, 255),   # sıcak altın (boynuz kenarı, bilezik, sandalet, etek şeridi)
    "d": (164, 112, 36, 255),   # derin altın gölge (3B kabartma)
    "N": (24, 42, 72, 255),     # koyu lacivert (boynuzlar, etek)
    "n": (48, 76, 122, 255),    # lacivert vurgu (boynuz kıvrımı, etek katmanı)
    "W": (246, 249, 252, 255),  # kırık beyaz (duvak, üstlük)
    "w": (198, 218, 236, 255),  # serin gümüş-mavi duvak gölgesi (açık ve koyu zeminde net!)
    "B": (150, 204, 232, 255),  # açık gök mavisi (duvak, kollar, orta kuşak)
    "b": (82, 142, 184, 255),   # orta gök mavisi (üstlük, etek ucu, kuşak gölgesi)
    "T": (18, 138, 150, 255),   # turkuaz (göz alt pikseli, kemer taşı)
    "E": (44, 22, 16, 255),     # koyu kahve (göz üst pikseli, kapalı göz)
    "R": (226, 70, 46, 255),    # parlak kızıl saç
    "r": (162, 36, 26, 255),    # koyu kızıl saç gölgesi / sırt motifi
    "v": (106, 22, 24, 255),    # derin kızıl saç gölgesi (perçem altı, boyun çevresi)
    "S": (253, 218, 188, 255),  # sıcak şeftali ten
    "s": (226, 174, 140, 255),  # sıcak ten gölgesi (boyun, arka bacak/kol)
    "P": (248, 162, 180, 255),  # yumuşak pembe yanak
    "H": (96, 224, 255, 255),   # parlak Hydro su ışıltısı
    "h": (222, 252, 255, 255),  # beyaz-camgöbeği parıltı çekirdeği
    "L": (38, 154, 212, 255),   # derin Hydro su mavisi (nilüfer / su kurdelesi)
}


def check_rows(rows, width, name):
    for i, r in enumerate(rows):
        if len(r) != width:
            raise ValueError(f"{name}[{i}] uzunluk {len(r)} != {width}: {r!r}")
    return rows


class Canvas32:
    """32x32 mantıksal piksel tuvali."""

    def __init__(self):
        self.g = [["."] * GRID for _ in range(GRID)]

    def put(self, x, y, ch):
        if ch != "." and 0 <= x < GRID and 0 <= y < GRID:
            self.g[y][x] = ch

    def blit(self, rows, ox=0, oy=0, flip=False):
        for dy, line in enumerate(rows):
            src = line[::-1] if flip else line
            for dx, ch in enumerate(src):
                if ch != ".":
                    self.put(ox + dx, oy + dy, ch)

    def hflip(self):
        c = Canvas32()
        for y in range(GRID):
            for x in range(GRID):
                c.g[y][GRID - 1 - x] = self.g[y][x]
        return c

    def sparkle(self, x, y, big=False):
        if big:
            self.put(x, y, "h")
            for dx, dy in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
                self.put(x + dx, y + dy, "H")
        else:
            # Kopuk 1px nokta yerine zarif 2px/L-parıltı yerine temiz parlak nokta-çifti
            self.put(x, y, "h")
            self.put(x, y + 1, "H")

    def ribbon(self, pts, color_cycle=("L", "H", "h", "H")):
        """Noktaları 4-bağlı akıcı bir Hydro su kurdelesine dönüştürür."""
        if not pts:
            return
        idx = 0
        for i in range(len(pts)):
            x0, y0 = pts[i]
            if i == 0:
                self.put(x0, y0, color_cycle[idx % len(color_cycle)])
                idx += 1
                continue
            px, py = pts[i - 1]
            steps = max(abs(x0 - px), abs(y0 - py), 1)
            prev = (px, py)
            for s in range(1, steps + 1):
                x = round(px + (x0 - px) * s / steps)
                y = round(py + (y0 - py) * s / steps)
                if x != prev[0] and y != prev[1]:
                    self.put(x, prev[1], "L")
                self.put(x, y, color_cycle[idx % len(color_cycle)])
                idx += 1
                prev = (x, y)

    def to_image(self):
        im = Image.new("RGBA", (GRID, GRID), (0, 0, 0, 0))
        px = im.load()
        for y in range(GRID):
            for x in range(GRID):
                ch = self.g[y][x]
                if ch != ".":
                    px[x, y] = PAL[ch]
        return im


# ---------------------------------------------------------------------------
# Ön görünüm parçaları (17 genişlik, merkez x=15 -> ox=7)
# Kullanıcının yüklediği Nilou PNG'sine sadık + Chiori-düzeyi 20 renk derinlik
# ---------------------------------------------------------------------------

HEAD_FRONT = check_rows([
    "....G...G...G....",  # y=1
    "....g..g.g..g....",  # y=2
    "...Nd.gWWWg.dN...",  # y=3
    "..NngWBBWBBWgnN..",  # y=4
    "..NngwRBbBRwgnN..",  # y=5
    "..dNNgGGRGGgNNd..",  # y=6
    "...gGRRRGRRRGg...",  # y=7
    "..wWRRRRSRRRRWw..",  # y=8
    ".WWWrSSSSSSSrWWW.",  # y=9
    "WWBvrSESSSESrvBWW",  # y=10
    "BBBrRSTSSSTSRrBBB",  # y=11
    ".BBrRPPSSSPPRrBB.",  # y=12
    ".WBwrvSSSSSvrwBW.",  # y=13
    ".WBBrvRrgrrvrBBW.",  # y=14 (len 17 check!)
], 17, "HEAD_FRONT")
# Daha simetrik y=14 (göz altı boyun hizası tam merkezde)
HEAD_FRONT[13] = ".WBBrvrRgRrvrBBW."

TORSO_FRONT = check_rows([
    "...vRRvSdSvRRv...",  # y=15 (çene altı sıcak gölge s + altın kolye d)
    "...rRRSgWgSRRr...",  # y=16
    "...rRRgWbWgRRr...",  # y=17
    "...rr.bbSbb.rr...",  # y=18
    "....r.SSsSS.r....",  # y=19
    "....r.sSgSs.r....",  # y=20
], 17, "TORSO_FRONT")

VEIL_LOWER = {
    "default": check_rows(["WWB...........BWW", "wB.............Bw"], 17, "VEIL_DEF"),
    "sway_r":  check_rows([".WWB...........Bw", "..wB............B"], 17, "VEIL_R"),
    "sway_l":  check_rows(["wB...........BWW.", "B............Bw.."], 17, "VEIL_L"),
    "wide":    check_rows(["WWB...........BWW", "wBB...........BBw"], 17, "VEIL_W"),
}

SKIRT_FRONT = check_rows([
    ".....NNgTgNN.....",  # y=21
    "....NngNdNgNn....",  # y=22
    "...NNgNBbBNgNN...",  # y=23
    "...NgNnBbBnNgN...",  # y=24
    "..bbNNNNBNNNNbb..",  # y=25
    "...wNdgNNNgdnw...",  # y=26
    "...wdgSNNNSgdw...",  # y=27
], 17, "SKIRT_FRONT")

SKIRT_FLARE = check_rows([
    "....NNNgTgNNN....",  # y=21
    "...NngNNdNNgnN...",  # y=22
    "..NNgNnBbBnNgNN..",  # y=23
    ".bNgNNNBbBNNNgNb.",  # y=24
    "wbbNNnNNBNNnNNbbw",  # y=25
    ".wNNdggNNNgddNNw.",  # y=26
    "..wdg.SNNNS.gdw..",  # y=27
], 17, "SKIRT_FLARE")

LEGS_FRONT = {
    "stand":  check_rows(["......s...s......", "......d...d......", ".....gS...Sg.....", "....dSg...gSd...."], 17, "LEGS_STAND"),
    "tiptoe": check_rows(["......s...s......", "......d...d......", "......S...S......", ".....gS...Sg....."], 17, "LEGS_TIPTOE"),
    "step_r": check_rows(["......s...s......", ".....d.....d.....", "....gS.....Sg....", "....dg.....gSd..."], 17, "LEGS_STEPR"),
    "step_l": check_rows(["......s...s......", ".....d.....d.....", "....gS.....Sg....", "...dSg.....gd...."], 17, "LEGS_STEPL"),
    "wide":   check_rows([".....s.....s.....", ".....d.....d.....", "....gS.....Sg....", "...dSg.....gSd..."], 17, "LEGS_WIDE"),
}


def draw_eyes(c, expr="open", ox=7, oy=1):
    """Ön yüz ifadesi: gözler tam 1x2 piksel (ox+6 ve ox+10)."""
    lx, rx, y0, y1 = ox + 6, ox + 10, oy + 9, oy + 10
    for x in (ox + 5, ox + 6, ox + 7, ox + 9, ox + 10, ox + 11):
        c.put(x, y0, "S")
        c.put(x, y1, "S")
    if expr == "open":
        c.put(lx, y0, "E"); c.put(lx, y1, "T")
        c.put(rx, y0, "E"); c.put(rx, y1, "T")
    elif expr == "blink":
        c.put(lx, y1, "E"); c.put(rx, y1, "E")
    elif expr == "closed":
        c.put(lx - 1, y1, "E"); c.put(lx, y1, "E")
        c.put(rx, y1, "E"); c.put(rx + 1, y1, "E")
    elif expr == "happy":
        c.put(lx, y0, "E"); c.put(lx - 1, y1, "E")
        c.put(rx, y0, "E"); c.put(rx + 1, y1, "E")
        c.put(ox + 8, oy + 11, "P")
    elif expr == "smile":
        c.put(lx, y0, "E"); c.put(lx, y1, "T")
        c.put(rx, y0, "E"); c.put(rx, y1, "T")
        c.put(ox + 8, oy + 11, "P")
    elif expr == "look_l":
        c.put(lx - 1, y0, "E"); c.put(lx - 1, y1, "T")
        c.put(rx - 1, y0, "E"); c.put(rx - 1, y1, "T")
    elif expr == "look_r":
        c.put(lx + 1, y0, "E"); c.put(lx + 1, y1, "T")
        c.put(rx + 1, y0, "E"); c.put(rx + 1, y1, "T")
    elif expr == "talk":
        c.put(lx, y0, "E"); c.put(lx, y1, "T")
        c.put(rx, y0, "E"); c.put(rx, y1, "T")
        c.put(ox + 8, oy + 11, "r")


def draw_arm(c, side, pose, ox=7, oy=1):
    """Ön görünüm kolları (sol şablon, sağ merkeze göre aynalanır). Her kol gövdeye kesintisiz bağlıdır."""
    cx = ox + 8
    def put(dx, dy, ch):
        x = (cx - dx) if side == "L" else (cx + dx)
        c.put(x, oy + dy, ch)

    if pose == "down":
        for dy in (17, 18, 19):
            put(4, dy, "b"); put(5, dy, "B"); put(6, dy, "B")
        put(5, 20, "b"); put(6, 20, "g"); put(7, 20, "d")
        put(5, 21, "g"); put(6, 21, "S"); put(7, 21, "s")
    elif pose == "down_out":
        for dx in (4, 5, 6):
            put(dx, 17, "B")
        put(5, 18, "b"); put(6, 18, "B"); put(7, 18, "B")
        put(6, 19, "b"); put(7, 19, "B")
        put(7, 20, "g"); put(8, 20, "d")
        put(7, 21, "s"); put(8, 21, "S")
    elif pose == "chest_curl":
        put(4, 16, "b"); put(5, 16, "B")
        put(3, 17, "g"); put(4, 17, "B"); put(5, 17, "B")
        put(1, 17, "S"); put(2, 16, "S"); put(2, 17, "s")
    elif pose == "wrist_drop":
        put(4, 16, "B"); put(5, 16, "B"); put(6, 16, "b")
        put(5, 17, "B"); put(6, 17, "g")
        put(4, 18, "S"); put(5, 18, "s"); put(4, 19, "S")
    elif pose == "wide":
        put(4, 16, "b"); put(5, 16, "B"); put(6, 16, "B"); put(7, 16, "B"); put(8, 16, "g")
        put(5, 17, "b"); put(6, 17, "B"); put(7, 17, "b"); put(8, 17, "d")
        put(9, 15, "S"); put(9, 16, "S"); put(10, 15, "S")
    elif pose == "wide_low":
        put(4, 17, "b"); put(5, 17, "B"); put(6, 17, "B"); put(7, 18, "B"); put(8, 18, "g")
        put(6, 18, "b"); put(8, 19, "d"); put(9, 18, "S"); put(9, 19, "s"); put(10, 18, "S")
    elif pose == "high_v":
        put(4, 16, "b"); put(5, 16, "B"); put(6, 15, "B"); put(7, 15, "b")
        put(7, 14, "B"); put(8, 14, "b"); put(8, 13, "B"); put(8, 12, "g"); put(9, 12, "d")
        put(9, 11, "S"); put(9, 10, "S"); put(10, 10, "S")
    elif pose == "wave_hi":
        put(4, 16, "b"); put(5, 16, "B"); put(6, 15, "B"); put(7, 15, "b"); put(7, 14, "B")
        put(7, 13, "g"); put(8, 13, "d")
        put(8, 12, "S"); put(8, 11, "S"); put(9, 11, "S")
    elif pose == "wave_mid":
        put(4, 16, "b"); put(5, 16, "B"); put(6, 15, "B"); put(7, 15, "b"); put(6, 14, "B")
        put(6, 13, "g"); put(7, 13, "d")
        put(6, 11, "S"); put(7, 11, "S"); put(7, 12, "s")
    elif pose == "face_frame":
        put(4, 16, "b"); put(5, 16, "B"); put(6, 15, "B"); put(7, 14, "B")
        put(6, 13, "B"); put(5, 13, "g"); put(5, 14, "d")
        put(3, 12, "S"); put(4, 12, "S"); put(3, 13, "s")
    elif pose == "overhead_arc":
        put(4, 16, "b"); put(5, 16, "B"); put(6, 15, "B"); put(7, 14, "B")
        put(8, 13, "B"); put(9, 12, "b"); put(9, 11, "B"); put(9, 10, "B")
        put(8, 9, "B"); put(8, 8, "b"); put(7, 7, "g"); put(6, 6, "d")
        put(5, 5, "S"); put(4, 5, "S"); put(3, 5, "S")
    elif pose == "lotus_crown":
        put(4, 16, "b"); put(5, 16, "B"); put(6, 15, "B"); put(7, 14, "B")
        put(8, 13, "B"); put(9, 12, "B"); put(9, 10, "B"); put(9, 11, "b")
        put(9, 9, "B"); put(9, 8, "B"); put(8, 7, "B"); put(8, 6, "b")
        put(7, 5, "B"); put(7, 4, "B"); put(6, 3, "g"); put(5, 2, "d")
        put(4, 2, "S"); put(3, 1, "S"); put(2, 1, "S"); put(1, 0, "S"); put(0, 0, "S")
    elif pose == "chin":
        put(4, 16, "b"); put(5, 16, "B"); put(6, 16, "B"); put(5, 15, "B")
        put(4, 14, "g"); put(3, 13, "S"); put(2, 13, "S")
    elif pose == "heart":
        put(4, 16, "b"); put(5, 17, "B"); put(4, 17, "B")
        put(3, 16, "g"); put(2, 16, "S"); put(1, 16, "S")
    elif pose == "hold_front":
        put(4, 17, "b"); put(5, 17, "B"); put(6, 17, "B"); put(5, 18, "b")
        put(4, 18, "g"); put(3, 18, "S"); put(2, 18, "S")


def make_front(
    expr="open",
    arm_l="down",
    arm_r="down",
    legs="stand",
    skirt="normal",
    veil="default",
    dy=0,
    dx=0,
    bow=False,
):
    """Ön görünüm Nilou karesi."""
    c = Canvas32()
    ox, oy = 7 + dx, 1 + dy
    c.blit(VEIL_LOWER[veil], ox, oy + 14)
    c.blit(LEGS_FRONT[legs], ox, 28)
    sk_y = oy + 20 if not bow else min(22, oy + 20)
    c.blit(SKIRT_FLARE if skirt == "flare" else SKIRT_FRONT, ox, sk_y)
    if bow:
        c.blit(LEGS_FRONT["stand"][2:], ox, 30)
    c.blit(TORSO_FRONT, ox, oy + 14)
    head_oy = oy + (2 if bow else 0)
    c.blit(HEAD_FRONT, ox, head_oy)
    draw_eyes(c, expr=expr, ox=ox, oy=head_oy)
    draw_arm(c, "L", arm_l, ox=ox, oy=oy)
    draw_arm(c, "R", arm_r, ox=ox, oy=oy)
    return c


# ---------------------------------------------------------------------------
# 3/4 ÖN-AÇILI CHİBİ (Chiori dili! İKİ göz de görünür, dolgun ve sevimli!)
# Genişlik 19, ox=6 -> x=6..24. Gözler: x=14 (sol/arka) ve x=18 (sağ/ön)
# ---------------------------------------------------------------------------

HEAD_3Q_R = check_rows([
    "......G...G...G....",  # y=1
    "......g..g.g..g....",  # y=2
    ".....Nd.gWWWg.dN...",  # y=3
    "....NngWBBWBBWgnN..",  # y=4
    "....NngwRBBBRwgnN..",  # y=5
    "....dNNgGGRGGgNNd..",  # y=6
    ".....gGRRRGRRRGg...",  # y=7
    "...wWWRRRRSRRRRWw..",  # y=8
    "..WWwrrSSSSSSSrWW..",  # y=9
    ".WWBvrRSESSSESRWB..",  # y=10 (sol göz x=14, sağ göz x=18!)
    "BBBrRRSTSSSTSRRBB..",  # y=11 (turkuaz alt piksel x=14 & x=18!)
    ".BBrRRrPPSSSPPRBW..",  # y=12 (iki yumuşak pembe yanak!)
    ".WBwrrvSSSSSSrBW...",  # y=13
    "..BwrvvRRSgSRrB....",  # y=14 (saç ve boyun bağlantısı)
], 19, "HEAD_3Q_R")

VEIL_3Q_R = check_rows([
    ".WWB............B..",  # y=15
    "wBB.............B..",  # y=16
    "wB.................",  # y=17
], 19, "VEIL_3Q_R")

TORSO_3Q_R = check_rows([
    "....rRRvSdSvRRr....",  # y=15
    "....rRRSgWgSRRr....",  # y=16
    "....rRRgWbWgRRr....",  # y=17
    "....rr.bbSbb.r.....",  # y=18
    ".....r.SSsSS.r.....",  # y=19
    ".....r.sSgSs.r.....",  # y=20
], 19, "TORSO_3Q_R")

SKIRT_3Q_R = check_rows([
    "......NNgTgNN......",  # y=21
    ".....NngNdNgNn.....",  # y=22
    "....NNgNBbBNgNN....",  # y=23
    "...bNgNnBbBnNgN....",  # y=24
    "..wbbNNnNBNNNbNb...",  # y=25
    "...wNdgNNNNgdNw....",  # y=26
    "...wdg.SNNNSgdw....",  # y=27
], 19, "SKIRT_3Q_R")

SKIRT_3Q_FLARE = check_rows([
    ".....NNNgTgNNN.....",  # y=21
    "....NngNNdNNgnN....",  # y=22
    "...NNgNnBbBnNgNN...",  # y=23
    "..bNgNNNBbBNNNgNb..",  # y=24
    ".wbbNNnNNBNNnNNbbw.",  # y=25
    "..wNNdggNNNgddNNw..",  # y=26
    "...wdg.SNNNS.gdw...",  # y=27
], 19, "SKIRT_3Q_FLARE")

# 8 karelik neşeli dansçı sekmesi (y=28..31 — kalçaya/eteğe kesintisiz bağlı!)
WALK_LEGS_3Q = [
    # 0: Sağ ayak önde, sol arkada (geniş neşeli adım)
    check_rows([
        "......s....S.......",
        "......d....s.......",
        ".....gS....dg......",
        "....dSg....gSd.....",
    ], 19, "WL0"),
    # 1: Yumuşak temas
    check_rows([
        ".......s..S........",
        ".......d..d........",
        "......gS..Sg.......",
        ".....dSg..gSd......",
    ], 19, "WL1"),
    # 2: Zıplayan geçiş (bob=-1! Ön ayak zarifçe kalkık, arka ayak sağlam y=31'de!)
    check_rows([
        ".......s..s........",
        "......dS..dS.......",
        "......gS..gS.......",
        "......dg...........",
    ], 19, "WL2"),
    # 3: Sol ayak öne uzanıyor
    check_rows([
        "......s...S........",
        "......d...d........",
        ".....gS...Sg.......",
        "....dSg...gSd......",
    ], 19, "WL3"),
    # 4: Sol ayak önde, sağ arkada (karşı geniş adım)
    check_rows([
        ".....s....S........",
        ".....d....s........",
        "....gS....dg.......",
        "...dSg....gSd......",
    ], 19, "WL4"),
    # 5: Yumuşak temas 2
    check_rows([
        ".......s..S........",
        ".......d..d........",
        "......gS..Sg.......",
        ".....dSg..gSd......",
    ], 19, "WL5"),
    # 6: Zıplayan geçiş 2 (bob=-1!)
    check_rows([
        ".......s..s........",
        "......dS..dS.......",
        "......gS..gS.......",
        "..........gd.......",
    ], 19, "WL6"),
    # 7: Sağ ayak öne kalkıyor
    check_rows([
        "......s...S........",
        "......d...d........",
        ".....gS...Sg.......",
        "....dSg...gSd......",
    ], 19, "WL7"),
]


def draw_eyes_3q(c, expr="open", ox=6, oy=1):
    """3/4 görünüm yüz ifadesi: sol göz ox+8, sağ göz ox+12 (ikisi de y=oy+9..10!)."""
    lx, rx, y0, y1 = ox + 8, ox + 12, oy + 9, oy + 10
    for x in (ox + 7, ox + 8, ox + 9, ox + 10, ox + 11, ox + 12, ox + 13):
        c.put(x, y0, "S")
        c.put(x, y1, "S")
    if expr == "open":
        c.put(lx, y0, "E"); c.put(lx, y1, "T")
        c.put(rx, y0, "E"); c.put(rx, y1, "T")
    elif expr == "smile":
        c.put(lx, y0, "E"); c.put(lx, y1, "T")
        c.put(rx, y0, "E"); c.put(rx, y1, "T")
        c.put(ox + 10, oy + 11, "P")
    elif expr == "happy":
        c.put(lx, y0, "E"); c.put(lx - 1, y1, "E")
        c.put(rx, y0, "E"); c.put(rx + 1, y1, "E")
        c.put(ox + 10, oy + 11, "P")
    elif expr == "closed":
        c.put(lx - 1, y1, "E"); c.put(lx, y1, "E")
        c.put(rx, y1, "E"); c.put(rx + 1, y1, "E")


def draw_arm_3q(c, side, pose, ox=6, oy=1):
    """3/4 görünüm kolları (ox=6 -> sol omuz x=10, sağ omuz x=19, y=oy+16)."""
    if side == "L":
        if pose == "back":
            c.blit(["bB", "BB", "dg", "sS"], ox + 3, oy + 16)
        elif pose == "down":
            c.blit(["bB", "bB", "gd", "sS"], ox + 4, oy + 16)
        elif pose == "fwd":
            c.blit(["bB.", ".BB", ".dg", "..S"], ox + 3, oy + 16)
        elif pose == "wide":
            c.blit(["S...g", "SSdBB", "..bBB"], ox + 0, oy + 14)
        elif pose == "wide_back":
            c.blit(["S....", "SSdBB", "..bB."], ox + 0, oy + 15)
        elif pose == "arch":
            c.blit([".SS..", "dB...", "BB...", ".BB..", "..bB."], ox + 2, oy + 11)
        elif pose == "chest":
            c.blit(["bB", "Bg", "SS"], ox + 5, oy + 16)
    else:
        if pose == "fwd":
            c.blit(["BB", "BB", "gd", "SS"], ox + 13, oy + 16)
        elif pose == "back":
            c.blit(["bB", "bB", "gd", "sS"], ox + 12, oy + 16)
        elif pose == "down":
            c.blit(["BB", "Bb", "gd", "SS"], ox + 13, oy + 16)
        elif pose == "reach":
            c.blit(["bBBdgSS", ".BB...."], ox + 13, oy + 15)
        elif pose == "wide":
            c.blit(["BBgS.", "bBdSS"], ox + 13, oy + 15)
        elif pose == "overhead":
            # Başın sağ dışından geniş zarif kavisle yükselen dansçı kolu (boynuz/duvakla karışmaz!)
            c.blit([
                "SS...",
                "gd...",
                ".BB..",
                "..bB.",
                "...BB",
                "...bB",
                "..BB.",
                ".BB..",
            ], ox + 14, oy + 6)
            # Omuza tam bağla (y=14..16)
            c.blit(["bBB", "BBb"], ox + 13, oy + 14)
        elif pose == "high":
            c.blit(["..SS", ".dS.", ".gB.", "BBb.", "bB.."], ox + 13, oy + 11)
            c.blit(["bB"], ox + 13, oy + 16)


def make_3q_right(
    phase=0,
    expr="open",
    arm_l="down",
    arm_r="fwd",
    flare=False,
    spin=False,
    dy=0,
    use_walk_legs=True,
    custom_legs=None,
):
    """Chiori tarzı 3/4 sağa dönük sevimli chibi Nilou karesi."""
    c = Canvas32()
    ox = 6
    bob = -1 if (use_walk_legs and phase in (2, 6)) else 0
    oy = 1 + bob + dy
    assert oy >= 0, f"make_3q_right oy={oy} taç kırpılabilir! (phase={phase}, dy={dy})"

    # Ayaklar (her zaman y=28..31 zemin bandında)
    if custom_legs is not None:
        c.blit(custom_legs[0], custom_legs[1], custom_legs[2])
    elif use_walk_legs:
        legs = WALK_LEGS_3Q[phase % 8]
        # Geçiş karelerinde (bob=-1) destek ayağı daima y=31'de kalsın, etek-bacak arası boşluk olmasın
        if bob == -1:
            c.put(ox + 7, 27, "s")
            c.put(ox + 10, 27, "S")
        c.blit(legs, ox, 28)
    else:
        c.blit(LEGS_FRONT["stand"], ox + 1, 28)

    # Duvak kuyruğu
    c.blit(VEIL_3Q_R, ox, oy + 14)
    if spin:
        # Dönüşte arkaya savrulan zarif duvak ve omuz hizası kızıl saç ucu (yanağı örtmez!)
        c.blit(["wBB", "wB."], ox - 1, oy + 15)
        c.blit(["rR.", "vr."], ox + 1, oy + 16)

    # Etek
    c.blit(SKIRT_3Q_FLARE if (flare or spin) else SKIRT_3Q_R, ox, min(22, oy + 20) if dy > 0 else oy + 20)

    # Arka (sol) kol önce
    draw_arm_3q(c, "L", arm_l, ox=ox, oy=oy)

    # Gövde
    c.blit(TORSO_3Q_R, ox, oy + 14)

    # Baş (3/4 — İKİ göz de açık ve net!)
    c.blit(HEAD_3Q_R, ox, oy)
    draw_eyes_3q(c, expr=expr, ox=ox, oy=oy)

    # Ön (sağ) kol en üstte
    draw_arm_3q(c, "R", arm_r, ox=ox, oy=oy)
    return c


def make_walk_right(phase):
    """8 karelik 3/4 neşeli dansçı yürüyüşü (RunRight)."""
    swings = [
        ("back", "fwd"),
        ("down", "down"),
        ("fwd",  "back"),
        ("down", "fwd"),
        ("fwd",  "back"),
        ("down", "down"),
        ("back", "fwd"),
        ("down", "back"),
    ]
    al, ar = swings[phase % 8]
    return make_3q_right(
        phase=phase,
        expr="smile" if phase in (2, 6) else "open",
        arm_l=al,
        arm_r=ar,
        flare=(phase in (2, 6)),
        spin=False,
    )


# ---------------------------------------------------------------------------
# Arka görünüm (Dönüşlerde kırmızı sırt motifi, lacivert kurdele & uçuşan duvak!)
# ---------------------------------------------------------------------------

BACK_VIEW_BASE = check_rows([
    "....G...G...G....",  # y=1
    "....g..g.g..g....",  # y=2
    "...Nd.gWWWg.dN...",  # y=3
    "..NngWBBWBBWgnN..",  # y=4
    "..NngwWwwWwwgnN..",  # y=5 (ince kıvrım gölgesi)
    "..dNNWBBBBBWNnd..",  # y=6
    "...gWWwWWWwWWg...",  # y=7
    "..wWWWWwBwWWWWw..",  # y=8 (beyaz zeminde duvak kıvrımı!)
    ".WWWrWwwBwwWrWWW.",  # y=9
    "WWBrrWWBBBWWrrBWW",  # y=10
    "BBBRRRWWWWWWRRBBB",  # y=11
    ".BBRRrrwWwrrRRBB.",  # y=12
    ".WBRRvRRRRRvRRBW.",  # y=13
    ".WBRrvSSSSSvrRBW.",  # y=14 (zarif açık sırt!)
    "WWBRrSSrSrSSrRBWW",  # y=15 (Nilou'nun ikonik kırmızı sırt motifi!)
    "wB.RrSSrvrSSrR.Bw",  # y=16
    "...RrSSSrSSSrR...",  # y=17
    "...vr.sSSSs.rv...",  # y=18
    "....r.gNNNg.r....",  # y=19 (beldeki lacivert fiyonk!)
    "....r.nNbNn.r....",  # y=20
], 17, "BACK_VIEW")


def make_back_spin(wide_swirl=False, crown_arms=False):
    c = Canvas32()
    ox, oy = 7, 1
    c.blit(LEGS_FRONT["tiptoe" if wide_swirl else "stand"], ox, 28)
    c.blit(SKIRT_FLARE if wide_swirl else SKIRT_FRONT, ox, oy + 20)
    c.blit(BACK_VIEW_BASE, ox, oy)
    if wide_swirl:
        c.blit(["rRR", "vRr"], ox + 1, oy + 13)
        c.blit(["RRr", "rRv"], ox + 13, oy + 13)
        c.blit(["wB", "BB"], ox - 1, oy + 11)
        c.blit(["Bw", "BB"], ox + 16, oy + 11)
    if crown_arms:
        draw_arm(c, "L", "lotus_crown", ox=ox, oy=oy)
        draw_arm(c, "R", "lotus_crown", ox=ox, oy=oy)
    else:
        draw_arm(c, "L", "wide", ox=ox, oy=oy)
        draw_arm(c, "R", "wide", ox=ox, oy=oy)
    return c


# ---------------------------------------------------------------------------
# Oturma (Sit) ve Zıplama (Jump)
# ---------------------------------------------------------------------------

def make_sit(stage, sway=0):
    """stage 0-2: plié çömelme, 3-7: gözleri temiz kapalı huzurlu oturuş (panel.rs -> Sit[3]!)."""
    if stage == 0:
        return make_front(expr="open", arm_l="down", arm_r="down", dy=1)
    if stage == 1:
        return make_front(expr="blink", arm_l="down_out", arm_r="down_out", legs="wide", dy=3)
    if stage == 2:
        c = Canvas32()
        ox, oy = 7, 6
        c.blit(VEIL_LOWER["default"], ox, oy + 14)
        c.blit(SKIRT_FLARE, ox, 25)
        c.blit(["...dSg.....gSd..."], ox, 31)
        c.blit(TORSO_FRONT, ox, oy + 14)
        c.blit(HEAD_FRONT, ox, oy)
        draw_eyes(c, "closed", ox, oy)
        draw_arm(c, "L", "down", ox, oy)
        draw_arm(c, "R", "down", ox, oy)
        return c

    c = Canvas32()
    ox = 7
    oy = 8 + (1 if stage in (5, 6) else 0)
    vk = "sway_r" if sway > 0 else ("sway_l" if sway < 0 else "default")
    c.blit(VEIL_LOWER[vk], ox, oy + 13)
    sit_skirt = check_rows([
        "....NNNgTgNNN....",  # y=26
        "...NngNNdNNgnN...",  # y=27
        "..NNgNnBbBnNgNN..",  # y=28
        ".bNgNNNBbBNNNgNb.",  # y=29
        "wbbNNnNNBNNnNNbbw",  # y=30
        "..dSg.dgNgd.gSd..",  # y=31
    ], 17, "SIT_SKIRT")
    c.blit(sit_skirt, ox, 26)
    c.blit(TORSO_FRONT, ox, oy + 13)
    c.blit(HEAD_FRONT, ox, oy)
    draw_eyes(c, "closed", ox, oy)
    draw_arm(c, "L", "heart", ox, oy)
    draw_arm(c, "R", "heart", ox, oy)
    return c


def make_jump(idx):
    """5 karelik neşeli Hydro dönüş zıplaması (custom Jump satırı!)."""
    if idx == 0:
        c = make_front(expr="open", arm_l="down_out", arm_r="down_out", legs="wide", dy=2)
        c.ribbon([(5, 30), (7, 31), (9, 31)])
        c.ribbon([(22, 31), (24, 31), (26, 30)])
        return c
    if idx == 1:
        c = make_front(expr="happy", arm_l="high_v", arm_r="high_v", legs="tiptoe", skirt="flare", veil="wide", dy=-1)
        c.ribbon([(4, 24), (5, 27), (7, 29)])
        c.ribbon([(27, 24), (26, 27), (24, 29)])
        return c
    if idx == 2:
        # Havada 3/4 dansçı burgu pozu + parlayan su halkası! (dy=0, oy=1 — taç tam görünür)
        c = make_3q_right(phase=0, expr="happy", arm_l="wide_back", arm_r="overhead", flare=True, spin=True, dy=0)
        c.ribbon([(3, 21), (5, 24), (8, 26), (12, 27)])
        c.ribbon([(24, 24), (27, 21), (28, 18)])
        c.sparkle(27, 13, big=True)
        return c
    if idx == 3:
        c = make_front(expr="smile", arm_l="wide", arm_r="wide", legs="step_r", skirt="flare", veil="wide", dy=0)
        c.ribbon([(4, 22), (5, 25), (7, 27)])
        c.ribbon([(27, 22), (26, 25), (24, 27)])
        return c
    c = make_front(expr="smile", arm_l="down_out", arm_r="down_out", legs="wide", dy=2)
    c.ribbon([(4, 31), (7, 30), (9, 31)])
    c.ribbon([(22, 31), (24, 30), (27, 31)])
    return c


# ---------------------------------------------------------------------------
# Hydro Nilüfer (Doll — 16 kare) & 3/4 Hydro Hilal Hamlesi (Dash — 8 kare)
# ---------------------------------------------------------------------------

def draw_lotus(c, cx, cy, stage):
    if stage == 1:
        c.sparkle(cx, cy, big=True)
    elif stage == 2:
        c.blit(["..H..", ".LhL.", "HLhLH", ".LLL."], cx - 2, cy - 2)
    elif stage == 3:
        c.blit([
            "...h...",
            ".H.H.H.",
            "HLhHhLH",
            ".LLhLL.",
            "..LLL..",
        ], cx - 3, cy - 2)
    elif stage == 4:
        c.ribbon([(cx - 3, cy - 2), (cx - 4, cy), (cx - 3, cy + 2)])
        c.ribbon([(cx + 3, cy - 2), (cx + 4, cy), (cx + 3, cy + 2)])
        c.sparkle(cx, cy - 3, big=False)


def make_doll_row():
    frames = []
    f0 = make_front(expr="closed", arm_l="chest_curl", arm_r="chest_curl", veil="default")
    f0.sparkle(15, 19, big=False)
    frames.append(f0)

    f1 = make_front(expr="open", arm_l="hold_front", arm_r="hold_front", veil="sway_r")
    draw_lotus(f1, 15, 18, 1)
    frames.append(f1)

    f2 = make_front(expr="smile", arm_l="hold_front", arm_r="hold_front", veil="wide")
    draw_lotus(f2, 15, 17, 2)
    f2.sparkle(6, 15, big=True); f2.sparkle(25, 15, big=True)
    frames.append(f2)

    f3 = make_front(expr="happy", arm_l="wide", arm_r="wide", veil="wide")
    draw_lotus(f3, 15, 15, 3)
    f3.ribbon([(4, 15), (5, 12), (8, 10)])
    f3.ribbon([(27, 15), (26, 12), (23, 10)])
    frames.append(f3)

    f4 = make_front(expr="happy", arm_l="wide", arm_r="wide", veil="sway_l")
    draw_lotus(f4, 24, 14, 3)
    f4.sparkle(24, 8, big=True)
    frames.append(f4)

    orbit = [
        (24, 13, "smile", "wide",       "down_out", "sway_r"),
        (25, 12, "happy", "down_out",   "wide",     "default"),
        (24, 11, "smile", "down_out",   "high_v",   "sway_l"),
        (23, 12, "blink", "down_out",   "wide",     "default"),
        (24, 13, "happy", "wide",       "wide",     "sway_r"),
        (25, 14, "smile", "down_out",   "wide",     "wide"),
        (24, 13, "happy", "down_out",   "high_v",   "sway_l"),
        (23, 12, "smile", "hold_front", "wide",     "default"),
    ]
    for lx, ly, ex, al, ar, vl in orbit:
        f = make_front(expr=ex, arm_l=al, arm_r=ar, veil=vl)
        draw_lotus(f, lx, ly, 3)
        f.ribbon([(lx - 4, ly + 2), (lx - 2, ly + 4), (lx + 1, ly + 4)])
        frames.append(f)

    f13 = make_front(expr="happy", arm_l="high_v", arm_r="high_v", veil="wide")
    draw_lotus(f13, 24, 11, 2)
    f13.sparkle(20, 9, big=True)
    frames.append(f13)

    f14 = make_front(expr="smile", arm_l="wide", arm_r="wide", veil="sway_r")
    draw_lotus(f14, 23, 11, 4)
    frames.append(f14)

    f15 = make_front(expr="smile", arm_l="down_out", arm_r="down_out", veil="default")
    f15.ribbon([(21, 13), (24, 15), (26, 18)])
    frames.append(f15)
    return frames


def make_dash_row():
    """8 karelik 3/4 sağa dönük Hydro hilal su-kılıcı dönüş hamlesi (satır 11)."""
    frames = []
    # 0: Enerjik hazırlık çömelmesi
    f0 = make_3q_right(phase=0, expr="open", arm_l="back", arm_r="fwd", flare=False, dy=1)
    f0.ribbon([(5, 30), (7, 31), (9, 30)])
    frames.append(f0)

    # 1: Patlayıcı atılım, su enerjisi toplanır
    f1 = make_3q_right(phase=1, expr="smile", arm_l="wide_back", arm_r="reach", flare=True, spin=True)
    f1.sparkle(26, 16, big=True)
    f1.ribbon([(2, 23), (5, 22), (8, 21)])
    frames.append(f1)

    # 2-5: Kalın, parlak Hydro hilal su bıçağı ile ileri süzülme!
    crescents = [
        ([(23, 12), (26, 15), (26, 19), (23, 22)], [(2, 21), (5, 20)]),
        ([(22, 10), (26, 13), (28, 17), (26, 21), (22, 24)], [(1, 18), (5, 19), (8, 21)]),
        ([(21, 9),  (25, 12), (29, 17), (26, 22), (21, 25)], [(1, 16), (4, 18), (7, 20)]),
        ([(23, 11), (27, 15), (28, 19), (24, 23)], [(2, 19), (6, 20)]),
    ]
    for i, (blade, trail) in enumerate(crescents):
        f = make_3q_right(
            phase=(i * 2) % 8,
            expr="happy" if i >= 2 else "smile",
            arm_l="wide_back",
            arm_r="reach",
            flare=True,
            spin=True,
        )
        f.ribbon(trail, ("L", "H", "L"))
        f.ribbon(blade, ("L", "H", "h", "h", "H", "L"))
        # Hilal ucuna parlak 2px kılıç kalınlığı
        bx, by = blade[len(blade) // 2]
        f.put(bx - 1, by, "H")
        f.put(bx, by, "h")
        f.put(bx, by - 1, "h")
        f.put(bx, by + 1, "H")
        frames.append(f)

    # 6-7: Zarif fren dönüşü
    f6 = make_3q_right(phase=5, expr="smile", arm_l="down", arm_r="reach", flare=True)
    f6.ribbon([(24, 13), (27, 16), (25, 20)])
    frames.append(f6)

    f7 = make_3q_right(phase=1, expr="smile", arm_l="back", arm_r="wide", flare=False)
    f7.sparkle(26, 15, big=True)
    frames.append(f7)
    return frames


# ---------------------------------------------------------------------------
# Satır 12-13: ClimbRight / ClimbLeft (8'er kare) — Hydro Su-Adımı Sıçrayışı!
# view.rs Rise::Steps nilüfer su basamaklarında süzülen zarif 3/4 dans sıçrayışı
# ---------------------------------------------------------------------------

def make_climb_right():
    frames = []

    # 0-1: LAUNCH — Zarif plié çömelme ve altın sandaletlerin etrafında camgöbeği su sıçraması
    c0 = make_3q_right(phase=1, expr="open", arm_l="wide_back", arm_r="down", flare=True, dy=2, use_walk_legs=False)
    c0.ribbon([(2, 30), (5, 28), (8, 30), (11, 31)])
    c0.ribbon([(21, 31), (24, 30), (27, 28), (29, 30)])
    c0.sparkle(5, 25, big=False); c0.sparkle(27, 25, big=False)
    frames.append(c0)

    c1 = make_3q_right(phase=0, expr="smile", arm_l="back", arm_r="high", flare=True, dy=1, use_walk_legs=False)
    c1.ribbon([(3, 31), (6, 28), (9, 30)])
    c1.ribbon([(22, 30), (25, 27), (28, 30)])
    c1.sparkle(27, 23, big=True)
    frames.append(c1)

    # 2-5: GLIDE/LEAP LOOP — Havada zarif 3/4 dansçı sıçrayışı!
    # Bir kol baş üstünde kavisli, diğeri yana/geriye açık, kızıl saç ve etek savrulur,
    # ayakların altından geçen parlak Hydro su kurdelesi nilüfer dalgası çizer!
    leap_legs_a = (check_rows([
        ".....s....S........",  # y=25
        "....dS....dS.......",  # y=26
        "...dSg.....gS......",  # y=27
        "...g........d......",  # y=28
    ], 19, "CL_LA"), 6, 25)
    leap_legs_b = (check_rows([
        "......s...S........",  # y=25
        ".....dS...dS.......",  # y=26
        "....dSg...gSd......",  # y=27
        "....g..............",  # y=28
    ], 19, "CL_LB"), 6, 25)

    for idx, (ex, al, ar, legs, rib_lo, rib_l, rib_r) in enumerate([
        (
            "happy", "wide_back", "overhead", leap_legs_a,
            [(3, 30), (8, 31), (14, 30), (20, 29), (26, 27)],
            [(2, 20), (5, 18), (8, 17)],
            None,
        ),
        (
            "smile", "arch", "wide", leap_legs_b,
            [(2, 29), (7, 30), (13, 31), (19, 30), (25, 28), (28, 25)],
            [(1, 17), (4, 15)],
            [(26, 13), (28, 16)],
        ),
        (
            "happy", "wide_back", "overhead", leap_legs_b,
            [(3, 28), (8, 30), (15, 31), (21, 30), (27, 27)],
            [(2, 18), (5, 16), (7, 15)],
            [(26, 9), (28, 12), (28, 15)],
        ),
        (
            "smile", "wide", "high", leap_legs_a,
            [(4, 29), (9, 30), (14, 31), (20, 30), (26, 28)],
            [(2, 22), (5, 20)],
            [(26, 11), (28, 13)],
        ),
    ]):
        c = make_3q_right(
            phase=0,
            expr=ex,
            arm_l=al,
            arm_r=ar,
            flare=True,
            spin=True,
            dy=-1 if idx in (1, 2) else 0,
            use_walk_legs=False,
            custom_legs=legs,
        )
        # Bacaklar gövdeden kopmasın diye uyluk bağlantısı y=24..25
        c.put(12, 24, "s"); c.put(13, 24, "s"); c.put(15, 24, "S"); c.put(16, 24, "S")
        c.ribbon(rib_lo, ("L", "H", "h", "H"))
        c.ribbon(rib_l, ("L", "H", "h"))
        if rib_r is not None:
            c.ribbon(rib_r, ("L", "H", "h"))
        c.sparkle(27 if idx % 2 == 0 else 4, 11 if idx % 2 == 0 else 13, big=True)
        frames.append(c)

    # 6-7: TOUCHDOWN — Zarif parmak ucu konma ve yayılan nilüfer dalgası (y=31!)
    tiptoe_3q = (LEGS_FRONT["tiptoe"], 7, 28)
    c6 = make_3q_right(
        phase=1, expr="smile", arm_l="wide_back", arm_r="wide", flare=True,
        dy=0, use_walk_legs=False, custom_legs=tiptoe_3q,
    )
    c6.ribbon([(3, 30), (6, 28), (10, 31)])
    c6.ribbon([(21, 31), (25, 28), (28, 30)])
    frames.append(c6)

    c7 = make_3q_right(
        phase=0, expr="smile", arm_l="down", arm_r="down", flare=False,
        dy=1, use_walk_legs=False,
    )
    c7.ribbon([(2, 31), (6, 30), (10, 31)])
    c7.ribbon([(21, 31), (25, 30), (29, 31)])
    frames.append(c7)

    assert len(frames) == 8
    return frames


# ---------------------------------------------------------------------------
# AKADEMİYA SOLO DANSI — 24 kare (satır 14-16)
# Kaynak koreografi: YouTube 5V18ZR9qx6A (4 bölüm, 3/4 dönüşlerle yükseltilmiş!)
# ---------------------------------------------------------------------------

def make_akademiya_dance():
    f = []

    # === BÖLÜM 1: AÇILIŞ & BİLEK DALGALARI (00:14–00:21) ===
    c = make_front(expr="closed", arm_l="chest_curl", arm_r="chest_curl", legs="stand", veil="default")
    c.ribbon([(4, 21), (6, 19), (8, 17)])
    f.append(c)

    c = make_front(expr="open", arm_l="chest_curl", arm_r="wide", legs="step_r", veil="sway_r")
    c.ribbon([(26, 14), (27, 17), (26, 20)])
    c.sparkle(26, 11, big=True)
    f.append(c)

    c = make_front(expr="closed", arm_l="wide", arm_r="wide", legs="step_l", skirt="flare", veil="wide")
    c.ribbon([(3, 13), (5, 16), (6, 19)])
    c.ribbon([(28, 13), (26, 16), (25, 19)])
    f.append(c)

    c = make_front(expr="closed", arm_l="face_frame", arm_r="face_frame", legs="stand", veil="default")
    c.ribbon([(5, 16), (6, 13), (8, 10)])
    c.ribbon([(26, 16), (25, 13), (23, 10)])
    f.append(c)

    c = make_front(expr="closed", arm_l="high_v", arm_r="high_v", legs="tiptoe", skirt="flare", veil="wide", dy=-1)
    c.ribbon([(3, 11), (5, 8), (8, 6)])
    c.ribbon([(28, 11), (26, 8), (23, 6)])
    c.sparkle(4, 5, big=True); c.sparkle(27, 5, big=True)
    f.append(c)

    c = make_front(expr="smile", arm_l="wide", arm_r="high_v", legs="step_r", skirt="flare", veil="sway_r")
    c.ribbon([(4, 18), (6, 20), (9, 22)])
    c.ribbon([(24, 12), (26, 9), (28, 7)])
    f.append(c)

    # === BÖLÜM 2: 3/4 İLK DÖNÜŞ & KAVİSLİ DURUŞLAR (00:24–00:36) ===
    # 6: 3/4 sağa dönüş (eski düz profil yerine!)
    c = make_3q_right(phase=2, expr="closed", arm_l="wide_back", arm_r="overhead", flare=True, spin=True)
    c.ribbon([(2, 20), (7, 23), (15, 24), (24, 22), (28, 18)])
    c.sparkle(27, 13, big=True)
    f.append(c)

    # 7: Arka görünüm dönüşü (kırmızı sırt motifi & uçuşan beyaz duvak!)
    c = make_back_spin(wide_swirl=True)
    c.ribbon([(2, 16), (5, 20), (10, 22), (21, 22), (26, 20), (29, 16)])
    c.sparkle(3, 12, big=True); c.sparkle(28, 12, big=True)
    f.append(c)

    # 8: 3/4 sola dönüş çıkışı, zarifçe uzanan el!
    c = make_3q_right(phase=4, expr="smile", arm_l="wide_back", arm_r="reach", flare=True, spin=True).hflip()
    c.ribbon([(28, 20), (24, 22), (16, 23), (8, 20), (3, 16)])
    c.sparkle(4, 12, big=True)
    f.append(c)

    # 9: Sağ kol baş üstünde kavisli, sol kol yan açık
    c = make_front(expr="closed", arm_l="wide", arm_r="overhead_arc", legs="step_l", skirt="flare", veil="sway_l")
    c.ribbon([(3, 15), (6, 12), (9, 10)])
    c.ribbon([(21, 6), (25, 8), (27, 12)])
    c.sparkle(20, 4, big=True)
    f.append(c)

    # 10: İki kol yukarıda neşeli gülümseme, Hydro ışıltı patlaması!
    c = make_front(expr="happy", arm_l="high_v", arm_r="high_v", legs="wide", skirt="flare", veil="wide", dy=-1)
    c.sparkle(4, 8, big=True); c.sparkle(27, 8, big=True)
    c.ribbon([(4, 21), (6, 19), (8, 18)])
    c.ribbon([(27, 21), (25, 19), (23, 18)])
    f.append(c)

    # 11: Bir el çene hizasında, diğer kol yana zarifçe uzanmış
    c = make_front(expr="smile", arm_l="chin", arm_r="wide", legs="step_r", veil="sway_r")
    c.ribbon([(24, 14), (27, 13), (28, 16), (26, 19)])
    f.append(c)

    # === BÖLÜM 3: AKICI BİLEK GEÇİŞİ (00:49–00:54) ===
    c = make_front(expr="open", arm_l="wrist_drop", arm_r="wrist_drop", legs="stand", veil="default")
    c.ribbon([(5, 20), (7, 22), (9, 21)])
    c.ribbon([(22, 21), (24, 22), (26, 20)])
    f.append(c)

    c = make_front(expr="smile", arm_l="overhead_arc", arm_r="chest_curl", legs="step_l", veil="sway_l")
    c.ribbon([(5, 12), (7, 8), (11, 6)])
    f.append(c)

    c = make_front(expr="closed", arm_l="chest_curl", arm_r="overhead_arc", legs="step_r", veil="sway_r")
    c.ribbon([(20, 6), (24, 8), (26, 12)])
    f.append(c)

    c = make_front(expr="happy", arm_l="wide", arm_r="wide", legs="tiptoe", skirt="flare", veil="wide")
    c.ribbon([(3, 16), (5, 12), (8, 10)])
    c.ribbon([(28, 16), (26, 12), (23, 10)])
    c.sparkle(3, 10, big=True); c.sparkle(28, 10, big=True)
    f.append(c)

    c = make_front(expr="smile", arm_l="chest_curl", arm_r="wide", legs="tiptoe", skirt="flare", veil="sway_r")
    c.ribbon([(4, 21), (9, 24), (22, 24), (27, 21)])
    f.append(c)

    # === BÖLÜM 4: HIZLI FİNAL DÖNÜŞÜ, LOTUS TACI & DERİN REVERANS (01:25–01:53) ===
    # 17: 3/4 hızlı sağa pirouette!
    c = make_3q_right(phase=2, expr="happy", arm_l="wide_back", arm_r="wide", flare=True, spin=True)
    c.ribbon([(2, 18), (6, 21), (14, 23), (23, 22), (29, 17)])
    c.sparkle(28, 12, big=True)
    f.append(c)

    # 18: Hızlı sırt dönüşü — etrafı parlayan su halkasıyla dolu
    c = make_back_spin(wide_swirl=True)
    c.ribbon([(2, 13), (4, 18), (8, 21), (23, 21), (27, 18), (29, 13)])
    c.sparkle(15, 2, big=True)
    f.append(c)

    # 19: 3/4 hızlı sola pirouette çıkışı!
    c = make_3q_right(phase=6, expr="smile", arm_l="wide_back", arm_r="overhead", flare=True, spin=True).hflip()
    c.ribbon([(29, 18), (25, 21), (17, 23), (8, 21), (2, 17)])
    c.sparkle(4, 12, big=True)
    f.append(c)

    # 20: İki el başın üstünde birleşir — LOTUS / TAÇ POZU! (y=0'da ferah boşluk)
    c = make_front(expr="closed", arm_l="lotus_crown", arm_r="lotus_crown", legs="tiptoe", skirt="flare", veil="wide", dy=1)
    c.ribbon([(4, 11), (3, 16), (6, 21)])
    c.ribbon([(27, 11), (28, 16), (25, 21)])
    c.sparkle(7, 2, big=True); c.sparkle(24, 2, big=True)
    f.append(c)

    # 21: Derin reverans başlangıcı
    c = make_front(expr="closed", arm_l="wide_low", arm_r="wide_low", legs="stand", skirt="flare", veil="wide", dy=1, bow=True)
    c.ribbon([(3, 18), (5, 21), (8, 22)])
    c.ribbon([(28, 18), (26, 21), (23, 22)])
    f.append(c)

    # 22: Derin reverans tutuşu — süzülen nilüfer parıltıları
    c = make_front(expr="closed", arm_l="wide_low", arm_r="wide_low", legs="stand", skirt="flare", veil="wide", dy=2, bow=True)
    c.ribbon([(4, 22), (7, 24), (10, 24)])
    c.ribbon([(27, 22), (24, 24), (21, 24)])
    c.sparkle(7, 13, big=True); c.sparkle(24, 13, big=True)
    f.append(c)

    # 23: Final gülümsemesi — el kalbin üstünde!
    c = make_front(expr="happy", arm_l="down_out", arm_r="heart", legs="stand", veil="default")
    c.sparkle(24, 9, big=True)
    c.ribbon([(5, 20), (7, 17), (9, 14)])
    f.append(c)

    assert len(f) == 24
    return f


# ---------------------------------------------------------------------------
# 17 satırı birleştirme
# ---------------------------------------------------------------------------

def build_rows():
    idle = [
        make_front(expr="open",  arm_l="down",     arm_r="down",     veil="default", dy=0),
        make_front(expr="open",  arm_l="down",     arm_r="down",     veil="sway_r",  dy=0),
        make_front(expr="open",  arm_l="down_out", arm_r="down_out", veil="default", dy=-1),
        make_front(expr="open",  arm_l="down",     arm_r="down",     veil="sway_l",  dy=0),
        make_front(expr="blink", arm_l="down",     arm_r="down",     veil="default", dy=0),
        make_front(expr="open",  arm_l="down",     arm_r="down",     veil="default", dy=0),
    ]

    run_r = [make_walk_right(i) for i in range(8)]
    run_l = [fr.hflip() for fr in run_r]

    wave = []
    for i, (ar, ex) in enumerate([("wave_mid", "smile"), ("wave_hi", "happy"), ("wave_mid", "happy"), ("wave_hi", "smile")]):
        c = make_front(expr=ex, arm_l="down_out", arm_r=ar, veil="sway_r" if i % 2 else "default")
        if i in (1, 2):
            c.sparkle(26, 8, big=(i == 1))
        wave.append(c)

    jump = [make_jump(i) for i in range(5)]

    sit = [
        make_sit(0),
        make_sit(1),
        make_sit(2),
        make_sit(3, sway=0),
        make_sit(4, sway=1),
        make_sit(5, sway=1),
        make_sit(6, sway=0),
        make_sit(7, sway=-1),
    ]

    talk = [
        make_front(expr="talk",  arm_l="down",       arm_r="hold_front", veil="default"),
        make_front(expr="smile", arm_l="hold_front", arm_r="down_out",   veil="sway_r"),
        make_front(expr="talk",  arm_l="chest_curl", arm_r="wide",       veil="default"),
        make_front(expr="happy", arm_l="wide",       arm_r="chest_curl", veil="sway_l"),
        make_front(expr="talk",  arm_l="down_out",   arm_r="hold_front", veil="default"),
        make_front(expr="blink", arm_l="down",       arm_r="down_out",   veil="default"),
    ]

    # Play (6 kare) — ellerin etrafında dönen akıcı Hydro su halkaları
    play = []
    arcs = [
        [(3, 15), (5, 11), (9, 8)],
        [(7, 8), (12, 6), (17, 6)],
        [(18, 6), (23, 8), (27, 12)],
        [(28, 13), (27, 18), (23, 21)],
        [(22, 21), (16, 23), (10, 21)],
        [(8, 21), (4, 18), (3, 14)],
    ]
    for i in range(6):
        c = make_front(
            expr="happy" if i % 2 else "smile",
            arm_l="wide" if i in (0, 3) else "chest_curl",
            arm_r="chest_curl" if i in (0, 3) else "wide",
            veil="sway_r" if i % 2 else "sway_l",
        )
        c.ribbon(arcs[i], ("L", "H", "h", "H"))
        c.ribbon(arcs[(i + 3) % 6], ("L", "H"))
        play.append(c)

    think = [
        make_front(expr="open",   arm_l="down", arm_r="chin", veil="default"),
        make_front(expr="look_r", arm_l="down", arm_r="chin", veil="default"),
        make_front(expr="look_r", arm_l="down", arm_r="chin", veil="sway_r"),
        make_front(expr="blink",  arm_l="down", arm_r="chin", veil="default"),
        make_front(expr="look_l", arm_l="down", arm_r="chin", veil="sway_l"),
        make_front(expr="open",   arm_l="down", arm_r="chin", veil="default"),
    ]
    think[1].sparkle(25, 7, big=False)
    think[2].sparkle(26, 6, big=True)

    doll = make_doll_row()
    dash = make_dash_row()
    climb_r = make_climb_right()
    climb_l = [fr.hflip() for fr in climb_r]
    dance = make_akademiya_dance()

    return [
        idle,          # 0  (6f)
        run_r,         # 1  (8f)
        run_l,         # 2  (8f)
        wave,          # 3  (4f)
        jump,          # 4  (5f)
        sit,           # 5  (8f)
        talk,          # 6  (6f)
        play,          # 7  (6f)
        think,         # 8  (6f)
        doll[:8],      # 9  (8f)
        doll[8:16],    # 10 (8f)
        dash,          # 11 (8f)
        climb_r,       # 12 (8f)
        climb_l,       # 13 (8f)
        dance[0:8],    # 14 (8f)
        dance[8:16],   # 15 (8f)
        dance[16:24],  # 16 (8f)
    ]


def render_sheet(rows):
    sheet = Image.new("RGBA", (SHEET_W, SHEET_H), (0, 0, 0, 0))
    for r, row in enumerate(rows):
        for c_idx, cell in enumerate(row):
            up = cell.to_image().resize((GRID * ZOOM, GRID * ZOOM), Image.NEAREST)
            sheet.paste(up, (c_idx * W, r * H + TOP_OFF), up)
    return sheet


def draw_pad(img, cx, y):
    """Önizleme için view.rs'deki Hydro nilüfer su basamağı (açık/koyu zeminde görünür)."""
    d = ImageDraw.Draw(img)
    u = ZOOM
    # 11x3 nilüfer pedi
    for ry, pat in enumerate(["..aaaaaaa..", "aabbbbbbbaa", "..aaaaaaa.."]):
        for rx, ch in enumerate(pat):
            if ch == ".":
                continue
            col = (100, 224, 255, 220) if ch == "a" else (222, 252, 255, 235)
            x0 = cx + (rx - 5) * u
            y0 = y + ry * u
            d.rectangle([x0, y0, x0 + u - 1, y0 + u - 1], fill=col)


def save_previews(preview, rows):
    preview.mkdir(parents=True, exist_ok=True)
    bg_light = (242, 245, 250, 255)
    bg_dark = (26, 30, 40, 255)

    # 1. nilou_sheet_v2.png — ilk 14 satır (açık zemin; son satırlarda koyu şerit yerine temiz bütün tablo)
    main_bg = Image.new("RGBA", (SHEET_W, H * 14), bg_light)
    for r in range(14):
        for c_idx, cell in enumerate(rows[r]):
            if r in (12, 13):
                # Climb önizlemesinde nilüfer pedlerini ayak altında göster
                cell_im = Image.new("RGBA", (W, H), bg_light if r == 12 else bg_dark)
                draw_pad(cell_im, W // 2, FOOT - ZOOM)
                up = cell.to_image().resize((GRID * ZOOM, GRID * ZOOM), Image.NEAREST)
                cell_im.paste(up, (0, TOP_OFF), up)
                main_bg.paste(cell_im, (c_idx * W, r * H))
            else:
                up = cell.to_image().resize((GRID * ZOOM, GRID * ZOOM), Image.NEAREST)
                main_bg.paste(up, (c_idx * W, r * H + TOP_OFF), up)
    main_bg.save(preview / "nilou_sheet_v2.png")

    # 2. nilou_walk_hydro.gif — üst: RunRight + Dash, alt: ClimbRight (açık) + ClimbLeft (koyu)
    walk_frames = []
    for i in range(8):
        fr = Image.new("RGBA", (W * 2, H * 2), bg_light)
        d = ImageDraw.Draw(fr)
        d.rectangle([W, H, W * 2, H * 2], fill=bg_dark)
        # (0,0): RunRight
        up = rows[1][i].to_image().resize((GRID * ZOOM, GRID * ZOOM), Image.NEAREST)
        fr.paste(up, (0, TOP_OFF), up)
        # (1,0): Dash
        up = rows[11][i].to_image().resize((GRID * ZOOM, GRID * ZOOM), Image.NEAREST)
        fr.paste(up, (W, TOP_OFF), up)
        # (0,1): ClimbRight + nilüfer pedi
        draw_pad(fr, W // 2, H + FOOT - ZOOM)
        up = rows[12][i].to_image().resize((GRID * ZOOM, GRID * ZOOM), Image.NEAREST)
        fr.paste(up, (0, H + TOP_OFF), up)
        # (1,1): ClimbLeft + nilüfer pedi (koyu zemin!)
        draw_pad(fr, W + W // 2, H + FOOT - ZOOM)
        up = rows[13][i].to_image().resize((GRID * ZOOM, GRID * ZOOM), Image.NEAREST)
        fr.paste(up, (W, H + TOP_OFF), up)
        walk_frames.append(fr.convert("P", palette=Image.ADAPTIVE))
    walk_frames[0].save(
        preview / "nilou_walk_hydro.gif",
        save_all=True,
        append_images=walk_frames[1:],
        duration=140,
        loop=0,
    )

    # 3. nilou_dance_v2.png (3x8, satır 14-16)
    dance_bg = Image.new("RGBA", (SHEET_W, H * 3), bg_light)
    for dr in range(3):
        for dc in range(8):
            up = rows[14 + dr][dc].to_image().resize((GRID * ZOOM, GRID * ZOOM), Image.NEAREST)
            dance_bg.paste(up, (dc * W, dr * H + TOP_OFF), up)
    dance_bg.save(preview / "nilou_dance_v2.png")

    # 4. nilou_dance_v2.gif (24 kare, ~6 fps)
    dance_frames = []
    for dr in range(3):
        for dc in range(8):
            fr = Image.new("RGBA", (W, H), bg_light)
            up = rows[14 + dr][dc].to_image().resize((GRID * ZOOM, GRID * ZOOM), Image.NEAREST)
            fr.paste(up, (0, TOP_OFF), up)
            dance_frames.append(fr.convert("P", palette=Image.ADAPTIVE))
    dance_frames[0].save(
        preview / "nilou_dance_v2.gif",
        save_all=True,
        append_images=dance_frames[1:],
        duration=170,
        loop=0,
    )


def main():
    args = sys.argv[1:]
    preview = None
    if "--preview" in args:
        idx = args.index("--preview")
        preview = Path(args[idx + 1])
        args = args[:idx] + args[idx + 2:]
    out = Path(args[0]) if args else DEFAULT_OUT

    rows = build_rows()
    sheet = render_sheet(rows)
    assert sheet.size == (SHEET_W, SHEET_H)

    # Zorunlu boş kare kontrolü
    for r, row in enumerate(rows):
        for c_idx, cell in enumerate(row):
            box = sheet.crop((c_idx * W, r * H, (c_idx + 1) * W, (r + 1) * H))
            assert box.getbbox() is not None, f"Boş kare: satır {r} sütun {c_idx}"

    # Renk sayısı kontrolü
    used_colors = len(PAL) - 1
    assert used_colors == 20, f"Beklenen 20 renk, bulunan: {used_colors}"

    out.mkdir(parents=True, exist_ok=True)
    sheet.save(out / "spritesheet.png", optimize=True)
    pet = {
        "id": "nilou",
        "displayName": "Nilou",
        "personality": "cheerful",
        "spritesheetPath": "spritesheet.png",
        "license": "unspecified",
        "rise": "steps",
        "climb": True,
        "dance": True,
    }
    (out / "pet.json").write_text(json.dumps(pet, ensure_ascii=False, indent=2), encoding="utf-8")
    print("nilou", sheet.size, f"rows={len(rows)}", f"palette={used_colors}")

    if preview:
        save_previews(preview, rows)
        print("preview saved:", preview)


if __name__ == "__main__":
    main()
