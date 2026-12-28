"""Linux programını sanal ekranda dener: linux_dene.py <program> <resim klasörü>

Gerekenler: Xvfb, openbox, picom, xterm, ImageMagick (import) ve python3-xlib.
Saydamlık sağlayan birleştirici varken ve yokken ayrı ayrı çalışır.
"""
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from Xlib import XK, X, display, protocol
from Xlib.ext import shape, xtest

PROGRAM, KLASOR = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
KLASOR.mkdir(parents=True, exist_ok=True)
hatalar = []


def denetle(ad, tamam, ek=""):
    print(("TAMAM  " if tamam else "HATA   ") + ad, ek, flush=True)
    if not tamam:
        hatalar.append(ad)


def bekle(kosul, sure=5.0):
    son = time.time() + sure
    while time.time() < son:
        deger = kosul()
        if deger:
            return deger
        time.sleep(0.05)
    return None


class Deneme:
    def __init__(self, no, birlestirici):
        self.ad = "saydam" if birlestirici else "duz"
        self.env = dict(os.environ, DISPLAY=f":{no}", XDG_DATA_HOME=tempfile.mkdtemp(), XDG_CONFIG_HOME=tempfile.mkdtemp())
        self.env.pop("WAYLAND_DISPLAY", None)
        if not birlestirici:
            # Durum kaydı; menünün odak kaybında kapanmasını kapattığı için yalnız birinde.
            self.env["KARAKTER_DENEME"] = str(KLASOR / "duz-kayit.txt")
        self.surecler = []
        self.ac("Xvfb", f":{no}", "-screen", "0", "1280x800x24", "-nolisten", "tcp")
        self.d = bekle(self.baglan, 10)
        self.kok = self.d.screen().root
        self.ac("openbox")
        if birlestirici:
            self.ac("picom", "--backend", "xrender", "--config", "/dev/null")
        subprocess.run(["xsetroot", "-solid", "#6fa8c8"], env=self.env, check=False)
        self.ac("xterm", "-geometry", "80x20+300+380", "-e", "sleep 300")
        time.sleep(1.5)

    def baglan(self):
        try:
            return display.Display(self.env["DISPLAY"])
        except Exception:
            return None

    def ac(self, *komut):
        p = subprocess.Popen(komut, env=self.env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        self.surecler.append(p)
        return p

    def pencereler(self):
        """Programın ekranda görünen pencereleri, en alttan üste."""
        out = []

        def gez(w, derin):
            for c in w.query_tree().children:
                try:
                    a, sinif, g = c.get_attributes(), c.get_wm_class(), c.get_geometry()
                    if sinif and sinif[0] == "chibit" and a.map_state == X.IsViewable:
                        y = c.translate_coords(self.kok, 0, 0)
                        out.append((c, -y.x, -y.y, g.width, g.height, bool(a.override_redirect)))
                    elif derin:
                        gez(c, derin - 1)
                except Exception:
                    pass

        gez(self.kok, 2)
        return out

    def karakter(self):
        """Tıklanabilen, yöneticisiz pencere."""
        for p in self.pencereler():
            if p[5] and p[3] > 40 and shape.get_rectangles(p[0], shape.SK.Input).rectangles:
                return p
        return None

    def menu(self):
        return next((p for p in self.pencereler() if not p[5]), None)

    def komut(self, no):
        sahip = self.d.get_selection_owner(self.d.intern_atom("_CHIBIT_TEK"))
        tur = self.d.intern_atom("_CHIBIT_KOMUT")
        olay = protocol.event.ClientMessage(window=sahip, client_type=tur, data=(32, [no, 0, 0, 0, 0]))
        sahip.send_event(olay, event_mask=0)
        self.d.flush()

    def fare(self, x, y, dugme=None, bas=True):
        xtest.fake_input(self.d, X.MotionNotify, x=int(x), y=int(y))
        if dugme:
            xtest.fake_input(self.d, X.ButtonPress if bas else X.ButtonRelease, dugme)
        self.d.sync()

    def tus(self, ad):
        kod = self.d.keysym_to_keycode(XK.string_to_keysym(ad))
        xtest.fake_input(self.d, X.KeyPress, kod)
        xtest.fake_input(self.d, X.KeyRelease, kod)
        self.d.sync()

    def resim(self, ad):
        subprocess.run(["import", "-window", "root", str(KLASOR / f"{self.ad}-{ad}.png")], env=self.env, check=False)

    def govde(self, p):
        """Karakterin dolu bir noktası: girdi alanındaki en geniş parçanın ortası."""
        parcalar = shape.get_rectangles(p[0], shape.SK.Input).rectangles
        r = max(parcalar, key=lambda r: r.width * r.height)
        return p[1] + r.x + r.width // 2, p[2] + r.y + r.height // 2

    def ayak(self, p):
        """Girdi alanının alt kenarı."""
        return p[2] + max(r.y + r.height for r in shape.get_rectangles(p[0], shape.SK.Input).rectangles)

    def yetenekler(self):
        """Yukarıdaki imleci herkes kendi yoluyla yakalar; Skirk topu keser; uyurken üç harf çıkar."""
        for i, ad in enumerate(["chiori", "layla", "nilou", "saber", "skirk"]):
            self.komut(100 + i)
            self.fare(640, 780)
            time.sleep(2)
            hedef = (560 + 40 * i, 150)
            self.fare(*hedef)
            self.komut(6)
            time.sleep(1.4)
            self.resim(f"8-{ad}-yolda")

            def ulasti():
                p = self.karakter()
                if not p:
                    return False
                x, y = self.govde(p)
                return abs(x - hedef[0]) < 110 and abs(y - hedef[1]) < 110

            denetle(f"{self.ad}: {ad} yukarıdaki imlece ulaştı", bool(bekle(ulasti, 14)))
            self.resim(f"8-{ad}-yakaladi")
            self.fare(1200, 780)
            # Havadayken ayaklar 275'te; pencerenin üstü 380, zemin 800.
            indi = bekle(lambda: (p := self.karakter()) and self.ayak(p) > 345, 10)
            denetle(f"{self.ad}: {ad} yere indi", bool(indi))

        self.komut(24)
        kucuk = lambda: sum(p[3] <= 80 and p[4] <= 80 for p in self.pencereler()) >= 2
        denetle(f"{self.ad}: Skirk topu ikiye kesti", bool(bekle(kucuk, 20)))
        self.resim("9-kesik-top")
        self.komut(9)
        time.sleep(5)
        self.resim("9-uyku")
        self.komut(9)
        time.sleep(1)

    def calistir(self):
        hata = open(KLASOR / f"{self.ad}-hata.txt", "w")
        p = subprocess.Popen([PROGRAM], env=self.env, stderr=hata)
        acildi = time.time()
        self.surecler.append(p)
        k = bekle(self.karakter, 15)
        denetle(f"{self.ad}: karakter göründü", k is not None, k and k[1:5])
        if not k:
            return
        time.sleep(2)
        self.resim("1-acilis")

        ikinci = subprocess.run([PROGRAM], env=self.env, timeout=10)
        denetle(f"{self.ad}: ikinci kopya kapandı, ilki açık", ikinci.returncode == 0 and p.poll() is None)

        for i, ad in enumerate(["chiori", "layla", "nilou", "saber", "skirk"]):
            self.komut(100 + i)
            time.sleep(1.2)
            denetle(f"{self.ad}: {ad} ekranda", self.karakter() is not None)
            self.resim(f"2-{ad}")
        self.komut(102)
        time.sleep(0.5)
        self.komut(28)
        time.sleep(3)
        self.resim("3-dans")
        self.komut(103)
        time.sleep(1)
        self.resim("3-selam")
        if self.ad == "saydam":
            self.yetenekler()
        self.komut(102)
        time.sleep(0.5)
        # Sohbet aracı seçimi kaydedilir; bu makinede Codex olmadığı menüde yazar.
        self.komut(41)
        ayar = Path(self.env["XDG_DATA_HOME"], "chibit/ayarlar.json")
        denetle(f"{self.ad}: sohbet aracı kaydedildi", bool(bekle(lambda: ayar.is_file() and '"codex"' in ayar.read_text(), 3)))

        # Sürükle ve bırak: yukarı taşınır, bırakınca altındaki pencerenin üstüne iner.
        k = self.karakter()
        x, y = self.govde(k)
        self.fare(x, y, 1)
        for i in range(20):
            self.fare(x + (640 - x) * i / 19, y + (200 - y) * i / 19)
            time.sleep(0.02)
        time.sleep(0.4)
        havada = self.karakter()
        # Baştan pencerenin üstünde olabilir; yükselmesine değil, imlecin yanına gelmesine bakılır.
        tasindi = (havada is not None and abs(havada[1] + havada[3] / 2 - 640) < 40 and havada[2] < 200 < havada[2] + havada[4]
                   and abs(havada[1] - k[1]) + abs(havada[2] - k[2]) > 40)
        denetle(f"{self.ad}: fareyle taşındı", tasindi, (k[1:5], havada and havada[1:5]))
        self.resim("4-tutulurken")
        self.fare(640, 200, 1, False)
        indi = bekle(lambda: (q := self.karakter()) and q[2] > havada[2] + 30, 6)
        denetle(f"{self.ad}: bırakınca indi", bool(indi))
        time.sleep(1.5)
        self.resim("5-indi")

        # Menü: sağ tıkla açılır, yazı alır, Escape ile kapanır.
        self.komut(9)
        time.sleep(2)
        for _ in range(4):
            x, y = self.govde(self.karakter())
            self.fare(x, y, 3)
            self.fare(x, y, 3, False)
            if bekle(self.menu, 1.5):
                break
        denetle(f"{self.ad}: menü açıldı", self.menu() is not None)
        time.sleep(0.8)
        for harf in "merhaba":
            self.tus(harf)
        time.sleep(0.6)
        self.resim("6-menu")
        self.tus("Escape")
        denetle(f"{self.ad}: Escape menüyü kapattı", bool(bekle(lambda: self.menu() is None, 3)))

        # Uyandırılıp çağrılınca pencereden iner ve yürür; o sırada işlemci ve bellek.
        print(f"       {self.ad}: uyandırma {time.time() - acildi:.1f}. saniyede", flush=True)
        self.komut(9)
        time.sleep(1)
        self.fare(1200, 780)
        self.komut(6)
        once, t = self.islemci(p.pid), time.time()
        yerler = set()
        while time.time() - t < 10:
            q = self.karakter()
            if q:
                yerler.add((q[1], q[2]))
            time.sleep(0.2)
        yuk = (self.islemci(p.pid) - once) / (time.time() - t) * 100
        print(f"       {self.ad}: tek çekirdeğin %{yuk:.1f}'i, {self.bellek(p.pid)} MB, {len(yerler)} ayrı yer", flush=True)
        denetle(f"{self.ad}: çağrılınca geldi", len(yerler) > 5)
        self.resim("7-gezerken")

        # İmleç uzaklaşır uzaklaşmaz çağrılır: eski yerine bakıp olduğu yerde kalmamalı.
        gelen = 0
        for _ in range(8):
            q = self.karakter()
            orta = q[1] + q[3] / 2
            self.fare(orta, q[2] + q[4] / 2)
            time.sleep(1.1)
            self.fare(1200 if orta < 640 else 80, 780)
            self.komut(6)
            gelen += bool(bekle(lambda: (r := self.karakter()) and abs(r[1] + r[3] / 2 - orta) > 80, 3))
            time.sleep(1.5)
        denetle(f"{self.ad}: her çağrılışta geldi", gelen == 8, f"{gelen}/8")

        self.komut(3)
        denetle(f"{self.ad}: gizlendi", bool(bekle(lambda: self.karakter() is None, 3)))
        self.komut(31)
        denetle(f"{self.ad}: geri geldi", bool(bekle(self.karakter, 4)))
        self.komut(4)
        giris = Path(self.env["XDG_CONFIG_HOME"], "autostart/chibit.desktop")
        denetle(f"{self.ad}: açılış kaydı yazıldı", bool(bekle(giris.is_file, 3)))
        self.komut(4)
        denetle(f"{self.ad}: açılış kaydı silindi", bool(bekle(lambda: not giris.exists(), 3)))
        self.komut(5)
        try:
            denetle(f"{self.ad}: temiz kapandı", p.wait(8) == 0)
        except subprocess.TimeoutExpired:
            denetle(f"{self.ad}: temiz kapandı", False)

    @staticmethod
    def islemci(pid):
        alan = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
        return (int(alan[11]) + int(alan[12])) / os.sysconf("SC_CLK_TCK")

    @staticmethod
    def bellek(pid):
        satir = next(s for s in Path(f"/proc/{pid}/status").read_text().splitlines() if s.startswith("VmRSS"))
        return int(satir.split()[1]) // 1024

    def bitir(self):
        for p in reversed(self.surecler):
            p.kill()
            p.wait()


if __name__ == "__main__":
    for no, birlestirici in [(91, True), (92, False)]:
        deneme = Deneme(no, birlestirici)
        try:
            deneme.calistir()
        except Exception as e:
            denetle(f"{deneme.ad}: deneme yarıda kaldı", False, repr(e))
        finally:
            deneme.bitir()
    print("hata:", len(hatalar))
    sys.exit(bool(hatalar))
