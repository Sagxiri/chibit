"""Skirk kare sayfasını Chiori tasarım diliyle yükseltir ve 14 satırlık spritesheet.png üretir.

Satır sırası src/types.rs içindeki Anim ile aynıdır (1536x2912, 8 sütun, 14 satır, hücre 192x208, ZOOM=6):
  0  Idle       (6)  - Soğuk, vakur bekleyiş, hafif saç/pelerin salınımı, sakin göz kırpma
  1  RunRight   (8)  - Ölçülü 3/4 sağa yürüyüş, net koyu çivit siluet
  2  RunLeft    (8)  - Ölçülü 3/4 sola yürüyüş
  3  Wave       (4)  - Soğuk baş selamı, tek eldivenli el kalkışı, buz-mavi parıltı
  4  Jump       (5)  - Zahmetsiz Hiçlik dikey süzülüş sıçraması
  5  Sit        (8)  - y=31 zeminine oturan Hiçlik Kristali üstünde dinlenme (3-7 gözler kapalı)
  6  Talk       (6)  - Sakin, kısa el hareketleriyle konuşma
  7  Play       (6)  - Çift Hiçlik Bıçağı (koyu çivit + elektrik camgöbeği) çevirme
  8  Think      (6)  - Kollar kavuşuk / el çenede soğuk taktik düşünce, yan bakış
  9  Doll      (16)  - 9-10. satırlar: Hiçlik Uzay Yarığı (yar 0-4, açık yarık 5-12, çıkış 13-15)
 11  Dash       (8)  - Sağa bakan keskin bıçak hamlesi ve camgöbeği hilal kesişi
 12  ClimbRight (8)  - El çizimi Hiçlik Uçuşu (sağa 3/4): kalkış 0-1, döngü 2-5, iniş 6-7
 13  ClimbLeft  (8)  - El çizimi Hiçlik Uçuşu (sola 3/4 ayna)

Kullanım:
  python -I araclar/skirk_sayfa.py [Kareler_klasörü] [karakter/skirk]
"""
import json
import math
import sys
from pathlib import Path

from PIL import Image

DEFAULT_SRC = Path("Kareler")
DEFAULT_OUT = Path(__file__).resolve().parent.parent / "karakter" / "skirk"

SRC = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_SRC
OUT = Path(sys.argv[2]) if len(sys.argv) > 2 else DEFAULT_OUT

W, H, FOOT, ZOOM = 192, 208, 203, 6
S = 32  # Mantıksal tuval 32x32, y=31 zemin


def hx(s):
    s = s.lstrip("#")
    return (int(s[0:2], 16), int(s[2:4], 16), int(s[4:6], 16), 255)


# Harmonious 21-color Chiori-grade Skirk palette
P = {
    "W": "#fffaff",   # saf gümüş parlaklık
    "S1": "#ececff",  # gümüş saç/pelerin ana ton
    "S2": "#c9cef4",  # soğuk gümüş ara ton
    "S3": "#9b9fda",  # lavanta-gümüş gölge
    "S4": "#757ac0",  # derin gümüş gölge
    "OH": "#5c62a6",  # üst/aydınlık kontur (periwinkle-indigo)
    "OM": "#3c3f7a",  # ana dış hat / derin çivit-mor gölge
    "OD": "#252041",  # en koyu hiçlik alt gölgesi / çizme / alt kenar
    "VD": "#120d26",  # yarık içi derin uzay boşluğu
    "NV": "#2b2b61",  # koyu lacivert bodysuit
    "NM": "#4a4f98",  # lacivert ara ton
    "RB": "#4353cb",  # kraliyet Hiçlik mavisi
    "PB": "#708df7",  # parlak mavi vurgu
    "VL": "#ad9dfb",  # açık mor aura
    "VP": "#7252db",  # derin elektrik mor
    "CY": "#41d3ff",  # elektrik camgöbeği
    "CI": "#b0f6ff",  # buz-camgöbeği çekirdek parlaklık
    "SK": "#ffdfca",  # ten
    "SS": "#f2b49e",  # ten gölgesi
    "BL": "#ffacb9",  # yumuşak yanak allığı
    "EY": "#390f2d",  # koyu mürdüm 1x2 göz / kapalı göz çizgisi
    "GD": "#ffe097",  # altın toka parlak
    "GS": "#c78d58",  # altın toka gölge
}
PC = {k: hx(v) for k, v in P.items()}
HAIR_LIGHT = {PC["W"][:3], PC["S1"][:3], PC["S2"][:3], PC["S3"][:3]}
SKIN_SET = {PC["SK"][:3], PC["SS"][:3], PC["BL"][:3]}
ACCENT_PROTECT = {
    PC["EY"][:3], PC["BL"][:3], PC["SK"][:3], PC["SS"][:3],
    PC["CY"][:3], PC["CI"][:3], PC["GD"][:3], PC["GS"][:3],
    PC["RB"][:3], PC["PB"][:3], PC["VP"][:3], PC["VL"][:3],
    PC["NV"][:3], PC["OD"][:3], PC["VD"][:3],
}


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
            if ch != "." and ch != " ":
                put(im, x0 + dx, y0 + dy, cmap[ch])


def shift_im(im, dx, dy):
    out = blank()
    out.paste(im, (dx, dy))
    return out


def line(im, x0, y0, x1, y1, col):
    steps = max(abs(x1 - x0), abs(y1 - y0), 1)
    for i in range(steps + 1):
        t = i / steps
        put(im, round(x0 + (x1 - x0) * t), round(y0 + (y1 - y0) * t), col)


def rect(im, x0, y0, x1, y1, col):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            put(im, x, y, col)


def ellipse_ring(im, cx, cy, rx, ry, col, fill=None, phase=0.0, gaps=0.0):
    for y in range(max(0, int(cy - ry - 1)), min(S, int(cy + ry + 2))):
        for x in range(max(0, int(cx - rx - 1)), min(S, int(cx + rx + 2))):
            nx = (x - cx) / max(rx, 0.1)
            ny = (y - cy) / max(ry, 0.1)
            d = nx * nx + ny * ny
            if fill is not None and d < 0.72:
                put(im, x, y, fill)
            elif 0.68 <= d <= 1.32:
                if gaps > 0:
                    ang = math.atan2(ny, nx) + phase
                    if math.sin(ang * 3.0) < -gaps:
                        continue
                put(im, x, y, col)


def sparkle(im, cx, cy, core="CI", edge="CY", size=1):
    put(im, cx, cy, core)
    if size >= 1:
        for dx, dy in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
            put(im, cx + dx, cy + dy, edge)
    if size >= 2:
        for dx, dy in [(-2, 0), (2, 0), (0, -2), (0, 2)]:
            put(im, cx + dx, cy + dy, edge)


def calm_eyes(im):
    """Codex pembe göz alt pikselini koyu mürdüm (#390f2d) yapar ve düz çizgi gözü temizler."""
    p = im.load()
    dark = PC["EY"][:3]
    pink = (0xE5, 0x47, 0x6E)
    at = lambda x, y: p[x, y][:3] if 0 <= x < im.width and 0 <= y < im.height and p[x, y][3] else None
    spots = [(x, y) for y in range(im.height) for x in range(im.width) if at(x, y) == dark]
    for x, y in spots:
        if at(x, y + 1) == pink:
            p[x, y + 1] = PC["EY"]
        elif at(x - 1, y + 1) == at(x + 1, y + 1) == dark != at(x, y + 1):
            p[x, y], p[x, y + 1] = p[x, y + 1], p[x, y]
    return im


def remove_stray_pixels(im):
    """Gövdeye bağlı olmayan tekil kopuk gürültü piksellerini temizler (büyük efektleri korur)."""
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
    for comp in parts:
        if len(comp) == 1 and largest > 40:
            cx, cy = comp[0]
            col = p[cx, cy][:3]
            # Sadece soluk saç/pelerin kopuk tozlarını sil; bilinçli camgöbeği/altın parıltıyı koru
            if col in HAIR_LIGHT or col == PC["S4"][:3]:
                p[cx, cy] = (0, 0, 0, 0)
    return im


