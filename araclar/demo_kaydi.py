"""README'deki tanıtım kaydını sanal ekranda çeker: demo_kaydi.py <program> <klasör>

Ekranda görünen karakterler ve menü, çalışan programın kendisidir. linux_dene.py
gereklerine ek olarak ffmpeg, tint2 ve python3-tk ister. Çıktı: demo.mkv ve
sahnelerin başlangıç ve bitiş saniyeleri (sahneler.json).
"""
import json
import os
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from linux_dene import KLASOR, PROGRAM, Deneme, bekle

EN, BOY, CUBUK = 900, 600, 36

PENCERE = """
import tkinter as tk
k = tk.Tk(); k.title("Notes"); k.geometry("380x170+70+320"); k.configure(bg="#fbfcff")
for i, satir in enumerate(["Today", "Water the plants", "Finish the report", "Call home"]):
    tk.Label(k, text=satir, bg="#fbfcff", fg="#1f2a4a", anchor="w",
             font=("Noto Sans", 13 if i else 15, "normal" if i else "bold")).pack(fill="x", padx=18, pady=(12 if not i else 3, 0))
k.mainloop()
"""

TINT2 = f"""
rounded = 0
border_width = 0
background_color = #1f2a4a 100
rounded = 3
border_width = 0
background_color = #3a4a78 100
panel_items = TC
panel_size = 100% {CUBUK}
panel_position = bottom center horizontal
panel_background_id = 1
panel_padding = 8 5 8
strut_policy = follow_size
wm_menu = 0
taskbar_mode = single_desktop
task_text = 1
task_icon = 0
task_centered = 1
task_maximum_size = 130 26
task_font = Noto Sans 9
task_font_color = #ffffff 100
task_background_id = 2
time1_format = 10:24
time1_font = Noto Sans Bold 9
clock_font_color = #ffffff 100
"""


class Kayit(Deneme):
    def __init__(self, no):
        self.ad = "demo"
        self.env = dict(os.environ, DISPLAY=f":{no}", XDG_DATA_HOME=tempfile.mkdtemp(), XDG_CONFIG_HOME=tempfile.mkdtemp())
        self.env.pop("WAYLAND_DISPLAY", None)
        self.surecler, self.sahneler = [], {}
        self.ac("Xvfb", f":{no}", "-screen", "0", f"{EN}x{BOY}x24", "-nolisten", "tcp")
        self.d = bekle(self.baglan, 10)
        self.kok = self.d.screen().root
        self.ac("openbox")
        # Kısmi yenileme sanal ekranda iz bırakıyor; her karede bütün ekran boyanır.
        birlestirici = Path(tempfile.mkdtemp(), "picom.conf")
        birlestirici.write_text('backend = "xrender";\nuse-damage = false;\nshadow = false;\nfading = false;\n')
        self.ac("picom", "--config", str(birlestirici))
        # Kök pencere rengini birleştirici bozmasın diye zemin de bir resimdir.
        subprocess.run(["convert", "-size", f"{EN}x{BOY}", "xc:#bfd9f2", "/tmp/zemin.png"], check=True)
        subprocess.run(["feh", "--no-fehbg", "--bg-fill", "/tmp/zemin.png"], env=self.env, check=False)
        ayar = Path(tempfile.mkdtemp(), "tint2rc")
        ayar.write_text(TINT2)
        self.ac("tint2", "-c", str(ayar))
        self.ac(sys.executable, "-c", PENCERE)
        time.sleep(2.5)

    def sahne(self, ad, sure, *komutlar):
        bas = time.time() - self.basladi
        for k in komutlar:
            self.komut(k)
        time.sleep(sure)
        self.sahneler[ad] = [round(bas, 2), round(time.time() - self.basladi, 2)]

    def kaydir(self, x0, y0, x1, y1, sure=0.5):
        adim = max(2, int(sure * 50))
        for i in range(1, adim + 1):
            k = i / adim
            k = k * k * (3 - 2 * k)
            self.fare(x0 + (x1 - x0) * k, y0 + (y1 - y0) * k)
            time.sleep(sure / adim)

    def pencereye_birak(self):
        """Tutup not penceresinin üstüne bırakır."""
        x, y = self.govde(self.karakter())
        self.fare(x, y, 1)
        time.sleep(0.15)
        self.kaydir(x, y, 250, 110, 0.7)
        time.sleep(0.5)
        self.fare(250, 110, 1, False)
        time.sleep(1.6)

    def calistir(self):
        kayit = subprocess.Popen(
            ["ffmpeg", "-y", "-loglevel", "error", "-f", "x11grab", "-framerate", "30", "-video_size", f"{EN}x{BOY}",
             "-i", self.env["DISPLAY"], "-c:v", "libx264rgb", "-qp", "0", "-preset", "ultrafast", str(KLASOR / "demo.mkv")],
            env=self.env, stdin=subprocess.DEVNULL)
        self.basladi = time.time()
        p = self.ac(str(PROGRAM))
        assert bekle(self.karakter, 15), "karakter görünmedi"
        self.fare(860, 90)
        time.sleep(2)

        self.fare(700, 520)
        self.sahne("yuru", 5, 6)

        for _ in range(4):
            x, y = self.govde(self.karakter())
            self.fare(x, y, 3)
            self.fare(x, y, 3, False)
            if bekle(self.menu, 1.5):
                break
        self.sahne("menu", 2.5)
        self.resim("menu")
        self.tus("Escape")
        time.sleep(1)

        for no, ad in [(104, "skirk"), (101, "layla"), (102, "nilou"), (103, "saber"), (100, "chiori")]:
            self.fare(860, 90)
            self.sahne(f"{ad}-gelis", 3.5, no)
            bas = time.time() - self.basladi
            self.pencereye_birak()
            self.kaydir(250, 110, 640, 520, 0.6)
            self.komut(6)
            time.sleep(6)
            self.resim(f"{ad}-inis")
            self.sahneler[f"{ad}-inis"] = [round(bas, 2), round(time.time() - self.basladi, 2)]
            self.fare(860, 90)
            self.sahne(f"{ad}-gosteri", 6, 28 if ad == "nilou" else 32)
            if ad in ("skirk", "saber"):
                self.sahne(f"{ad}-antrenman", 4.5, 29)

        self.komut(5)
        p.wait(8)
        kayit.send_signal(signal.SIGINT)
        kayit.wait(30)
        (KLASOR / "sahneler.json").write_text(json.dumps(self.sahneler, indent=1))
        print(json.dumps(self.sahneler, indent=1))


kayit = Kayit(95)
try:
    kayit.calistir()
finally:
    kayit.bitir()