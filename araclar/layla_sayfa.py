"""Layla kare sayfasını Chiori tasarım diliyle yükseltir ve 14 satırlık spritesheet.png üretir.

Satır sırası src/types.rs içindeki Anim ile aynıdır (1536x2912, 8 sütun, 14 satır, hücre 192x208, ZOOM=6):
  0  Idle       (6)  - Ağır göz kapaklı, yorgun hafif salınım, yavaş göz kırpma
  1  RunRight   (8)  - Uykulu, ayak sürüyen 3/4 sağa yürüyüş
  2  RunLeft    (8)  - Uykulu, ayak sürüyen 3/4 sola yürüyüş
  3  Wave       (4)  - Uykulu minik el kaldırma + yumuşak altın yıldız parıltısı
  4  Jump       (5)  - Pelerinini tutarak ürkmüş minik uykulu zıplama
  5  Sit        (8)  - y=31 zemininde bağdaş kurup uyuma (3-7 gözler kapalı, Z & minik altın yıldızlar)
  6  Talk       (6)  - Soluk mavi parlayan defter ve altın tüy kalemle uykulu anlatma
  7  Play       (6)  - Avuçların üstünde dönen Cryo Takımyıldız Küresi ve düşen altın yıldızlar
  8  Think      (6)  - Çeneye dokunan tüy kalem, yukarıdaki altın yıldıza dalgın bakış
  9  Doll      (16)  - 9-10. satırlar: Yıldız Haritası (açma 0-4, inceleme 5-12, sarma 13-15)
 11  Dash       (8)  - Sağa bakan uyurgezer Cryo Kayan-Yıldız süzülüşü (gözler kapalı)
 12  ClimbRight (8)  - El çizimi Uykulu Yıldız-Işığı Bulut Süzülüşü (sağa 3/4): kalkış 0-1, döngü 2-5, iniş 6-7
 13  ClimbLeft  (8)  - El çizimi Uykulu Yıldız-Işığı Bulut Süzülüşü (sola 3/4 ayna, Z harfi düz!)

Kullanım:
  python -I araclar/layla_sayfa.py [Kareler_klasörü] [karakter/layla]
"""
import json
import math
import sys
from pathlib import Path

from PIL import Image

DEFAULT_SRC = Path("Kareler")
DEFAULT_OUT = Path(__file__).resolve().parent.parent / "karakter" / "layla"

SRC = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_SRC
OUT = Path(sys.argv[2]) if len(sys.argv) > 2 else DEFAULT_OUT

W, H, FOOT, ZOOM = 192, 208, 203, 6
S = 32  # Mantıksal tuval 32x32, y=31 zemin


def hx(s):
    s = s.lstrip("#")
    return (int(s[0:2], 16), int(s[2:4], 16), int(s[4:6], 16), 255)


# Beloved Codex astronomer palette (21 harmonious colors)
P = {
    "OD": "#171733",  # gece laciverti kontur
    "NV": "#28265a",  # koyu lacivert kapüşon / pelerin
    "RB": "#383985",  # derin kraliyet mavisi
    "SL": "#41457e",  # arduvaz çivit
    "IN": "#585e9d",  # çivit vurgu
    "PW": "#747fbb",  # yumuşak periwinkle gölge
    "SP": "#374db4",  # zengin safir
    "SB": "#516bcb",  # parlak safir
    "GD": "#d6a158",  # antik altın
    "GL": "#ffdb85",  # parlak altın şerit / yıldız
    "GW": "#fff2bb",  # soluk yıldız ışığı
    "GA": "#c97925",  # kehribar-altın gölge / iris
    "SK": "#ffdcc1",  # ten
    "SS": "#f0ae84",  # ten gölgesi
    "BL": "#ffafb1",  # yumuşak allık
    "EY": "#3d2330",  # koyu mürdüm uykulu göz / kapalı çizgi
    "HB": "#7ca7de",  # gök mavisi örgüler
    "HC": "#9cdaff",  # parlak gök mavisi / Z / Cryo
    "HI": "#c2f2ff",  # soluk buz parıltısı
    "WS": "#b8c1e4",  # beyaz elbise soğuk gölge (beyaz zeminde netlik!)
    "WH": "#e6e6fc",  # ay ışığı beyaz elbise / defter
    "WP": "#fffaff",  # saf parlaklık
    "PA": "#fff6df",  # parşömen açık
    "PS": "#f6cd90",  # parşömen gölge
    "BR": "#95613c",  # ahşap çubuk / gölge
    "BK": "#ba8354",  # harita çizgisi
}
PC = {k: hx(v) for k, v in P.items()}
SKIN_SET = {PC["SK"][:3], PC["SS"][:3], PC["BL"][:3]}
WHITE_ROBE = {PC["WH"][:3], PC["WP"][:3]}


def blank():
    return Image.new("RGBA", (S, S), (0, 0, 0, 0))


def put(im, x, y, col):
    if 0 <= x < S and 0 <= y < S:
        if isinstance(col, str):
            col = PC[col] if col in PC else hx(col)
        im.putpixel((x, y), col)


def get_rgb(im, x, y):
    if 0 <= x < S and 0 <= y < S:
        p = im.getpixel((x, y))
        return p[:3] if p[3] > 0 else None
    return None


def stamp(im, x0, y0, rows, cmap):
    for dy, row in enumerate(rows):
        for dx, ch in enumerate(row):
            if ch not in (".", " "):
                put(im, x0 + dx, y0 + dy, cmap[ch])


def rect(im, x0, y0, x1, y1, col):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            put(im, x, y, col)


def line(im, x0, y0, x1, y1, col):
    steps = max(abs(x1 - x0), abs(y1 - y0), 1)
    for i in range(steps + 1):
        t = i / steps
        put(im, round(x0 + (x1 - x0) * t), round(y0 + (y1 - y0) * t), col)