def enhance_contrast(im, protect_cyan=True):
    """Gümüş saç, pelerin ve kollara soğuk çivit/mor kontur ve alt gölge verir (açık/koyu zeminde net)."""
    src = im.copy()
    sp = src.load()
    out = im.copy()
    op = out.load()

    def alpha(x, y):
        if 0 <= x < S and 0 <= y < S:
            return sp[x, y][3]
        return 0

    def rgb(x, y):
        if 0 <= x < S and 0 <= y < S and sp[x, y][3] > 0:
            return sp[x, y][:3]
        return None

    for y in range(S):
        for x in range(S):
            r, g, b, a = sp[x, y]
            if a == 0:
                continue
            c = (r, g, b)
            if protect_cyan and c in (PC["CY"][:3], PC["CI"][:3]):
                continue
            if c in SKIN_SET or c == PC["EY"][:3] or c in (PC["GD"][:3], PC["GS"][:3]):
                continue

            empty_u = alpha(x, y - 1) == 0
            empty_d = alpha(x, y + 1) == 0
            empty_l = alpha(x - 1, y) == 0
            empty_r = alpha(x + 1, y) == 0
            is_edge = empty_u or empty_d or empty_l or empty_r

            # Ten üstündeki/yanındaki açık gümüş saç uçlarına yumuşak derinlik
            near_skin = any(rgb(x + dx, y + dy) in SKIN_SET for dx, dy in [(-1, 0), (1, 0), (0, 1)])

            if c in HAIR_LIGHT:
                if is_edge:
                    # İnce alt pelerin/saç uçları ve alt kenarlar -> en net koyu çivit/mor kontur
                    if empty_d and y >= 17:
                        op[x, y] = PC["OD"] if c in (PC["S3"][:3], PC["S2"][:3]) else PC["OM"]
                    elif empty_d:
                        op[x, y] = PC["OM"]
                    elif empty_u and y <= 4 and not (empty_l or empty_r):
                        op[x, y] = PC["OH"]
                    elif empty_l or empty_r:
                        # Üst taç kenarı periwinkle-indigo, yan/alt saç ve pelerin kenarı derin çivit
                        op[x, y] = PC["OH"] if y <= 5 else PC["OM"]
                    elif empty_u:
                        op[x, y] = PC["OH"] if y <= 14 else PC["OM"]
                else:
                    # İç saç derinliği: koyu alt uç ve perçem gölgesi
                    if near_skin and c in (PC["S1"][:3], PC["S2"][:3]):
                        op[x, y] = PC["S3"] if c == PC["S1"][:3] else PC["S4"]
                    elif near_skin and c == PC["W"][:3]:
                        op[x, y] = PC["S2"]
                    elif c == PC["S3"][:3] and y >= 22:
                        op[x, y] = PC["OH"]
                    elif c == PC["S2"][:3] and y >= 23 and alpha(x, y + 1) == 0:
                        op[x, y] = PC["OM"]
            elif c == PC["S4"][:3]:
                if empty_d or (y >= 20 and (empty_l or empty_r)):
                    op[x, y] = PC["OM"]
                elif y >= 24 and empty_d:
                    op[x, y] = PC["OD"]
            elif c == PC["NM"][:3] and y >= 26 and empty_d:
                op[x, y] = PC["OD"]

    # Yüz/gözün keskinliği bozulmasın, çizmeler y=31'de koyu ve sağlam kalsın
    return remove_stray_pixels(out)


def close_eyes_on(im, eye_y=11, eye_xs=(12, 17)):
    """Açık 1x2 gözleri (#390f2d) sakin kapalı düz kirpik çizgisine çevirir."""
    out = im.copy()
    p = out.load()
    # Önce mevcut yüz bölgesindeki göz piksellerini bul
    dark = PC["EY"][:3]
    found = [(x, y) for y in range(7, 17) for x in range(8, 25) if p[x, y][3] > 0 and p[x, y][:3] == dark]
    if found:
        # Her x sütunu için göz çiftini bul ve alt pikseli koruyup üstü ten rengine çevir
        by_x = {}
        for x, y in found:
            by_x.setdefault(x, []).append(y)
        for x, ys in by_x.items():
            ys.sort()
            if len(ys) >= 2:
                for y in ys[:-1]:
                    p[x, y] = PC["SK"]
                ly = ys[-1]
                p[x, ly] = PC["EY"]
                # Yatay kapalı çizgiyi içe doğru 1 piksel uzat (yüz ten rengindeyse)
                nx = x + 1 if x < 15 else x - 1
                if 0 <= nx < S and p[nx, ly][:3] in SKIN_SET:
                    p[nx, ly] = PC["EY"]
    else:
        for ex in eye_xs:
            put(out, ex, eye_y, "SK")
            put(out, ex, eye_y + 1, "EY")
            put(out, ex + 1, eye_y + 1, "EY")
    return out


def half_blink_on(im):
    """Yarı kapalı soğuk göz (sadece üst piksel ten rengine çevrilir)."""
    out = im.copy()
    p = out.load()
    dark = PC["EY"][:3]
    found = [(x, y) for y in range(7, 17) for x in range(8, 25) if p[x, y][3] > 0 and p[x, y][:3] == dark]
    by_x = {}
    for x, y in found:
        by_x.setdefault(x, []).append(y)
    for x, ys in by_x.items():
        if len(ys) >= 2:
            p[x, min(ys)] = PC["SK"]
    return out


def shift_eyes(im, dx=0, dy=0):
    """Bakış yönünü 1 piksel kaydırır (Think yan bakış için)."""
    out = im.copy()
    p = out.load()
    dark = PC["EY"][:3]
    found = [(x, y) for y in range(8, 16) for x in range(9, 24) if p[x, y][3] > 0 and p[x, y][:3] == dark]
    if not found:
        return out
    for x, y in found:
        p[x, y] = PC["SK"]
    for x, y in found:
        nx, ny = x + dx, y + dy
        if 0 <= nx < S and 0 <= ny < S:
            if p[nx, ny][:3] in SKIN_SET or p[nx, ny][:3] == dark:
                p[nx, ny] = PC["EY"]
            else:
                p[x, y] = PC["EY"]
    return out


def recolor_arm_clear_right(im, x_start=21, y_start=19, y_end=25):
    """Sağ kol/ön kol piksellerini temizler (el kaldırma / bıçak / düşünme pozları için)."""
    out = im.copy()
    p = out.load()
    for y in range(y_start, y_end + 1):
        for x in range(x_start, 27):
            # Saç/pelerin alt uçlarını (x>=25) veya gövde ortasını bozmamak için dikkatli temizlik
            if x >= 22 and y <= 24:
                c = p[x, y][:3]
                if c in (PC["NV"][:3], PC["NM"][:3], PC["OD"][:3], PC["RB"][:3], PC["PB"][:3], PC["S4"][:3], PC["SK"][:3], PC["OM"][:3]):
                    p[x, y] = (0, 0, 0, 0)
    return out


# ---------- Codex yükleyici ----------
meta = json.loads((SRC / "kareler.json").read_text(encoding="utf-8"))
strips = {}


