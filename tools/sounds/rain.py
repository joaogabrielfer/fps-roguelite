"""Rain that goes on and on, written to data/sounds/rain.ogg. Made of noise only, so it needs no recordings.

    python3 -I tools/sounds/rain.py
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from base import *  # noqa: E402,F403

LONG = 9.0
n, over = int(LONG * R), R
sides = []
for s in range(2):
    # Far away it's one soft hiss, with a little weight under it.
    a = band(noise("rain%d" % s, LONG + 1), 900, 5200, 0.6)[:n + over] * 0.5 + band(noise("roof%d" % s, LONG + 1), 180, 700, 0.5)[:n + over] * 0.55
    slow = np.interp(np.arange(n + over) / R, np.arange(0, LONG + 2, 0.7), rng("gust%d" % s).uniform(0.8, 1.0, len(np.arange(0, LONG + 2, 0.7))))
    sides.append(a * slow)
sides = np.stack(sides)
# And drops close by: a short knock on stone, sometimes on a tin roof.
r = rng("drops")
for i in range(330):
    long = r.uniform(0.006, 0.022)
    t = np.arange(int(long * 5 * R)) / R
    hz = r.uniform(1400, 3600) if i % 9 else r.uniform(700, 1100)
    drop = np.sin(TAU * hz * t * (1 - 0.6 * t)) * np.exp(-t / long) * r.uniform(0.05, 1.0) ** 2 * 0.5
    at, pan = int(r.uniform(0, LONG) * R), r.uniform(0.15, 0.85)
    for s, k in enumerate((1 - pan, pan)):
        sides[s, at:at + len(drop)] += drop[:n + over - at] * k
# The end fades into the beginning.
fade = np.linspace(0, 1, over)
loop = np.concatenate([sides[:, :over] * fade + sides[:, n:n + over] * (1 - fade), sides[:, over:n]], axis=1)
ogg("rain", loop * 10 ** ((-30 - loud(loop)) / 20), 3, True)
