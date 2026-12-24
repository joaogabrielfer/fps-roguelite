"""How loud each part of the heavy song is when everybody plays, and what to write into EVEN in music.py so that they are
all the same. Reads the layers saved with STEMS=dir.

    python3 tools/sounds/even.py
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.argv = ["x", os.path.expanduser("~/.cache/fps-sound-work/src")]
from base import *  # noqa: E402,F403

BAR = 75600
PARTS = dict(haze=(0, 8), machine=(8, 16), tune=(16, 24), wide=(24, 40), seven=(40, 48), street=(48, 56), again=(56, 64), two=(64, 72), top=(72, 80), end=(80, 82))
WANT = dict(haze=-2.5)
loud = dict(pulse=0.7, street=0.3, drums=1, bass=1, guitars=1, heat=1)
mix = sum(np.load(os.path.expanduser("~/.cache/fps-songs/stems/band_stomp_%s.npy" % l)).astype(float) * v for l, v in loud.items())
all_ = {n: lufs(mix[:, a * BAR:b * BAR]) for n, (a, b) in PARTS.items()}
middle = float(np.mean([v for n, v in all_.items() if n not in ("haze", "end")]))
for n, v in all_.items():
    print("%-8s %6.1f LUFS   %+.1f dB" % (n, v, middle + WANT.get(n, 0) - v))
