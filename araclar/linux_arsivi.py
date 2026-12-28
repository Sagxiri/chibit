"""Linux programını çalıştırma izniyle tar.gz içine koyar: linux_arsivi.py <program> <arşiv>"""
import sys
import tarfile

program, arsiv = sys.argv[1:]
with tarfile.open(arsiv, "w:gz") as t:
    bilgi = t.gettarinfo(program, "masaustu-karakter")
    bilgi.mode = 0o755
    bilgi.uid = bilgi.gid = 0
    bilgi.uname = bilgi.gname = "root"
    with open(program, "rb") as f:
        t.addfile(bilgi, f)