def star_twinkle(im, cx, cy, size=1, core="GW", edge="GL", rim="GD"):
    put(im, cx, cy, core)
    if size >= 1:
        for dx, dy in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
            put(im, cx + dx, cy + dy, edge)
    if size >= 2:
        for dx, dy in [(-2, 0), (2, 0), (0, -2), (0, 2)]:
            put(im, cx + dx, cy + dy, rim)


def draw_z(im, x0, y0, col="HC", shadow="SP"):
    """Gerçek, keskin çapraz Z harfi (4x4, ortadaki üçgenler AÇIK — asla I/dikdörtgen olmaz!)."""
    pts = [
        (0, 0), (1, 0), (2, 0), (3, 0),
        (2, 1),
        (1, 2),
        (0, 3), (1, 3), (2, 3), (3, 3),
    ]
    # İnce safir gölge yalnızca alt kenarların 1px altında (açık ağızları ASLA kapatmaz!)
    for dx, dy in [(0, 4), (1, 4), (2, 4), (3, 4), (3, 1), (2, 2)]:
        put(im, x0 + dx, y0 + dy, shadow)
    for dx, dy in pts:
        put(im, x0 + dx, y0 + dy, col)


def draw_z_small(im, x0, y0, col="HC", shadow="SP"):
    """Küçük 3x3 çapraz z harfi."""
    pts = [
        (0, 0), (1, 0), (2, 0),
        (1, 1),
        (0, 2), (1, 2), (2, 2),
    ]
    for dx, dy in [(0, 3), (1, 3), (2, 3)]:
        put(im, x0 + dx, y0 + dy, shadow)
    for dx, dy in pts:
        put(im, x0 + dx, y0 + dy, col)


def clean_loose_bits(im, drop_tiny_isolated=True):
    """Kırpma kenarından kalmış kopuk gürültü piksellerini temizler."""
    p = im.load()
    seen = set()
    parts = []
    for y in range(S):
        for x in range(S):
            if (x, y) in seen or p[x, y][3] == 0:
                continue
            stack, comp = [(x, y)], []
            seen.add((x, y))
            while stack:
                cx, cy = stack.pop()
                comp.append((cx, cy))
                for dx in (-1, 0, 1):
                    for dy in (-1, 0, 1):
                        nx, ny = cx + dx, cy + dy
                        if 0 <= nx < S and 0 <= ny < S and (nx, ny) not in seen and p[nx, ny][3] > 0:
                            seen.add((nx, ny))
                            stack.append((nx, ny))
            parts.append(comp)
    if not parts:
        return im
    largest = max(len(c) for c in parts)
    if drop_tiny_isolated and largest > 50:
        for comp in parts:
            if len(comp) <= 2:
                # Kopuk kenar tozlarını sil (özellikle y<=5 veya en sağ x>=30 veya alt uç y>=29)
                if any(x <= 1 or x >= 30 or y <= 4 or y >= 29 for x, y in comp):
                    for cx, cy in comp:
                        p[cx, cy] = (0, 0, 0, 0)
    return im


def ground_white_edge(im):
    """Beyaz elbise/çorap dış alt kenarlarına çok zarif soğuk gölge (#b8c1e4) ekler (beyaz zeminde netlik!)."""
    src = im.copy()
    sp = src.load()
    out = im.copy()
    op = out.load()
    for y in range(18, 31):
        for x in range(S):
            r, g, b, a = sp[x, y]
            if a == 0 or (r, g, b) not in WHITE_ROBE:
                continue
            empty_l = x == 0 or sp[x - 1, y][3] == 0
            empty_r = x == S - 1 or sp[x + 1, y][3] == 0
            empty_d = y == S - 1 or sp[x, y + 1][3] == 0
            if empty_l or empty_r or empty_d:
                op[x, y] = PC["WS"]
    return out


def close_eyes_layla(im):
    """Layla'nın uykulu amber-mürdüm gözlerini temiz kapalı yatay kirpik çizgisine çevirir."""
    out = im.copy()
    p = out.load()
    eye_dark = PC["EY"][:3]
    eye_amber = PC["GA"][:3]
    for y in range(8, 17):
        for x in range(8, 25):
            if p[x, y][3] == 0:
                continue
            c = p[x, y][:3]
            if c == eye_dark:
                p[x, y] = PC["SK"]
            elif c == eye_amber and y <= 14:
                p[x, y] = PC["EY"]
                nx = x + 1 if x < 16 else x - 1
                if 0 <= nx < S and p[nx, y][:3] in SKIN_SET:
                    p[nx, y] = PC["EY"]
    return out


def shift_eyes_up(im, dx=0, dy=-1):
    """Uykulu gözleri yukarı-sağa çevirir (Think yıldız bakışı için)."""
    out = im.copy()
    p = out.load()
    eye_dark = PC["EY"][:3]
    eye_amber = PC["GA"][:3]
    pts = []
    for y in range(9, 15):
        for x in range(9, 23):
            if p[x, y][3] > 0 and p[x, y][:3] in (eye_dark, eye_amber):
                pts.append((x, y, p[x, y]))
    for x, y, _ in pts:
        p[x, y] = PC["SK"]
    for x, y, col in pts:
        nx, ny = x + dx, y + dy
        if 0 <= nx < S and 0 <= ny < S and p[nx, ny][:3] in (SKIN_SET | {eye_dark, eye_amber}):
            p[nx, ny] = col
        else:
            p[x, y] = col
    return out


# ---------- Codex yükleyici ----------
meta = json.loads((SRC / "kareler.json").read_text(encoding="utf-8"))
cw, ch = meta["frameWidth"], meta["frameHeight"]  # 64, 56
strips = {}