def raw_frame(name, i):
    assert i < meta["clips"][name]["count"], (name, i)
    if name not in strips:
        strips[name] = Image.open(SRC / f"{name}.png").convert("RGBA")
    x, y = (i % 8) * S, (i // 8) * S
    im = strips[name].crop((x, y, x + S, y + S))
    return calm_eyes(im)


def base_idle(i=0):
    return enhance_contrast(raw_frame("03-Bekleme", i))


# ---------- El çizimi kare üreticileri ----------

def make_wave_row():
    """Satır 3: Soğuk, vakur baş selamı + tek eldivenli el kalkışı ve buz-mavi parıltı."""
    idle0 = base_idle(0)
    # Kaldırılmış sağ el + koyu çivit eldiven (y=15..20)
    frames = []
    # f0: sakin bekleyiş
    frames.append(idle0.copy())

    def raised_hand(pose_lvl, nod_dy=0, blink=False, glint=0):
        f = base_idle(0)
        if nod_dy:
            # Sadece baş üst kısmını (y<=15) yumuşak 1px eğ
            head = f.crop((0, 0, S, 16))
            body = f.crop((0, 16, S, S))
            f = blank()
            f.paste(body, (0, 16))
            f.paste(head, (0, nod_dy), head)
        # Sağ ön kolu kaldır (x=21..25)
        for y in range(20, 24):
            for x in range(22, 25):
                if get_rgb(f, x, y) in (PC["NV"][:3], PC["NM"][:3], PC["OD"][:3], PC["RB"][:3], PC["PB"][:3]):
                    put(f, x, y, (0, 0, 0, 0))
        if pose_lvl == 1:
            # Göğüs hizasında sakin kalkış
            line(f, 21, 20, 24, 18, "OM")
            put(f, 22, 20, "S2")
            put(f, 23, 19, "S1")
            put(f, 24, 18, "NV")
            put(f, 25, 17, "OD")
            put(f, 25, 18, "RB")
        elif pose_lvl == 2:
            # Omuz hizasında açık eldivenli el + buz-mavi elmas parıltı
            line(f, 21, 20, 24, 17, "OM")
            put(f, 22, 19, "S2")
            put(f, 23, 18, "S1")
            put(f, 24, 17, "NV")
            put(f, 25, 16, "OD")
            put(f, 26, 15, "OD")
            put(f, 25, 17, "RB")
            put(f, 26, 16, "PB")
        if blink:
            f = half_blink_on(f)
        if glint == 1:
            sparkle(f, 27, 13, "CI", "CY", size=1)
        elif glint == 2:
            sparkle(f, 27, 12, "CI", "CY", size=1)
            put(f, 26, 13, "VL")
            put(f, 28, 11, "W")
        elif glint == -1:
            put(f, 26, 14, "CY")
        return f

    frames.append(raised_hand(1, nod_dy=0, blink=False, glint=-1))
    frames.append(raised_hand(2, nod_dy=1, blink=True, glint=2))
    frames.append(raised_hand(1, nod_dy=0, blink=False, glint=1))
    return frames


def make_jump_row():
    """Satır 4: Zahmetsiz Hiçlik dikey süzülüş sıçraması (5 kare)."""
    idle0 = base_idle(0)
    frames = []

    # f0: hafif hazırlık çömelmesi, y=31 sağlam, ayak altında beliren camgöbeği halka
    f0 = blank()
    upper = idle0.crop((0, 0, S, 27))
    legs = idle0.crop((0, 27, S, 32))
    f0.paste(legs, (0, 27))
    f0.alpha_composite(upper, (0, 1))
    # Altına sönük mor-camgöbeği hazırlık parıltısı
    for x in range(9, 22):
        if get_rgb(f0, x, 31) is None:
            put(f0, x, 31, "VP" if x in (10, 15, 16, 20) else "CY" if x in (11, 19) else "OM")
    frames.append(f0)

    # f1: yükseliş (y-2), çizmeler hafif bükülmüş, altta çiçeklenen halka
    f1 = blank()
    ellipse_ring(f1, 15.5, 30, 6.5, 1.3, "CY", fill="VP")
    put(f1, 11, 30, "CI")
    put(f1, 20, 30, "CI")
    body1 = shift_im(idle0.crop((0, 0, S, 30)), 0, -2)
    f1.alpha_composite(body1)
    # Aşağı uzanan çizmeler (uçları y=29)
    for lx in (12, 18):
        rect(f1, lx, 27, lx + 1, 28, "NV")
        put(f1, lx, 29, "OD")
        put(f1, lx + 1, 29, "OM")
    frames.append(f1)

    # f2: tepe noktasında zarif havada asılı kalış (y-4, sağ diz hafif kıvrık, saç/pelerin açılmış)
    f2 = blank()
    ellipse_ring(f2, 15.5, 30.2, 8.2, 1.4, "CY", fill="VP", gaps=0.2, phase=0.4)
    put(f2, 9, 29, "VL")
    put(f2, 22, 29, "CI")
    put(f2, 15, 31, "CI")
    put(f2, 16, 31, "CI")
    upper2 = shift_im(idle0.crop((0, 0, S, 26)), 0, -4)
    f2.alpha_composite(upper2)
    # Açılmış saç/pelerin uçları
    line(f2, 6, 20, 4, 24, "OM")
    line(f2, 7, 20, 5, 23, "S2")
    line(f2, 25, 20, 27, 24, "OM")
    line(f2, 24, 20, 26, 23, "S2")
    # Sol bacak zarifçe uzamış, sağ diz hafif bükülü
    rect(f2, 11, 22, 13, 25, "NV")
    put(f2, 11, 25, "RB")
    put(f2, 12, 26, "OD")
    put(f2, 12, 27, "OM")
    rect(f2, 17, 22, 19, 24, "NV")
    put(f2, 18, 24, "RB")
    put(f2, 19, 24, "OD")
    put(f2, 19, 25, "OM")
    sparkle(f2, 8, 27, "CI", "CY", size=0)
    sparkle(f2, 24, 26, "CI", "VL", size=0)
    frames.append(f2)

    # f3: süzülerek iniş (y-2)
    f3 = blank()
    ellipse_ring(f3, 15.5, 30.2, 5.2, 1.1, "VP")
    put(f3, 12, 30, "CY")
    put(f3, 19, 30, "CY")
    body3 = shift_im(idle0.crop((0, 0, S, 30)), 0, -1)
    f3.alpha_composite(body3)
    for lx in (12, 18):
        put(f3, lx, 28, "NV")
        put(f3, lx, 29, "OD")
        put(f3, lx + 1, 29, "OD")
    frames.append(f3)

    # f4: sakin ve sağlam iniş (y=31), dağılan küçük kıvılcımlar
    f4 = idle0.copy()
    put(f4, 8, 30, "CY")
    put(f4, 7, 29, "VL")
    put(f4, 23, 30, "CY")
    put(f4, 24, 29, "CI")
    put(f4, 9, 31, "VP")
    put(f4, 22, 31, "VP")
    return [f0, f1, f2, f3, f4]


def draw_crystal_cluster(im, height_level=3, pulse=0):
    """y=31 zeminine sapasağlam oturan, sivri yüzeyli koyu-mor ve elektrik-camgöbeği Hiçlik Kristali."""
    vein = ["CY", "CI", "VL", "CY", "CI"][pulse % 5]
    edge = ["CI", "CY", "CY", "VL", "CY"][pulse % 5]
    cmap = {
        "d": "OD", "m": "OM", "v": "VP", "r": "RB",
        "l": "VL", "c": vein, "i": edge, "w": "W",
    }
    if height_level == 1:
        rows = [
            ".......i.........",
            "......cvd...i....",
            "...i.dmvcm.cvd...",
            "..dmdvvvvdmvvmd..",
        ]
        stamp(im, 7, 28, rows, cmap)
    elif height_level == 2:
        rows = [
            ".....i............",
            "....cvd.......i...",
            "...dmvcm..i..cvd..",
            "..dmvvcd.cvdmvvmd.",
            ".dmmvrvdmvvcmvrvd.",
            ".dmdmvrvcvvrmrvmd.",
            ".ddddmmmmmmmmmddd.",
        ]
        stamp(im, 6, 25, rows, cmap)
    else:
        # Görkemli, sivri fasetli, İKİ yanda da seçilen kristal koltuğu (y=31 düz sağlam taban!)
        rows = [
            "...i......................",
            "..cvd................i....",
            ".dwvcm..............cvd...",
            ".dmvcm.............dmvcm..",
            "dmvvclm...i...i...dmvcvmd.",
            "dmmvcvdm.cvdmcvd.dmvvclmd.",
            "dmmvvvcdmvcvdvvcdmmvvcvmd.",
            "dmmvrvrmvvcrvrvrmvvrmrvmd.",
            "dmdmmvvrmrmvmrmrmvrmmmddd.",
            ".dddddmmmmmmmmmmmmmdddd...",
        ]
        stamp(im, 3, 22, rows, cmap)
        # Zeminde kesintisiz koyu-mor ve camgöbeği destek temeli
        for x in range(4, 26):
            if get_rgb(im, x, 31) is None:
                put(im, x, 31, "OD" if x in (4, 25) else "OM" if x % 3 == 0 else "VP")
        if pulse % 2 == 0:
            sparkle(im, 5, 21, "CI", "CY", size=0)
            put(im, 25, 23, "CY")
        else:
            put(im, 6, 20, "CY")
            sparkle(im, 24, 22, "CI", "VL", size=0)


def make_sit_row():
    """Satır 5: y=31'e sapasağlam oturan sivri Hiçlik Kristali üstünde zarif dinlenme.
    NOT: panel.rs portre göz kırpma karesi olarak Sit[3]'ü kullanır -> baş hizası Idle[0]'a çok yakın ve gözler kapalı!
    """
    idle0 = base_idle(0)
    frames = []

    # f0: ayakta, yanında kristal filizleniyor (y=31)
    f0 = blank()
    draw_crystal_cluster(f0, height_level=1, pulse=0)
    f0.alpha_composite(idle0)
    frames.append(f0)

    # f1: hafif eğilerek kristalin büyümesini izliyor (y=31) — paste y=26 düzeltildi!
    f1 = blank()
    draw_crystal_cluster(f1, height_level=2, pulse=1)
    body1 = blank()
    body1.paste(idle0.crop((0, 26, S, 32)), (0, 26))
    body1.alpha_composite(idle0.crop((0, 0, S, 26)), (0, 1))
    f1.alpha_composite(half_blink_on(body1))
    frames.append(f1)

    def seated_pose(pulse, closed=True, sway=0):
        f = blank()
        draw_crystal_cluster(f, height_level=3, pulse=pulse)
        # Üst gövde/baş: Idle[0]'dan sadece +2px aşağıda (panel portresiyle kusursuz uyum!)
        head_torso = idle0.crop((0, 0, S, 22))
        head_torso = close_eyes_on(head_torso) if closed else half_blink_on(head_torso)
        f.alpha_composite(head_torso, (0, 2))
        # Sağ saç ucunda nazik nefes salınımı
        if sway != 0:
            put(f, 24 + sway, 23, "OM")
            put(f, 23 + sway, 22, "S2")
        # Kristal yüzeyine net oturan etek/kalça kenarı (keskin gümüş-mor ayrım!)
        rect(f, 11, 24, 20, 25, "RB")
        line(f, 11, 24, 20, 24, "PB")
        put(f, 15, 24, "W")
        put(f, 16, 24, "CY")
        line(f, 10, 25, 21, 25, "OD")
        # Sağda yere düz basan kalın çizme (y=31!), solda kristal önüne kıvrılmış destekli çizme (y=31!)
        # Orta kristal yüzeyinde parlak faset damarı (çizmelerin arasında boşluk yerine ışıldayan kristal!)
        put(f, 15, 27, "VP")
        put(f, 16, 27, "CY" if pulse % 2 == 0 else "VL")
        put(f, 15, 28, "CY" if pulse % 2 == 1 else "RB")
        put(f, 16, 28, "CI" if pulse % 3 == 0 else "VP")
        put(f, 15, 29, "RB")
        put(f, 16, 29, "VP")
        put(f, 15, 30, "VP")
        put(f, 16, 30, "RB")
        rect(f, 17, 26, 19, 30, "NV")
        put(f, 17, 27, "RB")
        put(f, 19, 26, "OM")
        rect(f, 17, 31, 20, 31, "OD")
        put(f, 19, 31, "OM")
        rect(f, 12, 26, 14, 30, "NV")
        put(f, 13, 27, "RB")
        put(f, 12, 26, "OM")
        rect(f, 11, 31, 14, 31, "OD")
        put(f, 12, 31, "OM")
        # İki yanda sarkan sivri parlayan kristal uçlarını öne çıkar (koltuk okunaklılığı!)
        put(f, 5, 24, "CI" if pulse % 2 == 0 else "CY")
        put(f, 6, 25, "CY")
        put(f, 24, 25, "CI" if pulse % 2 == 1 else "CY")
        put(f, 25, 26, "CY")
        return f

    frames.append(seated_pose(2, closed=False, sway=0))
    for k, (p_idx, sw) in enumerate([(0, 0), (1, 1), (2, 1), (3, 0), (4, 0)]):
        fr = seated_pose(p_idx, closed=True, sway=sw)
        sy = 19 - (k % 3) * 2
        put(fr, 4 + (k % 2), sy, "CY" if k % 2 == 0 else "VL")
        if k in (1, 3):
            put(fr, 5 + (k % 2), sy - 1, "CI")
        frames.append(fr)
    return frames


def make_talk_row():
    """Satır 6: Sakin, ölçülü el hareketleri ile konuşma (6 kare)."""
    frames = []
    specs = [
        (0, 0, False, 0),
        (1, 0, False, 1),
        (2, 0, False, 2),
        (1, 1, False, 1),
        (2, 0, True, 0),
        (0, 0, False, 0),
    ]
    for g, head_dx, blink, orb in specs:
        f = base_idle(0)
        if head_dx:
            head = f.crop((0, 0, S, 15))
            body = f.crop((0, 15, S, S))
            f = blank()
            f.paste(body, (0, 15))
            f.paste(head, (head_dx, 0), head)
        if blink:
            f = half_blink_on(f)
        if g > 0:
            # Sağ eli açıklayıcı biçimde öne/yana kaldır
            for y in range(20, 24):
                for x in range(22, 25):
                    if get_rgb(f, x, y) in (PC["NV"][:3], PC["NM"][:3], PC["OD"][:3], PC["RB"][:3]):
                        put(f, x, y, (0, 0, 0, 0))
            if g == 1:
                line(f, 21, 20, 24, 19, "OM")
                put(f, 23, 19, "S1")
                put(f, 24, 18, "NV")
                put(f, 25, 18, "OD")
            else:
                line(f, 21, 20, 25, 17, "OM")
                put(f, 22, 19, "S2")
                put(f, 23, 18, "S1")
                put(f, 24, 17, "NV")
                put(f, 25, 16, "OD")
                put(f, 26, 16, "RB")
        if orb == 1:
            put(f, 26, 15, "CY")
        elif orb == 2:
            sparkle(f, 27, 14, "CI", "CY", size=0)
        frames.append(f)
    return frames


def draw_void_blade(im, x0, y0, x1, y1, bright=False):
    """Kalınlığı ve kontrastı net Hiçlik bıçağı (koyu çivit gövde + elektrik camgöbeği keskin kenar)."""
    steps = max(abs(x1 - x0), abs(y1 - y0), 1)
    dx = (x1 - x0) / steps
    dy = (y1 - y0) / steps
    # Kabza
    put(im, x0, y0, "OD")
    put(im, round(x0 + dy), round(y0 - dx), "VP")
    put(im, round(x0 - dy), round(y0 + dx), "VP")
    for i in range(1, steps + 1):
        t = i / steps
        bx = round(x0 + (x1 - x0) * t)
        by = round(y0 + (y1 - y0) * t)
        # Dış elektrik kenar, iç beyaz-camgöbeği çekirdek, gölge taban
        core = "CI" if (bright or t > 0.45) else "CY"
        put(im, bx, by, core)
        if i < steps:
            nx, ny = round(bx - dy), round(by + dx)
            px, py = round(bx + dy), round(by - dx)
            put(im, nx, ny, "CY" if t > 0.25 else "VP")
            if i <= steps - 2:
                put(im, px, py, "OD" if t < 0.5 else "OM")


def draw_arc(im, cx, cy, r, a0, a1, col_outer="CY", col_core="CI"):
    steps = 16
    for i in range(steps + 1):
        ang = a0 + (a1 - a0) * (i / steps)
        x = round(cx + math.cos(ang) * r)
        y = round(cy + math.sin(ang) * r)
        put(im, x, y, col_core if 0.25 < i / steps < 0.8 else col_outer)
        if 0.2 < i / steps < 0.85:
            x2 = round(cx + math.cos(ang) * (r - 1.0))
            y2 = round(cy + math.sin(ang) * (r - 1.0))
            put(im, x2, y2, "VP" if i % 2 == 0 else col_outer)


def make_play_row():
    """Satır 7: Çift Hiçlik Bıçağı çağırma ve çevirme (6 kare)."""
    # Geniş, kararlı savaş duruşu (y=31 sağlam)
    stance0 = base_idle(0)
    # Bacakları 1px dışa açarak sağlam dövüş duruşu oluştur
    stance = blank()
    stance.paste(stance0.crop((0, 0, S, 26)), (0, 0))
    left_leg = stance0.crop((10, 26, 16, 32))
    right_leg = stance0.crop((16, 26, 22, 32))
    stance.paste(left_leg, (9, 26))
    stance.paste(right_leg, (17, 26))
    # Sağ ve sol kalça arası birleşim dolgusu
    rect(stance, 14, 25, 17, 26, "NV")
    put(stance, 15, 25, "RB")
    put(stance, 16, 25, "PB")

    frames = []
    # f0: çağırma pozu, iki elde mor-camgöbeği kabza kıvılcımları
    f0 = stance.copy()
    sparkle(f0, 7, 22, "CI", "VP", size=0)
    sparkle(f0, 24, 22, "CI", "CY", size=0)
    frames.append(f0)

    # f1: çift bıçak çapraz aşağı-sol ve yukarı-sağ ateşlenir
    f1 = stance.copy()
    draw_void_blade(f1, 8, 22, 2, 27, bright=False)
    draw_void_blade(f1, 23, 21, 29, 14, bright=True)
    frames.append(f1)

    # f2: geniş sağ üst hilal kesişi + sol bıçak ters alçak savurma
    f2 = stance.copy()
    draw_arc(f2, 22, 18, 8.2, -1.35, 0.55, "CY", "CI")
    draw_void_blade(f2, 23, 20, 30, 16, bright=True)
    draw_void_blade(f2, 8, 21, 2, 18, bright=False)
    sparkle(f2, 29, 12, "CI", "CY", size=0)
    frames.append(f2)

    # f3: ters dönme — sol yüksek bıçak kesişi + sağ alçak ters kesiş
    f3 = stance.copy()
    draw_arc(f3, 9, 18, 8.0, math.pi - 0.55, math.pi + 1.35, "CY", "CI")
    draw_void_blade(f3, 8, 20, 1, 14, bright=True)
    draw_void_blade(f3, 23, 22, 30, 26, bright=False)
    sparkle(f3, 2, 13, "CI", "VP", size=0)
    frames.append(f3)

    # f4: göğüs önünde çapraz X-gard parıltısı
    f4 = stance.copy()
    draw_void_blade(f4, 12, 21, 22, 14, bright=True)
    draw_void_blade(f4, 19, 21, 9, 14, bright=True)
    sparkle(f4, 16, 17, "W", "CY", size=1)
    frames.append(f4)

    # f5: bıçaklar yanlara zarifçe iner, sönen enerji
    f5 = stance.copy()
    draw_void_blade(f5, 8, 22, 4, 27, bright=False)
    draw_void_blade(f5, 23, 22, 27, 27, bright=False)
    put(f5, 3, 28, "CY")
    put(f5, 28, 28, "VL")
    frames.append(f5)
    return frames


def make_think_row():
    """Satır 8: Kollar kavuşuk / el çenede soğuk taktik düşünce ve yan bakış (6 kare)."""
    def crossed_arms(im):
        # Göğüs hizasında koyu lacivert + gümüş kenarlı kavuşuk kollar
        rect(im, 10, 19, 21, 21, "NV")
        line(im, 10, 19, 21, 19, "OM")
        line(im, 11, 20, 19, 20, "S2")
        line(im, 12, 21, 20, 21, "OD")
        put(im, 15, 20, "RB")
        put(im, 16, 20, "GD")
        put(im, 10, 20, "OD")
        put(im, 21, 20, "OD")

    def hand_chin(im):
        # Sol kol belde çapraz, sağ kalın ön kol çene altına kıvrık (temiz okunaklı siluet!)
        rect(im, 10, 19, 17, 21, "NV")
        line(im, 10, 19, 17, 19, "OM")
        line(im, 11, 20, 16, 20, "S2")
        line(im, 10, 21, 17, 21, "OD")
        # Sağ kol dirsekten çeneye yükseliyor
        rect(im, 18, 19, 21, 21, "S1")
        line(im, 21, 18, 21, 21, "OM")
        rect(im, 17, 16, 19, 18, "NV")
        put(im, 18, 17, "S2")
        put(im, 17, 15, "OD")
        put(im, 18, 15, "OD")
        put(im, 19, 15, "RB")

    frames = []
    # f0: kollar kavuşuk, sağa sakin bakış
    f0 = shift_eyes(base_idle(0), dx=1, dy=0)
    crossed_arms(f0)
    frames.append(f0)

    # f1: sağ el çeneye kalkıyor, sağ-yukarı bakış
    f1 = shift_eyes(base_idle(0), dx=1, dy=-1)
    hand_chin(f1)
    frames.append(f1)

    # f2: el çenede, üstte beliren ince camgöbeği taktik yıldız/rün
    f2 = shift_eyes(base_idle(0), dx=1, dy=-1)
    hand_chin(f2)
    put(f2, 26, 6, "CY")
    put(f2, 26, 5, "CI")
    frames.append(f2)

    # f3: sakin kapalı gözle derin düşünce
    f3 = close_eyes_on(base_idle(0))
    hand_chin(f3)
    sparkle(f3, 26, 6, "CI", "CY", size=0)
    frames.append(f3)

    # f4: anlama/çözüm — gözler açık, parlak rün parlaması
    f4 = shift_eyes(base_idle(0), dx=0, dy=0)
    hand_chin(f4)
    sparkle(f4, 26, 5, "W", "CY", size=1)
    frames.append(f4)

    # f5: el sakinçe kavuşuk kollara iner
    f5 = base_idle(0)
    crossed_arms(f5)
    put(f5, 26, 5, "VL")
    frames.append(f5)
    return frames


def draw_space_rift(im, cx, cy, half_len, half_thick, angle=-0.26, phase=0):
    """Koyu uzay çekirdekli, elektrik-mor/camgöbeği çatlaklı görkemli Hiçlik Uzay Yarığı."""
    ca, sa = math.cos(angle), math.sin(angle)
    for y in range(S):
        for x in range(S):
            dx, dy = x - cx, y - cy
            # Döndürülmüş yarık ekseni
            u = dx * ca + dy * sa
            v = -dx * sa + dy * ca
            if abs(u) > half_len + 2.5:
                continue
            un = abs(u) / max(half_len, 0.5)
            # Badem / keskin yarık profili
            env = (1.0 - un * un) ** 0.85 if un < 1.0 else 0.0
            # Hafif titreşen kenar çentikleri
            jag = 0.55 * math.sin(u * 1.45 + phase * 1.2)
            w_here = half_thick * env + (0.6 if env > 0.2 else 0.0)
            av = abs(v + jag * 0.25)
            if env > 0.0 and av <= w_here * 0.58:
                # Derin uzay içi ve yıldız benekleri
                if ((x * 7 + y * 13 + phase * 3) % 19 == 0) and av < w_here * 0.4:
                    put(im, x, y, "W" if (x + phase) % 2 == 0 else "CI")
                else:
                    put(im, x, y, "VD" if av < w_here * 0.35 else "OD")
            elif env > 0.0 and av <= w_here * 0.92:
                put(im, x, y, "VP" if (int(u + phase) % 3 != 0) else "RB")
            elif env > 0.0 and av <= w_here * 1.28:
                put(im, x, y, "CY" if (int(u * 2 + phase) % 3 != 0) else "CI")
            elif un < 1.12 and av <= 0.75:
                # Keskin uç parlamaları
                put(im, x, y, "CI" if un < 1.04 else "CY")
    # Yarığın etrafında temiz, kopuk olmayan hafif aura kıvılcımları
    for k in range(4):
        ang = phase * 0.7 + k * (math.pi / 2)
        sx = round(cx + math.cos(ang) * (half_len * 0.65))
        sy = round(cy + math.sin(ang) * (half_thick + 3.2))
        put(im, sx, sy, "CI" if k % 2 == 0 else "VL")


def dissolve_into_rift(base_im, phase_k):
    """phase_k: 0 (başlangıç) .. 1 (neredeyse tamamen soğurulmuş). Temiz girdap daralması — yatay çizgi gürültüsü yok!"""
    out = blank()
    p = base_im.load()
    cx, cy = 15.5, 16.5
    sx = max(0.28, 1.0 - phase_k * 0.72)
    sy = max(0.22, 1.0 - phase_k * 0.78)
    for y in range(S):
        for x in range(S):
            src_x = round(cx + (x - cx) / sx)
            src_y = round(cy + (y - cy) / sy)
            if 0 <= src_x < S and 0 <= src_y < S:
                r, g, b, a = p[src_x, src_y]
                if a > 0:
                    dist = math.hypot((x - cx) / 7.5, (y - cy) / 5.5)
                    if phase_k > 0.65:
                        put(out, x, y, "CI" if dist < 0.45 else "VL" if dist < 0.85 else "VP")
                    elif dist > 1.05:
                        put(out, x, y, "VL" if (x + y) % 2 == 0 else "CY")
                    else:
                        put(out, x, y, (r, g, b, a))
    return out


def make_doll_rows():
    """Satır 9-10 (16 kare): Görkemli Hiçlik Uzay Yarığı (0-4 açıp girer, 5-12 yarık, 13-15 çıkar)."""
    idle0 = base_idle(0)
    frames = []

    # 0: eldivenli sağ el merkeze yükselir
    f0 = idle0.copy()
    line(f0, 21, 20, 17, 17, "OM")
    put(f0, 16, 17, "OD")
    put(f0, 15, 17, "CY")
    frames.append(f0)

    # 1: havayı yararak camgöbeği kesiş başlatır
    f1 = blank()
    draw_space_rift(f1, 15.5, 16.5, 6.0, 0.8, angle=-0.28, phase=1)
    f1.alpha_composite(idle0)
    line(f1, 7, 19, 24, 14, "CY")
    put(f1, 15, 16, "CI")
    put(f1, 16, 16, "W")
    frames.append(f1)

    # 2: yarık arkasında genişler
    f2 = blank()
    draw_space_rift(f2, 15.5, 16.5, 11.0, 2.5, angle=-0.26, phase=2)
    f2.alpha_composite(idle0)
    frames.append(f2)

    # 3: Skirk temiz dikey Hiçlik şeritleriyle içeri çekilmeye başlar
    f3 = blank()
    draw_space_rift(f3, 15.5, 16.5, 12.0, 4.0, angle=-0.26, phase=3)
    f3.alpha_composite(dissolve_into_rift(idle0, 0.45))
    frames.append(f3)

    # 4: son siluet yarığa emilir
    f4 = blank()
    draw_space_rift(f4, 15.5, 16.5, 12.5, 5.2, angle=-0.26, phase=4)
    f4.alpha_composite(dissolve_into_rift(idle0, 0.85))
    frames.append(f4)

    # 5-11: Saf, görkemli, nabız gibi atan Hiçlik Uzay Yarığı (her kare >140 mantıksal piksel!)
    rift_sizes = [
        (12.5, 5.6, 5),
        (13.0, 6.3, 6),
        (13.2, 6.8, 7),
        (12.8, 6.2, 8),
        (13.4, 7.0, 9),
        (12.6, 6.0, 10),
        (12.0, 5.2, 11),
    ]
    for hl, ht, ph in rift_sizes:
        fr = blank()
        draw_space_rift(fr, 15.5, 16.5, hl, ht, angle=-0.24 + 0.03 * math.sin(ph), phase=ph)
        # İç çekirdeğe süzülen ekstra yıldız izi
        sparkle(fr, 15 + (ph % 3) - 1, 16, "W", "CI", size=0)
        frames.append(fr)

    # 12: parlak merkez patlaması ile Skirk beliriyor
    f12 = blank()
    draw_space_rift(f12, 15.5, 16.5, 12.2, 5.0, angle=-0.26, phase=12)
    f12.alpha_composite(dissolve_into_rift(idle0, 0.75))
    sparkle(f12, 15, 16, "W", "CI", size=2)
    frames.append(f12)

    # 13: yarık içinden zarifçe çıkış
    f13 = blank()
    draw_space_rift(f13, 15.5, 16.5, 11.2, 3.6, angle=-0.26, phase=13)
    f13.alpha_composite(dissolve_into_rift(idle0, 0.35))
    frames.append(f13)

    # 14: Skirk tamamen çıktı (y=31), arkasında kapanan camgöbeği yarık çizgisi
    f14 = blank()
    draw_space_rift(f14, 15.5, 16.5, 10.0, 1.5, angle=-0.26, phase=14)
    f14.alpha_composite(idle0)
    frames.append(f14)

    # 15: sakin bitiş, son kıvılcımlar sönüyor
    f15 = idle0.copy()
    put(f15, 6, 20, "CY")
    put(f15, 25, 14, "VL")
    put(f15, 24, 13, "CI")
    frames.append(f15)

    return frames


def run_right_upper(body_cut_y=24):
    """Skirk'ün GERÇEK Chiori kalitesindeki 3/4 sağa dönük RunRight[2] baş+gövde+pelerin parçası!"""
    return enhance_contrast(raw_frame("01-Saga-Yurume", 2)).crop((0, 0, S, body_cut_y))


def run_right_full():
    return enhance_contrast(raw_frame("01-Saga-Yurume", 0))


def shear_forward(im, pivot_y=22, slope=0.14):
    """Kareyi üst kısma doğru yumuşak biçimde öne (sağa) eğer (pürüzsüz uçuş / hamle dinamiği)."""
    out = blank()
    p = im.load()
    for y in range(im.height):
        dx = round((pivot_y - y) * slope)
        for x in range(im.width):
            px = p[x, y]
            if px[3] > 0 and 0 <= x + dx < S:
                out.putpixel((x + dx, y), px)
    return out


def strip_back_hair_tail(im, max_x=11, min_y=13):
    """Sinüzoidal yeni saç/pelerin dalgasını eklemeden önce eski arka kuyruğu temizler."""
    out = im.copy()
    p = out.load()
    for y in range(min_y, out.height):
        for x in range(0, min(max_x, out.width)):
            p[x, y] = (0, 0, 0, 0)
    return out


def draw_lush_hair_cape_wave(im, anchor_x, anchor_y, phase_i, mode="fly"):
    """Skirk'ün GERÇEK gümüş saçına ve omuz/etek çizgisine kesintisiz bağlanan kalın 4 karelik sinüzoidal saç + pelerin!"""
    ang_h = phase_i * (math.pi / 2.0)
    ang_c = (phase_i - 1) * (math.pi / 2.0)
    length_h = 14 if mode == "fly" else 12
    length_c = 11 if mode == "fly" else 9

    # Koyu çivit Hiçlik pelerini (kökten geniş başlayıp zarifçe incelen, asla ince çubuk gibi görünmez!)
    for i in range(length_c):
        t = i / max(length_c - 1, 1)
        xx = anchor_x + 3 - i
        if xx < 0:
            continue
        yc = anchor_y + 8.6 + t * 4.2 + math.sin(ang_c - t * 3.2) * (0.65 + 1.0 * t)
        half = max(0.7, 2.3 * (1.0 - 0.52 * t))
        y0, y1 = round(yc - half), round(yc + half)
        for yy in range(y0, y1 + 1):
            if yy == y1:
                put(im, xx, yy, "OD")
            elif yy == y0:
                put(im, xx, yy, "OM")
            elif i < 4:
                put(im, xx, yy, "NV" if yy > y0 else "S2")
            elif i < 7:
                put(im, xx, yy, "RB" if (yy + phase_i) % 2 == 0 else "NV")
            else:
                put(im, xx, yy, "VP" if (yy + i) % 2 == 0 else "RB")

    # Gür, katmanlı gümüş saç kurdelesi (kökü anchor_x+3'te başın içine yumuşak bağlanır!)
    for i in range(length_h):
        t = i / max(length_h - 1, 1)
        xx = anchor_x + 3 - i
        if xx < 0:
            continue
        yc = anchor_y + 1.2 + t * 3.6 + math.sin(ang_h - t * 3.8) * (0.7 + 1.25 * t)
        half = max(0.8, 3.6 * (1.0 - 0.65 * t))
        y0, y1 = round(yc - half), round(yc + half)
        for yy in range(y0, y1 + 1):
            if yy == y0:
                put(im, xx, yy, "OH" if i < 7 else "OM")
            elif yy == y1:
                put(im, xx, yy, "OM" if i < 9 else "OD")
            elif yy == y0 + 1 and i < 6:
                put(im, xx, yy, "W")
            elif yy <= round(yc):
                put(im, xx, yy, "S1" if i < 8 else "S2")
            else:
                put(im, xx, yy, "S2" if i < 7 else "S3")


def draw_thick_leg(im, x0, y0, x1, y1, knee_col="RB"):
    """Çubuk bacak ASLA yok! En az 2-3px kalınlığında, Chiori/RunRight uyumlu koyu çivit çizme."""
    steps = max(abs(x1 - x0), abs(y1 - y0), 1)
    for i in range(steps + 1):
        t = i / steps
        bx = round(x0 + (x1 - x0) * t)
        by = round(y0 + (y1 - y0) * t)
        put(im, bx, by, "NV" if t < 0.72 else "OD")
        put(im, bx + 1, by, "OM" if t < 0.72 else "OD")
        if 0.35 <= t <= 0.55:
            put(im, bx, by, knee_col)
        if t < 0.25:
            put(im, bx - 1, by, "OD")
    # Çizme burnu / taban kalınlığı
    put(im, x1, y1, "OD")
    put(im, x1 + 1, y1, "OD")
    put(im, x1 + 2, y1, "OM")


def draw_thick_arm(im, x0, y0, x1, y1, glove_col="OD"):
    """2px kalınlığında gümüş manşetli, koyu eldivenli kol."""
    steps = max(abs(x1 - x0), abs(y1 - y0), 1)
    for i in range(steps + 1):
        t = i / steps
        ax = round(x0 + (x1 - x0) * t)
        ay = round(y0 + (y1 - y0) * t)
        if t < 0.55:
            put(im, ax, ay, "S1")
            put(im, ax, ay + 1, "OM")
        elif t < 0.8:
            put(im, ax, ay, "NV")
            put(im, ax, ay + 1, "OD")
        else:
            put(im, ax, ay, glove_col)
            put(im, ax, ay + 1, "RB")


def make_dash_row():
    """Satır 11: Skirk'ün GERÇEK Chiori kalitesindeki 3/4 sağa dönük RunRight gövdesiyle keskin Hiçlik bıçak hamlesi!"""
    base_upper = strip_back_hair_tail(run_right_upper(23), max_x=11, min_y=12)
    base_full = run_right_full()
    frames = []

    def dash_frame(mode, phase_i=0):
        if mode == "prep":
            f = blank()
            f.alpha_composite(base_full, (-1, 1))
            # Yere basan güçlü çizme kontrolü
            rect(f, 11, 31, 14, 31, "OD")
            rect(f, 18, 31, 22, 31, "OD")
            draw_void_blade(f, 11, 23, 3, 20, bright=False)
            sparkle(f, 10, 23, "CI", "CY", size=0)
            return f

        if mode == "recover":
            f = base_full.copy()
            draw_void_blade(f, 22, 22, 28, 27, bright=False)
            return f

        if mode == "end":
            f = base_idle(0)
            sparkle(f, 25, 22, "CI", "CY", size=0)
            return f

        # Atılım çekirdeği: gerçek RunRight[2] üst gövde + öne eğim + kalın bacaklar + gür dalgalanan saç!
        f = blank()
        body = shear_forward(base_upper, pivot_y=21, slope=0.18 if mode in ("lunge", "slash", "follow") else 0.10)
        dy_body = 2 if mode in ("lunge", "slash") else 1
        dx_body = 1 if mode in ("lunge", "slash", "follow") else 0
        # Arkaya akan gür saç & pelerin
        draw_lush_hair_cape_wave(f, 12 + dx_body, 11 + dy_body, phase_i, mode="dash")
        # Kalın bacaklar (y=31'de sağlam duruş!)
        if mode in ("lunge", "slash", "follow"):
            draw_thick_leg(f, 14 + dx_body, 22 + dy_body, 6, 31, knee_col="RB")
            draw_thick_leg(f, 19 + dx_body, 22 + dy_body, 22 + dx_body, 31, knee_col="PB")
        else:
            draw_thick_leg(f, 14, 22, 11, 31, knee_col="RB")
            draw_thick_leg(f, 19, 22, 21, 31, knee_col="PB")
        f.alpha_composite(body, (dx_body, dy_body))
        # Ön kol ve Hiçlik bıçağı
        if mode == "launch":
            draw_thick_arm(f, 19, 19, 23, 17)
            draw_void_blade(f, 24, 17, 30, 12, bright=True)
        elif mode == "lunge":
            draw_thick_arm(f, 20, 20, 24, 19)
            draw_void_blade(f, 25, 19, 31, 18, bright=True)
            draw_arc(f, 20, 19, 9.2, -0.85, 0.72, "CY", "CI")
        elif mode == "slash":
            draw_thick_arm(f, 20, 20, 24, 21)
            draw_void_blade(f, 25, 21, 31, 25, bright=True)
            draw_arc(f, 20, 19, 10.2, -1.15, 0.92, "CY", "CI")
            draw_arc(f, 18, 19, 8.2, -0.95, 0.55, "VP", "CY")
            sparkle(f, 30, 18, "W", "CY", size=0)
        elif mode == "follow":
            draw_thick_arm(f, 20, 20, 24, 22)
            draw_void_blade(f, 25, 22, 30, 24, bright=False)
            draw_arc(f, 18, 19, 8.8, -0.7, 0.45, "VP", "CY")
            put(f, 2, 21, "CY")
            put(f, 4, 23, "VL")
        elif mode == "brake":
            draw_thick_arm(f, 19, 19, 23, 21)
            draw_void_blade(f, 24, 21, 28, 25, bright=False)
            put(f, 7, 30, "CY")
            put(f, 5, 29, "VL")
        return f

    frames.append(dash_frame("prep", 0))
    frames.append(dash_frame("launch", 1))
    frames.append(dash_frame("lunge", 2))
    frames.append(dash_frame("slash", 3))
    frames.append(dash_frame("follow", 0))
    frames.append(dash_frame("brake", 1))
    frames.append(dash_frame("recover", 2))
    frames.append(dash_frame("end", 3))
    return frames


def draw_flight_frame(mode, phase_i=0):
    """Satır 12 (ClimbRight): Skirk'ün GERÇEK Chiori kalitesindeki 3/4 RunRight gövdesiyle görkemli Hiçlik Uçuşu!
    Sıfır çubuk bacak, sıfır kopuk nokta, 100% bütünleşmiş sanat dili!
    """
    base_upper = strip_back_hair_tail(run_right_upper(23), max_x=11, min_y=12)
    base_full = run_right_full()
    f = blank()

    if mode == "take0":
        # f0: odaklanmış çömelme (gerçek RunRight gövde), altında çiçeklenen mor-camgöbeği yıldız halkası!
        ellipse_ring(f, 15.5, 30.2, 8.8, 1.5, "CY", fill="VP")
        put(f, 8, 30, "CI")
        put(f, 23, 30, "CI")
        f.alpha_composite(base_full.crop((0, 0, S, 26)), (0, 2))
        draw_thick_leg(f, 14, 25, 13, 31, knee_col="RB")
        draw_thick_leg(f, 18, 25, 19, 31, knee_col="PB")
        sparkle(f, 24, 21, "CI", "CY", size=0)
        return f

    if mode == "take1":
        # f1: yerden 3px süzülerek kalkış, parlayan çift halka, yukarı kalkmış zarif eldivenli el!
        ellipse_ring(f, 15.5, 29.8, 10.2, 1.8, "CY", fill="VP", gaps=0.1, phase=0.5)
        ellipse_ring(f, 15.5, 27.6, 6.8, 1.2, "CI", gaps=0.35, phase=1.2)
        for sx, sy in [(6, 26), (8, 23), (23, 25), (25, 22)]:
            put(f, sx, sy, "CY" if sx < 16 else "CI")
        body = shear_forward(base_upper, pivot_y=21, slope=0.06)
        draw_lush_hair_cape_wave(f, 12, 10, 0, mode="fly")
        # Yerden kesilmiş kalın çizmeler (uçları y=26..27)
        draw_thick_leg(f, 14, 21, 13, 27, knee_col="RB")
        draw_thick_leg(f, 19, 21, 20, 25, knee_col="PB")
        f.alpha_composite(body, (0, -1))
        draw_thick_arm(f, 20, 17, 24, 15)
        sparkle(f, 26, 13, "CI", "CY", size=0)
        return f

    if mode == "fly":
        # f2-f5: Görkemli 3/4 sağa açılı Hiçlik Uçuş döngüsü (gerçek Chiori kalitesindeki Skirk + sinüzoidal saç/pelerin + camgöbeği-mor enerji!)
        bob = [0, -1, 0, 1][phase_i]
        ang_p = phase_i * (math.pi / 2.0)

        # 1) Arkada kavisli akan yıldız tozu şeridi
        for i in range(9):
            t = i / 8.0
            sx = round(9 - t * 8.0)
            sy = round(23 + bob * 0.4 + math.sin(ang_p - t * 3.8) * 1.3 - t * 1.0)
            col = "CI" if i < 2 else "CY" if i < 5 else "VL"
            put(f, sx, sy, col)
            if i in (1, 4):
                put(f, sx + 1, sy + 2, "CY" if i == 1 else "VL")

        # 2) Gür, kalın, 4 karelik sinüzoidal gümüş saç & koyu-çivit pelerin!
        draw_lush_hair_cape_wave(f, 13, 10 + bob, phase_i, mode="fly")

        # 3) Zarif kalın çizmeler: ön/sağ diz hafif kıvrık, arka/sol bacak geriye-aşağı uzanmış!
        draw_thick_leg(f, 14, 22 + bob, 9, 27 + bob, knee_col="RB")
        draw_thick_leg(f, 19, 21 + bob, 17, 26 + bob, knee_col="PB")

        # 4) Gerçek Chiori kalitesindeki Skirk 3/4 baş + gümüş omuzlu ceket + altın toka!
        body = shear_forward(base_upper, pivot_y=20, slope=0.14)
        f.alpha_composite(body, (1, bob))

        # 5) Öne uzatılmış eldivenli el ve dans eden camgöbeği-mor Hiçlik enerjisi (wisp!)
        draw_thick_arm(f, 20, 18 + bob, 25, 16 + bob)
        wx, wy = 27, 15 + bob + round(math.sin(ang_p) * 0.7)
        sparkle(f, wx, wy, "CI", "CY", size=1)
        put(f, wx - 1, wy + (-1 if phase_i in (0, 1) else 1), "VL")
        put(f, min(31, wx + 1), max(0, wy - 2), "W" if phase_i % 2 == 0 else "CY")
        return f

    if mode == "land0":
        # f6: dikelerek yumuşak iniş (gerçek RunRight + bütün saç akışı — ASLA kopuk nokta yok!)
        ellipse_ring(f, 15.5, 30.2, 6.2, 1.1, "VP")
        put(f, 10, 30, "CY")
        put(f, 21, 30, "CY")
        body = shear_forward(base_upper, pivot_y=22, slope=0.03)
        draw_lush_hair_cape_wave(f, 12, 10, 2, mode="dash")
        draw_thick_leg(f, 14, 22, 13, 29, knee_col="RB")
        draw_thick_leg(f, 19, 22, 19, 28, knee_col="PB")
        f.alpha_composite(body, (0, 0))
        put(f, 24, 25, "CI")
        put(f, 7, 26, "VL")
        return f

    # land1 (f7): y=31'de vakur dik iniş!
    f7 = base_idle(0)
    put(f7, 7, 30, "CY")
    put(f7, 6, 29, "VL")
    put(f7, 24, 30, "CY")
    put(f7, 25, 29, "CI")
    put(f7, 9, 31, "VP")
    put(f7, 22, 31, "VP")
    return f7


def make_flight_right_row():
    return [
        draw_flight_frame("take0"),
        draw_flight_frame("take1"),
        draw_flight_frame("fly", 0),
        draw_flight_frame("fly", 1),
        draw_flight_frame("fly", 2),
        draw_flight_frame("fly", 3),
        draw_flight_frame("land0"),
        draw_flight_frame("land1"),
    ]


def build_rows():
    idle_frames = [enhance_contrast(raw_frame("03-Bekleme", i)) for i in [0, 2, 3, 5, 7, 9]]
    # Idle 4'te sakin göz kırpma garanti et
    idle_frames[4] = close_eyes_on(idle_frames[4])

    run_right = [enhance_contrast(raw_frame("01-Saga-Yurume", i)) for i in range(0, 16, 2)]
    run_left = [enhance_contrast(raw_frame("02-Sola-Yurume", i)) for i in range(0, 16, 2)]
    wave = make_wave_row()
    jump = make_jump_row()
    sit = make_sit_row()
    talk = make_talk_row()
    play = make_play_row()
    think = make_think_row()
    doll = make_doll_rows()
    dash = make_dash_row()
    flight_r = make_flight_right_row()
    flight_l = [fr.transpose(Image.FLIP_LEFT_RIGHT) for fr in flight_r]

    return [
        idle_frames,       # 0: Idle (6)
        run_right,         # 1: RunRight (8)
        run_left,          # 2: RunLeft (8)
        wave,              # 3: Wave (4)
        jump,              # 4: Jump (5)
        sit,               # 5: Sit (8)
        talk,              # 6: Talk (6)
        play,              # 7: Play (6)
        think,             # 8: Think (6)
        doll[:8],          # 9: Doll üst (8)
        doll[8:],          # 10: Doll alt (8)
        dash,              # 11: Dash (8)
        flight_r,          # 12: ClimbRight / Hiçlik Uçuşu Sağa (8)
        flight_l,          # 13: ClimbLeft / Hiçlik Uçuşu Sola (8)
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
        "id": "skirk",
        "displayName": "Skirk",
        "personality": "stern",
        "spritesheetPath": "spritesheet.png",
        "license": "unspecified",
        "rise": "glide",
        "climb": True,
    }
    (OUT / "pet.json").write_text(json.dumps(pet, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print("Skirk tamam:", sheet.size, [len(r) for r in rows])


if __name__ == "__main__":
    main()
