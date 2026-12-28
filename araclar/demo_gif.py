"""demo_kaydi.py kaydından README'deki GIF'i keser: demo_gif.py <kayıt klasörü>

ffmpeg ister. Görüntüye dokunulmaz; yalnız sahneler seçilip arka arkaya eklenir.
"""
import json
import subprocess
import sys
from pathlib import Path

HEDEF = Path(__file__).resolve().parent.parent / "belgeler" / "gorsel" / "demo.gif"
FPS = 15

# (sahne, sahne başından kaç saniye sonra, kaç saniye)
KESITLER = [
    ("yuru", 0.4, 3.6),
    ("menu", 0.3, 2.2),
    ("skirk-inis", 1.8, 5.2),
    ("skirk-antrenman", 0.2, 2.6),
    ("layla-inis", 1.6, 4.6),
    ("nilou-gosteri", 0.6, 3.6),
    ("saber-antrenman", 0.2, 2.8),
    ("chiori-gosteri", 0.4, 2.8),
]


def main(klasor):
    sahneler = json.loads((klasor / "sahneler.json").read_text(encoding="utf-8"))
    parcalar, adlar = [], ""
    for i, (ad, sonra, sure) in enumerate(KESITLER):
        bas = sahneler[ad][0] + sonra
        parcalar.append(f"[0:v]trim={bas:.2f}:{bas + sure:.2f},setpts=PTS-STARTPTS,fps={FPS}[p{i}]")
        adlar += f"[p{i}]"
    suzgec = ";".join(parcalar) + (
        f";{adlar}concat=n={len(KESITLER)}:v=1,split[a][b];[a]palettegen=max_colors=160:stats_mode=full[r];"
        "[b][r]paletteuse=dither=none:diff_mode=rectangle"
    )
    subprocess.run(["ffmpeg", "-y", "-v", "error", "-i", str(klasor / "demo.mkv"), "-filter_complex", suzgec, "-loop", "0", str(HEDEF)], check=True)
    print(HEDEF.name, HEDEF.stat().st_size, f"{sum(k[2] for k in KESITLER):.1f} saniye")


if __name__ == "__main__":
    main(Path(sys.argv[1]))