def raw_codex(name, i, left=16, floor=44, align_bottom=False, clean=True):
    assert i < meta["clips"][name]["count"], (name, i)
    if name not in strips:
        strips[name] = Image.open(SRC / f"{name}.png").convert("RGBA")
    x, y = (i % 8) * cw, (i // 8) * ch
    whole = strips[name].crop((x, y, x + cw, y + ch))
    if align_bottom:
        bb = whole.getchannel("A").getbbox()
        if bb:
            floor = bb[3]
    cut = whole.crop((left, max(0, floor - S), left + S, floor))
    if cut.size != (S, S):
        pad = blank()
        pad.paste(cut, (0, S - cut.height))
        cut = pad
    if clean:
        cut = clean_loose_bits(cut)
    return ground_white_edge(cut)


def base_idle(i=0):
    return raw_codex("01-Bekleme", i, clean=True)


# ---------- El çizimi / İyileştirilmiş satır üreticileri ----------

def make_wave_row():
    """Satır 3: Uykulu minik el kaldırma + yumuşak altın yıldız parıltısı (4 kare)."""
    frames = []
    # f0: uykulu duruş
    frames.append(base_idle(0))

    def wave_frame(lvl, star_sz=0, blink=False):
        f = base_idle(0)
        if blink:
            f = close_eyes_layla(f)
        # Sağ kol piksellerini temizleyip küçük lacivert+altın manşeti yukarı kaldır (viewer's left x=6..10)
        for y in range(20, 26):
            for x in range(6, 10):
                if get_rgb(f, x, y) in (PC["NV"][:3], PC["SL"][:3], PC["GD"][:3], PC["GL"][:3], PC["RB"][:3]):
                    put(f, x, y, (0, 0, 0, 0))
        if lvl == 1:
            line(f, 10, 20, 7, 18, "NV")
            put(f, 8, 19, "IN")
            put(f, 7, 18, "GD")
            put(f, 6, 17, "SK")
            put(f, 6, 18, "GL")
        else:
            line(f, 10, 20, 6, 16, "NV")
            put(f, 8, 18, "IN")
            put(f, 7, 17, "GD")
            put(f, 6, 16, "GL")
            put(f, 5, 15, "SK")
            put(f, 5, 16, "NV")
        if star_sz == 1:
            put(f, 4, 12, "GL")
            put(f, 4, 11, "GW")
        elif star_sz == 2:
            star_twinkle(f, 4, 11, size=1, core="GW", edge="GL")
            put(f, 3, 12, "GD")
            put(f, 5, 10, "HI")
        return f

    frames.append(wave_frame(1, star_sz=1, blink=False))
    frames.append(wave_frame(2, star_sz=2, blink=True))
    frames.append(wave_frame(1, star_sz=1, blink=False))
    return frames


def make_jump_row():
    """Satır 4: Codex 06-Sicrama [2, 7, 10, 13, 16] — temizlenmiş minik uykulu zıplama."""
    # Orijinal karelerin zemin hizasını incele: 2 ve 16 yerde, 7/10/13 havada -> güzel yay oluştur!
    idxs = [2, 7, 10, 13, 16]
    lifts = [0, 2, 3, 1, 0]
    frames = []
    for idx, lift in zip(idxs, lifts):
        raw = raw_codex("06-Sicrama", idx, align_bottom=True, clean=True)
        # Ayakların altındaki kopuk kenar çizgilerini temizle
        p = raw.load()
        for x in range(S):
            for y in range(28, 32):
                if p[x, y][3] > 0 and (x < 9 or x > 22):
                    if p[x, y][:3] in (PC["HC"][:3], PC["HB"][:3], PC["HI"][:3]):
                        p[x, y] = (0, 0, 0, 0)
        if lift > 0:
            shifted = blank()
            shifted.paste(raw, (0, -lift))
            # Minik uykulu sıçrama yıldızcıkları (altta havayı gösterir)
            if lift >= 2:
                put(shifted, 9, 30, "HI")
                put(shifted, 22, 30, "GL")
            if lift >= 3:
                put(shifted, 15, 31, "GL")
                put(shifted, 16, 31, "HI")
            frames.append(shifted)
        else:
            frames.append(raw)
    return frames


def make_sit_row():
    """Satır 5: y=31'e sağlam oturan bağdaş uyku + temiz Z ve süzülen minik altın yıldızlar.
    NOT: panel.rs göz kırpma karesi Sit[3]'ü kullanır -> baş temiz, simetrik ve gözler net kapalı!
    """
    idxs = [2, 4, 5, 6, 7, 8, 7, 6]
    frames = []
    for k, idx in enumerate(idxs):
        f = raw_codex("15-Uyku", idx, align_bottom=False, clean=True)
        # Sağ üstteki kopuk Codex artıklarını ve eski Z piksellerini temizleyip keskin Z + yıldız çiz!
        p = f.load()
        for y in range(0, 18):
            for x in range(25, S):
                if p[x, y][3] > 0 and p[x, y][:3] in (PC["HC"][:3], PC["HB"][:3], PC["HI"][:3]):
                    p[x, y] = (0, 0, 0, 0)
        # f3..f7: gözler temiz kapalı ve yüzen Z + altın yıldızcıklar!
        if k >= 3:
            f = close_eyes_layla(f)
            # Z harfi yumuşakçe yükselir
            z_pos = [(26, 11), (27, 9), (26, 7), (27, 8), (26, 10)][k - 3]
            draw_z(f, z_pos[0], z_pos[1], col="HC", shadow="SP")
            # Küçük ikinci z veya altın yıldız
            if k in (4, 5, 6):
                draw_z_small(f, 24, 15 - (k % 2), col="HI", shadow="IN")
            star_pos = [(5, 11), (4, 9), (6, 8), (5, 7), (4, 10)][k - 3]
            if k % 2 == 0:
                star_twinkle(f, star_pos[0], star_pos[1], size=0, core="GW", edge="GL")
            else:
                star_twinkle(f, star_pos[0], star_pos[1], size=1, core="GW", edge="GL")
            put(f, 29, 17 - ((k - 3) % 3), "GL")
        # Tabanı y=31'de sağlam tut
        frames.append(f)
    return frames


def draw_notebook(im, x0, y0, glow_lvl=1):
    """Soluk mavi parlayan küçük gökbilim defteri."""
    edge = "HI" if glow_lvl >= 2 else "HC"
    cmap = {
        "d": "OD", "n": "NV", "g": "GD", "l": "GL",
        "w": "WP" if glow_lvl >= 2 else "WH",
        "c": edge, "b": "HB", "s": "SP",
    }
    rows = [
        "dggggggd",
        "nwwcwwwn",
        "nwbwcbwn",
        "nwwswwwn",
        "nwwcwwwn",
        "dggggggd",
    ]
    stamp(im, x0, y0, rows, cmap)
    if glow_lvl >= 2:
        put(im, x0 + 3, y0 - 1, "HI")
        put(im, x0 + 5, y0 - 1, "GL")


def draw_quill(im, x0, y0):
    """Altın tüy kalem (uç aşağı-sol, tüy yukarı-sağ)."""
    put(im, x0, y0 + 2, "GA")
    put(im, x0 + 1, y0 + 1, "GD")
    put(im, x0 + 2, y0, "GL")
    put(im, x0 + 3, y0 - 1, "GW")
    put(im, x0 + 2, y0 - 1, "GL")


def make_talk_row():
    """Satır 6: Parlayan soluk-mavi defter ve altın tüy kalemle uykulu baş sallama ve anlatma (6 kare)."""
    specs = [
        (0, 0, False, 1, 0),  # deftere uykulu bakış
        (1, 0, False, 2, 1),  # tüy kalemi kaldırıyor, sayfa parlıyor
        (1, 1, False, 2, 2),  # uykulu kafa sallama + anlatma
        (0, 1, True,  2, 1),  # ağır göz kırpma + defter parıltısı
        (1, 0, False, 1, 2),  # başını kaldırıp hafif anlatma
        (0, 0, False, 1, 0),  # tüy kalem deftere iner
    ]
    frames = []
    for nod, tilt_dx, blink, glow, quill_lvl in specs:
        f = base_idle(0)
        if nod or tilt_dx:
            head = f.crop((0, 0, S, 15))
            body = f.crop((0, 15, S, S))
            f = blank()
            f.paste(body, (0, 15))
            f.paste(head, (tilt_dx, nod), head)
        if blink:
            f = close_eyes_layla(f)
        # Defter göğüs/sol elde (x=8..15, y=19..24) — yüzü ASLA kapatmaz!
        draw_notebook(f, 8, 19, glow_lvl=glow)
        # Sol tutan el
        put(f, 8, 22, "SK")
        put(f, 7, 22, "NV")
        # Sağ elde altın tüy kalem
        if quill_lvl == 0:
            draw_quill(f, 15, 19)
            put(f, 17, 21, "SK")
        elif quill_lvl == 1:
            draw_quill(f, 18, 17)
            put(f, 19, 19, "SK")
            put(f, 20, 20, "NV")
        else:
            draw_quill(f, 21, 15)
            put(f, 22, 17, "SK")
            put(f, 22, 18, "NV")
            star_twinkle(f, 24, 13, size=0, core="GW", edge="GL")
        frames.append(f)
    return frames


def draw_cryo_orb(im, cx, cy, radius=3, spin=0):
    """Zarif, yüzü kapatmayan Cryo Takımyıldız Küresi ve eğik altın yörünge halkası."""
    for y in range(cy - radius - 1, cy + radius + 2):
        for x in range(cx - radius - 1, cx + radius + 2):
            dx, dy = x - cx, y - cy
            d = math.sqrt(dx * dx + dy * dy)
            if d <= radius - 1.1:
                # İç buz parıltısı ve döner takımyıldız çizgisi
                if (dx + dy + spin) % 3 == 0:
                    put(im, x, y, "WP")
                else:
                    put(im, x, y, "HI")
            elif d <= radius - 0.15:
                put(im, x, y, "HC" if dx < 1 else "HB")
            elif d <= radius + 0.55:
                put(im, x, y, "SP" if dy > 0 or dx > 0 else "HB")
    # Eğik ince altın yörünge halkası
    for k in range(10):
        ang = (k / 10.0) * math.tau + spin * 0.65
        rx = round(cx + math.cos(ang) * (radius + 2.0))
        ry = round(cy + math.sin(ang) * (radius * 0.55 + 0.6))
        if math.sin(ang) >= -0.15:
            put(im, rx, ry, "GW" if k % 3 == 0 else "GL")
        else:
            put(im, rx, ry, "GD")


def make_play_row():
    """Satır 7: Kırpık kılıç lekesi TAMAMEN kaldırıldı -> Cryo Takımyıldız Küresi ve düşen altın yıldızlar! (6 kare)."""
    # Layla'yı 2px sola kaydır ki sağdaki avuçların üstünde küre ferahça süzülsün (yüzü ASLA kapanmaz!)
    base = blank()
    base.paste(base_idle(0), (-3, 0))

    frames = []
    for i in range(6):
        f = base.copy()
        if i == 3:
            f = close_eyes_layla(f)
        elif i in (1, 2, 4):
            f = shift_eyes_up(f, dx=1, dy=-1)

        # Sağda öne uzatılmış iki avuç (koyu-lacivert kol, altın manşet, kavisli zarif avuç!)
        for y in range(20, 25):
            for x in range(18, 24):
                if get_rgb(f, x, y) in (PC["NV"][:3], PC["SL"][:3], PC["GD"][:3]):
                    put(f, x, y, (0, 0, 0, 0))
        # Kol & altın manşet
        rect(f, 17, 20, 20, 22, "NV")
        line(f, 17, 22, 20, 22, "OD")
        put(f, 19, 20, "IN")
        put(f, 20, 20, "GD")
        put(f, 20, 21, "GL")
        put(f, 20, 22, "GD")
        # Kavisli avuç (cupped hands cradling falling stars)
        rect(f, 21, 21, 26, 22, "SK")
        line(f, 21, 22, 26, 22, "SS")
        line(f, 22, 23, 25, 23, "OD")
        put(f, 27, 20, "SK")
        put(f, 27, 21, "SS")
        put(f, 21, 20, "SK")

        # Küre ve düşen minik altın yıldızlar
        if i == 0:
            # Avuçlardan yükselen kıvılcım tohumu
            star_twinkle(f, 24, 17, size=1, core="WP", edge="HC")
            put(f, 22, 19, "GL")
            put(f, 26, 18, "GL")
        elif i in (1, 2, 3, 4):
            bob = [0, -1, -2, -1][i - 1]
            draw_cryo_orb(f, 24, 14 + bob, radius=2 if i == 1 else 3, spin=i)
            # Aşağı doğru zarifçe düşen minik altın yıldızlar!
            falls = [
                [(21, 18), (27, 17)],
                [(20, 20), (26, 19), (28, 16)],
                [(22, 20), (28, 21), (20, 17)],
                [(24, 20), (27, 22), (21, 19)],
            ][i - 1]
            for fx, fy in falls:
                put(f, fx, fy, "GW" if (fx + i) % 2 == 0 else "GL")
            if i in (2, 3):
                star_twinkle(f, 28, 10 + bob, size=0, core="GW", edge="GL")
        else:
            # f5: küre yumuşak ışık taneciklerine ayrılıp avuçlara süzülüyor
            draw_cryo_orb(f, 24, 15, radius=2, spin=5)
            put(f, 22, 19, "HI")
            put(f, 26, 19, "GL")
            put(f, 24, 20, "GW")
        frames.append(f)
    return frames


def make_think_row():
    """Satır 8: Çeneye dokunan altın tüy kalem, yukarıdaki yüzen altın yıldıza dalgın bakış (6 kare)."""
    frames = []
    specs = [
        (0, 0, False, 0, 1),  # kalemi çeneye kaldırıyor
        (1, 0, False, 1, 2),  # kalem çenede, yıldız doğuyor
        (1, 1, False, 2, 3),  # gözler yıldıza dalgın bakıyor
        (1, 1, True,  2, 2),  # yavaş uykulu göz kırpma
        (1, 0, False, 2, 3),  # yıldız parlıyor (küçük kavrayış)
        (0, 0, False, 1, 0),  # kalemi indiriyor
    ]
    for quill_up, tilt_dx, blink, star_lvl, eye_mode in specs:
        f = base_idle(0)
        if tilt_dx:
            head = f.crop((0, 0, S, 15))
            body = f.crop((0, 15, S, S))
            f = blank()
            f.paste(body, (0, 15))
            f.paste(head, (tilt_dx, 0), head)
        if blink:
            f = close_eyes_layla(f)
        elif eye_mode >= 2:
            f = shift_eyes_up(f, dx=1, dy=-1)

        if quill_up:
            # Sağ el ve parlak altın tüy kalem çene hizasında net okunaklı!
            rect(f, 19, 17, 21, 21, "NV")
            put(f, 20, 17, "GD")
            put(f, 19, 16, "SK")
            put(f, 19, 15, "SK")
            # Uzun belirgin altın tüy kalem (yukarı-sağa kıvrık, koyu kapüşona karşı ışıldar!)
            put(f, 20, 15, "GA")
            put(f, 21, 14, "GD")
            put(f, 22, 13, "GL")
            put(f, 23, 12, "GW")
            put(f, 22, 12, "GL")
            put(f, 23, 11, "WP")
        else:
            put(f, 20, 20, "SK")
            put(f, 21, 19, "GA")
            put(f, 22, 18, "GD")
            put(f, 23, 17, "GL")
            put(f, 23, 16, "GW")

        # Sağ üstte süzülen küçük altın yıldız
        if star_lvl == 1:
            put(f, 26, 6, "GL")
            put(f, 26, 5, "GW")
        elif star_lvl == 2:
            star_twinkle(f, 26, 5, size=1, core="GW", edge="GL", rim="GD")
            if eye_mode == 3:
                put(f, 28, 3, "HI")
                put(f, 24, 7, "GL")
        frames.append(f)
    return frames


def polish_star_chart_frame(im, sparkles=None, alert=False):
    """Yıldız Haritası karesini parlatır ve altındaki parşömen gölgesini keskinleştirir."""
    f = im.copy()
    if sparkles:
        for sx, sy, sz in sparkles:
            star_twinkle(f, sx, sy, size=sz, core="GW", edge="GL")
    if alert:
        # Minik uykulu '!!' altın ünlem
        for ax in (26, 28):
            put(f, ax, 6, "GL")
            put(f, ax, 7, "GW")
            put(f, ax, 9, "GD")
    return f


def make_doll_rows():
    """Satır 9-10 (16 kare): Cilalı Yıldız Haritası (Codex 14-Yildiz-Haritasi seçkisi + parıltı)."""
    # 0-4: açma; 5-12: uykulu inceleme + yıldız parıltıları + kısa '!!'; 13-15: rulo yapıp kaldırma
    idxs = [
        6, 9, 48, 39, 42,
        42, 45, 42, 39, 42, 45, 42,
        48, 51, 54, 57,
    ]
    frames = []
    for k, idx in enumerate(idxs):
        # 57 yoksa 56 kullan
        idx = min(idx, meta["clips"]["14-Yildiz-Haritasi"]["count"] - 1)
        f = raw_codex("14-Yildiz-Haritasi", idx, clean=True)
        # Kenardan taşmış gereksiz noktaları sil
        if k in (4, 5, 6, 7):
            f = polish_star_chart_frame(f, sparkles=[(7 + (k % 2), 14, 0), (24, 15, 0)])
        elif k in (8, 9):
            f = polish_star_chart_frame(f, sparkles=[(6, 13, 1)], alert=(k == 8))
        elif k in (10, 11):
            f = close_eyes_layla(f)
            f = polish_star_chart_frame(f, sparkles=[(26, 11 - (k % 2), 0)])
        elif k == 15:
            put(f, 15, 19, "HI")
            put(f, 17, 18, "GL")
        frames.append(f)
    return frames


def run_right_upper(body_cut_y=24):
    """Layla'nın GERÇEK Codex 3/4 sağa dönük 02-Saga-Yuru[2] kapüşonlu baş + yıldızlı pelerin + altın şerit gövdesi!"""
    return raw_codex("02-Saga-Yuru", 2, clean=True).crop((0, 0, S, body_cut_y))


def run_right_full():
    return raw_codex("02-Saga-Yuru", 0, clean=True)


def shear_forward(im, pivot_y=22, slope=0.14):
    out = blank()
    p = im.load()
    for y in range(im.height):
        dx = round((pivot_y - y) * slope)
        for x in range(im.width):
            px = p[x, y]
            if px[3] > 0 and 0 <= x + dx < S:
                out.putpixel((x + dx, y), px)
    return out


def strip_back_tail(im, max_x=11, min_y=14):
    out = im.copy()
    p = out.load()
    for y in range(min_y, out.height):
        for x in range(0, min(max_x, out.width)):
            p[x, y] = (0, 0, 0, 0)
    return out


def draw_layla_braid_cape_wave(im, anchor_x, anchor_y, phase_i, mode="float"):
    """Layla'nın GERÇEK gök-mavisi örgüsüne ve yıldızlı lacivert pelerinine bağlanan 4 karelik sinüzoidal akış!"""
    ang_b = phase_i * (math.pi / 2.0)
    ang_c = (phase_i - 1) * (math.pi / 2.0)
    len_c = 11 if mode == "dash" else 9
    len_b = 11 if mode == "dash" else 9

    # Koyu lacivert + altın yıldızlı pelerin (kökten geniş başlayıp ipek kıvrımlı üçgen uca incelir!)
    for i in range(len_c):
        t = i / max(len_c - 1, 1)
        xx = anchor_x + 2 - i
        if xx < 0:
            continue
        yc = anchor_y + 7.2 + t * 3.8 + math.sin(ang_c - t * 3.0) * (0.55 + 0.9 * t)
        half = max(0.6, 2.5 * (1.0 - 0.62 * t))
        y0, y1 = round(yc - half), round(yc + half)
        for yy in range(y0, y1 + 1):
            if yy == y1:
                put(im, xx, yy, "OD")
            elif yy == y0:
                put(im, xx, yy, "NV")
            elif i < 4:
                put(im, xx, yy, "RB" if yy == round(yc) else "SL")
            elif i < len_c - 2:
                put(im, xx, yy, "SP" if (yy + phase_i) % 2 == 0 else "IN")
            else:
                put(im, xx, yy, "HB")
        if i == len_c - 1:
            put(im, xx, round(yc), "GL")  # altın püskül ucu!
            put(im, max(0, xx - 1), round(yc), "HI")

    # Gök-mavisi ikiz örgü (üst katman, kökten yumuşak akış!)
    for i in range(len_b):
        t = i / max(len_b - 1, 1)
        xx = anchor_x + 2 - i
        if xx < 0:
            continue
        yc = anchor_y + 1.5 + t * 3.0 + math.sin(ang_b - t * 3.4) * (0.65 + 1.0 * t)
        put(im, xx, round(yc) - 1, "HI" if i < 3 else "HC" if i < 6 else "HB")
        put(im, xx, round(yc), "HC" if i < 5 else "HB")
        if i < len_b - 2:
            put(im, xx, round(yc) + 1, "SP" if i >= 5 else "RB")


def draw_shooting_star_trail(im, tail_x, tail_y, phase_i):
    """Buz-mavi ve altın rengi uyumlu kayan yıldız izi (kopuk çöp yok, x>=0 içinde!)."""
    for i in range(12):
        t = i / 11.0
        xx = round(tail_x - i)
        if xx < 0:
            break
        yy = round(tail_y + math.sin(phase_i * 1.4 - t * 3.6) * 1.0 + t * 0.6)
        put(im, xx, yy, "HI" if i < 3 else "HC" if i < 7 else "HB")
        if i < 7:
            put(im, xx, yy + 1, "GW" if i < 2 else "GL")
        if i % 3 == 0 and i >= 2:
            put(im, xx, yy - 1, "SP" if i < 6 else "GL")


def draw_sleepy_arm_sleeve(im, x0, y0, x1, y1):
    """2px kalınlığında lacivert + altın manşetli, ucunda minik el görünen uykulu kol."""
    steps = max(abs(x1 - x0), abs(y1 - y0), 1)
    for i in range(steps + 1):
        t = i / steps
        ax = round(x0 + (x1 - x0) * t)
        ay = round(y0 + (y1 - y0) * t)
        if t < 0.72:
            put(im, ax, ay, "NV")
            put(im, ax, ay + 1, "SL")
        elif t < 0.88:
            put(im, ax, ay, "GD")
            put(im, ax, ay + 1, "GL")
        else:
            put(im, ax, ay, "SK")
            put(im, ax, ay + 1, "SS")


def make_dash_row():
    """Satır 11: Layla'nın GERÇEK Codex 3/4 sağa dönük RunRight gövdesiyle tutarlı UYURGEZER Kayan-Yıldız Süzülüşü!"""
    base_upper = strip_back_tail(close_eyes_layla(run_right_upper(24)), max_x=11, min_y=13)
    base_full = close_eyes_layla(run_right_full())
    frames = []

    def sleep_glide(mode, phase_i=0):
        f = blank()
        if mode == "prep":
            f.alpha_composite(base_full, (0, 1))
            rect(f, 12, 31, 14, 31, "GD")
            put(f, 13, 31, "GL")
            rect(f, 17, 31, 19, 31, "GD")
            put(f, 18, 31, "GL")
            star_twinkle(f, 25, 19, size=0, core="GW", edge="GL")
            return f

        if mode == "end":
            f.alpha_composite(base_full, (0, 0))
            put(f, 25, 19, "GL")
            put(f, 8, 30, "HI")
            return f

        bob = [0, -1, 0, 1][phase_i % 4] if mode == "glide" else 0
        lift = 2 - bob if mode == "glide" else 1
        draw_shooting_star_trail(f, 14, 26 - lift, phase_i)
        draw_layla_braid_cape_wave(f, 12, 12 + bob, phase_i, mode="dash")

        # Süzülürken hafif arkaya kıvrılı zarif beyaz çoraplar ve minik altın terlikler
        line(f, 14, 23 + bob, 11, 26 + bob, "WH")
        put(f, 10, 27 + bob, "WS")
        put(f, 9, 27 + bob, "GD")
        put(f, 10, 28 + bob, "GL")
        line(f, 18, 23 + bob, 15, 26 + bob, "WH")
        put(f, 14, 27 + bob, "GD")
        put(f, 15, 27 + bob, "GL")

        body = shear_forward(base_upper, pivot_y=21, slope=0.14 if mode == "glide" else 0.08)
        f.alpha_composite(body, (1, bob))
        # Uyurgezer gibi öne uzanmış sevimli kol!
        draw_sleepy_arm_sleeve(f, 20, 18 + bob, 26, 18 + bob)
        if mode == "glide":
            star_twinkle(f, 28 - (phase_i % 2), 16 + bob, size=1 if phase_i % 2 == 0 else 0, core="GW", edge="GL")
        else:
            put(f, 26, 28, "GL")
        return f

    frames.append(sleep_glide("prep", 0))
    frames.append(sleep_glide("launch", 1))
    for k in range(4):
        frames.append(sleep_glide("glide", k))
    frames.append(sleep_glide("brake", 6))
    frames.append(sleep_glide("end", 7))
    return frames


def draw_cloud_float_right(mode, phase_i=0):
    """Satır 12 (ClimbRight): Layla'nın GERÇEK Codex RunRight[2] baş/kapüşon/gövdesi +
    tucked sitting beyaz elbise/altın terlikler — view.rs bulutunun ÜSTÜNE (y=28..29) kusursuz oturur!
    """
    base_upper = strip_back_tail(run_right_upper(23), max_x=11, min_y=13)
    base_full = run_right_full()
    f = blank()

    if mode == "take0":
        # f0: y=31'de uykulu çömelme, altında toplanan Cryo yıldız ışığı halkası
        for x in range(8, 24):
            if x % 2 == 0:
                put(f, x, 31, "HI" if 11 <= x <= 20 else "GL")
        put(f, 9, 30, "HC")
        put(f, 22, 30, "GL")
        f.alpha_composite(base_full.crop((0, 0, S, 26)), (0, 2))
        rect(f, 12, 27, 14, 30, "WH")
        rect(f, 17, 27, 19, 30, "WH")
        rect(f, 11, 31, 14, 31, "GD")
        put(f, 12, 31, "GL")
        rect(f, 17, 31, 20, 31, "GD")
        put(f, 18, 31, "GL")
        return f

    if mode == "take1":
        # f1: dizlerini çekip yükseliyor (y=27..29), altında toplanan altın-mavi yıldız ışığı!
        for x in range(8, 24):
            put(f, x, 30, "HI" if x % 3 == 0 else "HC")
        for x in range(10, 22, 2):
            put(f, x, 31, "GL")
        put(f, 7, 29, "GL")
        put(f, 24, 28, "GW")
        draw_layla_braid_cape_wave(f, 12, 12, 0, mode="float")
        head_body = close_eyes_layla(base_upper)
        f.alpha_composite(head_body, (0, 0))
        # Kıvrılan sevimli beyaz etek & altın terlikler
        rect(f, 12, 22, 21, 25, "WH")
        line(f, 12, 22, 12, 25, "WS")
        line(f, 21, 22, 21, 25, "WS")
        line(f, 13, 25, 21, 25, "GD")
        put(f, 14, 26, "GD")
        put(f, 15, 26, "GL")
        put(f, 19, 26, "GD")
        put(f, 20, 26, "GL")
        return f

    if mode == "float":
        # f2-f5: Huzurla uyuyarak bulut üstünde tam oturan GERÇEK Chiori-kalite Layla!
        # +1px aşağı kaydırma sayesinde altın terlikler tüm 4 karede pofuduk bulut tepesine (y=28..30) yaslanır!
        bob = [1, 0, 1, 1][phase_i]
        # 1) Arkaya dalgalanan gök mavisi örgü + yıldızlı koyu lacivert pelerin
        draw_layla_braid_cape_wave(f, 12, 12 + bob, phase_i, mode="float")

        # 2) Gerçek 3/4 sağa dönük kapüşonlu baş + altın şeritli ceket (gözler huzurla kapalı!)
        head_body = close_eyes_layla(base_upper)
        f.alpha_composite(head_body, (0, bob))

        # 3) Zarif kıvrık oturan beyaz etek (bulutun yumuşak tepesine y=29..30'da tam oturur!)
        ty = 22 + bob
        rect(f, 12, ty, 22, ty + 3, "WH")
        line(f, 12, ty, 12, ty + 3, "WS")
        line(f, 22, ty, 22, ty + 3, "WS")
        put(f, 22, ty, "OD")
        # Altın etek kenarı + gölge
        line(f, 12, ty + 3, 22, ty + 3, "GD")
        put(f, 13, ty + 3, "GL")
        put(f, 19, ty + 3, "GL")
        line(f, 12, ty + 4, 21, ty + 4, "WS")
        # Dizlerin üstüne yumuşakça dinlenen lacivert-altın kol
        draw_sleepy_arm_sleeve(f, 17, ty - 1, 21, ty + 1)
        # Kıvrık küçük altın terlikler
        put(f, 14, ty + 5, "GD")
        put(f, 15, ty + 5, "GL")
        put(f, 16, ty + 5, "GA")
        put(f, 19, ty + 5, "GD")
        put(f, 20, ty + 5, "GL")
        put(f, 21, ty + 5, "GA")
        put(f, 14, ty + 6, "OD")
        put(f, 15, ty + 6, "OD")
        put(f, 19, ty + 6, "OD")
        put(f, 20, ty + 6, "OD")

        # 4) Yörüngede dönen minik altın yıldızlar!
        orb = [
            [(26, 20), (5, 11), (22, 3)],
            [(27, 17), (4, 13), (24, 4)],
            [(26, 21), (6, 15), (20, 2)],
            [(25, 19), (5, 12), (23, 3)],
        ][phase_i]
        for idx_s, (sx, sy) in enumerate(orb):
            if idx_s == 0:
                star_twinkle(f, sx, sy, size=1 if phase_i % 2 == 0 else 0, core="GW", edge="GL")
            else:
                put(f, sx, sy, "GW" if (idx_s + phase_i) % 2 == 0 else "GL")
        return f

    if mode == "land0":
        # f6: zarif 2px incelmiş beyaz çoraplarla y=30'a açılış, altın yıldız tozu yana dağılıyor
        for sx, sy in [(6, 29), (8, 30), (24, 30), (26, 29)]:
            put(f, sx, sy, "GL" if sx < 16 else "HI")
        f.alpha_composite(base_full.crop((0, 0, S, 26)), (0, 0))
        rect(f, 13, 26, 14, 29, "WH")
        put(f, 13, 28, "WS")
        rect(f, 12, 30, 14, 30, "GD")
        put(f, 13, 30, "GL")
        rect(f, 17, 26, 18, 28, "WH")
        put(f, 18, 27, "WS")
        rect(f, 17, 29, 19, 29, "GD")
        put(f, 18, 29, "GL")
        return f

    # land1 (f7): y=31'de yumuşacık dik iniş, sönen minik altın parıltılar
    f7 = base_idle(0)
    star_twinkle(f7, 6, 29, size=0, core="GW", edge="GL")
    put(f7, 25, 30, "GL")
    put(f7, 26, 29, "HI")
    return f7


def add_float_z(im, phase_i, mirrored=False):
    """Z harfini ASLA ters çevirmeden doğru yönde üst köşeye çizer!"""
    if not mirrored:
        pos = [(25, 8), (26, 6), (25, 4), (26, 5)][phase_i]
    else:
        pos = [(3, 8), (2, 6), (3, 4), (2, 5)][phase_i]
    draw_z(im, pos[0], pos[1], col="HC", shadow="SP")


def make_float_rows():
    modes = [
        ("take0", 0),
        ("take1", 0),
        ("float", 0),
        ("float", 1),
        ("float", 2),
        ("float", 3),
        ("land0", 0),
        ("land1", 0),
    ]
    right_row = []
    left_row = []
    for k, (mode, ph) in enumerate(modes):
        base_r = draw_cloud_float_right(mode, ph)
        fr_r = base_r.copy()
        fr_l = base_r.transpose(Image.FLIP_LEFT_RIGHT)
        if mode == "float":
            add_float_z(fr_r, ph, mirrored=False)
            add_float_z(fr_l, ph, mirrored=True)
        right_row.append(fr_r)
        left_row.append(fr_l)
    return right_row, left_row


def build_rows():
    idle_frames = [raw_codex("01-Bekleme", i) for i in [0, 3, 5, 7, 9, 13]]
    run_right = [raw_codex("02-Saga-Yuru", i) for i in range(0, 16, 2)]
    run_left = [raw_codex("03-Sola-Yuru", i) for i in range(0, 16, 2)]
    wave = make_wave_row()
    jump = make_jump_row()
    sit = make_sit_row()
    talk = make_talk_row()
    play = make_play_row()
    think = make_think_row()
    doll = make_doll_rows()
    dash = make_dash_row()
    float_r, float_l = make_float_rows()

    return [
        idle_frames,   # 0: Idle (6)
        run_right,     # 1: RunRight (8)
        run_left,      # 2: RunLeft (8)
        wave,          # 3: Wave (4)
        jump,          # 4: Jump (5)
        sit,           # 5: Sit (8)
        talk,          # 6: Talk (6)
        play,          # 7: Play (6)
        think,         # 8: Think (6)
        doll[:8],      # 9: Doll üst (8)
        doll[8:],      # 10: Doll alt (8)
        dash,          # 11: Dash (8)
        float_r,       # 12: ClimbRight / Bulut Süzülüşü Sağa (8)
        float_l,       # 13: ClimbLeft / Bulut Süzülüşü Sola (8)
    ]


def main():
    rows = build_rows()
    assert len(rows) == 14
    sheet = Image.new("RGBA", (W * 8, H * len(rows)), (0, 0, 0, 0))
    for r, frames in enumerate(rows):
        for c, f in enumerate(frames):
            assert f.size == (S, S), (r, c, f.size)
            big = f.resize((S * ZOOM, S * ZOOM), Image.NEAREST)
            sheet.paste(big, (c * W, r * H + FOOT - big.height))

    OUT.mkdir(parents=True, exist_ok=True)
    sheet.save(OUT / "spritesheet.png", optimize=True)
    pet = {
        "id": "layla",
        "displayName": "Layla",
        "personality": "drowsy",
        "spritesheetPath": "spritesheet.png",
        "license": "unspecified",
        "rise": "cloud",
        "climb": True,
    }
    (OUT / "pet.json").write_text(json.dumps(pet, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print("Layla tamam:", sheet.size, [len(r) for r in rows])


if __name__ == "__main__":
    main()
