"""What mix.py (single sounds) and music.py (the band) are both made with: cutting, filters, rooms and players.

A player is a folder of recordings of single notes. The notes come from fetch.sh.
"""
import math
import os
import re
import subprocess
import sys
import zlib

import numpy as np

R = 44100
SRC = sys.argv[1] if len(sys.argv) > 1 else "."
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../data/sounds")
ONLY = sys.argv[2:]
TAU = math.tau


# ---------- files ----------

def rng(name):
    return np.random.default_rng(zlib.crc32(name.encode()))


USED = set()
ALL = {}


def everything():
    """Every recording in the folder, by its name."""
    if not ALL:
        for d, dirs, files in os.walk(SRC, followlinks=True):
            dirs[:] = sorted(x for x in dirs if x not in (".git", "__MACOSX"))
            for f in files:
                if not f.startswith("._"):
                    ALL.setdefault(f, []).append(os.path.join(d, f))
    return ALL


def find(name):
    hits = everything().get(name)
    if not hits:
        raise SystemExit("not found: " + name)
    p = sorted(hits)[0]
    USED.add(os.path.relpath(p, SRC).split(os.sep)[0])
    return p


CACHE = {}


def raw(p):
    if p not in CACHE:
        out = subprocess.run(["ffmpeg", "-v", "error", "-i", p, "-ac", "1", "-ar", str(R), "-f", "f32le", "-"], capture_output=True, check=True).stdout
        CACHE[p] = np.frombuffer(out, np.float32).astype(float)
    return CACHE[p]


def rec(name, start=0.0, long=None, trim=True):
    """A recording, from its first real sound on, as loud as it goes."""
    a = raw(name if os.sep in name else find(name))
    if trim:
        on = np.argmax(np.abs(a) > np.abs(a).max() * 0.06)
        a = a[max(0, on - 60):]
    a = a[int(start * R):]
    if long:
        a = a[:int(long * R)]
    a = a - a.mean()
    return ends(a / (np.abs(a).max() + 1e-9))


# ---------- single sounds ----------

def ends(a, first=0.001, last=0.012):
    """No clicks where it starts and stops."""
    a = a.copy()
    n, m = min(len(a) // 2, int(first * R)), min(len(a) // 2, int(last * R))
    a[:n] *= np.linspace(0, 1, n)
    a[len(a) - m:] *= np.linspace(1, 0, m)
    return a


def pitch(a, k):
    """Faster and higher, or slower and lower, like a tape."""
    return np.interp(np.arange(0, len(a) - 1, k), np.arange(len(a)), a)


def band(a, lo=None, hi=None, soft=0.25):
    """Keeps what is between two pitches."""
    n = len(a) + 4096
    f = np.fft.rfft(a, n)
    w = np.maximum(np.fft.rfftfreq(n, 1 / R), 1e-3)
    g = np.ones(len(w))
    if lo:
        g *= 1 / (1 + (lo / w) ** (1 / soft))
    if hi:
        g *= 1 / (1 + (w / hi) ** (1 / soft))
    return np.fft.irfft(f * g, n)[:len(a)]


def fall(a, k, hold=0.0):
    t = np.arange(len(a)) / R
    return a * np.exp(-np.maximum(t - hold, 0) * k)


def swell(a, up, down=0.0):
    n = len(a)
    e = np.ones(n)
    u, d = int(up * R), int(down * R)
    if u:
        e[:u] *= np.linspace(0, 1, u)[:n] ** 1.5
    if d:
        e[n - d:] *= np.linspace(1, 0, d) ** 1.5
    return a * e


def grit(a, k):
    """Overdriven: denser and louder."""
    return np.tanh(a * k) / np.tanh(k)


def tone(long, f0, f1=None, bend=8.0, k=6.0, more=()):
    """A sine that falls from one pitch to another while it dies away."""
    t = np.arange(int(long * R)) / R
    f1 = f0 if f1 is None else f1
    f = f1 + (f0 - f1) * np.exp(-t * bend)
    p = np.cumsum(f) / R * TAU
    s = np.sin(p) * np.exp(-t * k)
    for ratio, loud, kk in more:
        s += np.sin(p * ratio) * loud * np.exp(-t * kk)
    return ends(s, 0.0015)


def noise(name, long):
    return rng(name).uniform(-1, 1, int(long * R))


def mix(*parts):
    """(sound, loudness in dB, when) put on top of each other."""
    n = max(int(p[2] * R) + len(p[0]) for p in parts)
    out = np.zeros(n)
    for a, db, at in parts:
        i = int(at * R)
        out[i:i + len(a)] += a * 10 ** (db / 20)
    return out


def walls(name, long, dark, first=0.018, low=180):
    """The answer of a square between houses, one for each ear."""
    out = []
    for side in range(2):
        r = rng(name + str(side))
        n = int(long * R)
        t = np.arange(n) / R
        ir = r.normal(0, 1, n) * np.exp(-t * 6.9 / long)
        ir[:int(first * R)] = 0
        # A few walls answer clearly.
        for i in range(5):
            at = int((first + r.uniform(0.0, 0.13)) * R)
            ir[at:at + 30] += r.uniform(4, 9) * (1 - i * 0.12)
        ir = band(ir, low, dark)
        out.append(ir / np.sqrt((ir ** 2).sum()))
    return out


def room(a, name, long=0.5, dark=3500, wet=-14, first=0.018, stereo=True):
    """The same sound in that square."""
    out = []
    for ir in walls(name, long, dark, first)[:2 if stereo else 1]:
        m = len(a) + len(ir)
        w = np.fft.irfft(np.fft.rfft(a, m) * np.fft.rfft(ir, m), m)
        dry = np.concatenate([a, np.zeros(len(ir))])
        out.append(dry + w * 10 ** (wet / 20) * 3)
    return np.stack(out) if stereo else out[0]


# ---------- players ----------

NOTE = re.compile(r"(?:^|[_ ])([A-Ga-g])([b#]?)(-?\d)(?=[_.])")


def key_of(name):
    m = NOTE.search(name)
    return 12 * (int(m[3]) + 1) + "C D EF G A B".index(m[1].upper()) + {"b": -1, "#": 1, "": 0}[m[2]]


def sung(a, about):
    """How many half tones a note really is from the one it should be."""
    on = int(np.argmax(np.abs(a) > np.abs(a).max() * 0.2))
    s = a[on + int(0.012 * R):on + int(0.45 * R)]
    n = 1 << 18
    f = np.abs(np.fft.rfft(s * np.hanning(len(s)), n))
    sum_, by = 0.0, 1e-12
    for h in (1, 2, 3, 4):
        want = 440 * 2 ** ((about - 69) / 12) * h * n / R
        lo, hi = int(want * 2 ** (-0.62 / 12)), int(want * 2 ** (0.62 / 12)) + 2
        if hi >= len(f):
            break
        i = lo + int(f[lo:hi].argmax())
        if i in (lo, hi - 1):
            continue
        w = f[i] * h
        sum_, by = sum_ + w * 12 * math.log2(i / want), by + w
    return sum_ / by


class Player:
    """Recordings of single notes, whose names say which note. `up` corrects names that count octaves in another way."""

    def __init__(self, folder, like, up=0, trim=0.05):
        root = os.path.join(SRC, folder)
        USED.add(folder.split("/")[0])
        self.notes, self.trim, self.last, self.kept = {}, trim, {}, {}
        for d, _, files in sorted(os.walk(root)):
            for f in sorted(files):
                if re.search(like, f):
                    self.notes.setdefault(key_of(f) + up, []).append(os.path.join(d, f))
        if not self.notes:
            raise SystemExit("not found: %s %s" % (folder, like))

    def note(self, key, long=None, off=0.05, bend=0.0):
        """The next recording of it, tuned to exactly this key. It's let go after `long` seconds."""
        near = min(self.notes, key=lambda k: (abs(k - key), k))
        takes = self.notes[near]
        n = self.last[near] = self.last.get(near, -1) + 1
        p = takes[n % len(takes)]
        if (p, key) not in self.kept:
            a = raw(p)
            on = np.argmax(np.abs(a) > np.abs(a).max() * self.trim)
            a = a[max(0, on - 40):]
            a = a / np.abs(a).max()
            k = 2 ** ((key - near - sung(a, near)) / 12)
            self.kept[p, key] = again(a, k)
        a = self.kept[p, key]
        if bend:
            a = pitch(a, 2 ** (bend / 12))
        if long:
            a = a[:int((long + off) * R)].copy()
            m = min(len(a), int(off * R))
            a[len(a) - m:] *= np.cos(np.linspace(0, math.pi / 2, m)) ** 2
        return ends(a, 0.0008, 0.004)


def again(a, k):
    """Like `pitch`, but without losing the highest sounds."""
    n = len(a) + 2048
    f = np.fft.rfft(np.pad(a, (0, 2048)), n)
    m = max(16, int(round(n / k)))
    out = np.zeros(m // 2 + 1, complex)
    c = min(len(f), len(out))
    out[:c] = f[:c]
    return (np.fft.irfft(out, m) * m / n)[:int(len(a) / k)]


# ---------- how loud ----------

def loud(a):
    """How loud the loudest 60 ms are to an ear, in dB."""
    m = a if a.ndim == 1 else a.mean(0)
    f = np.fft.rfft(m)
    w = np.fft.rfftfreq(len(m), 1 / R)
    # Ears hear little below 100 Hz and most around 3000.
    g = 1 / (1 + (110 / np.maximum(w, 1)) ** 2) * (1 + 0.5 * np.exp(-((np.log(np.maximum(w, 1) / 3000)) ** 2)))
    e = np.fft.irfft(f * g, len(m)) ** 2
    k = int(0.06 * R)
    if len(e) < k:
        e = np.pad(e, (0, k))
    c = np.cumsum(e)
    return 10 * np.log10(max((c[k:] - c[:-k]).max() / k, 1e-12))


def lufs(a):
    """How loud all of it is, the way radio stations measure it (without leaving out quiet parts)."""
    a = np.atleast_2d(a)
    w = np.maximum(np.fft.rfftfreq(a.shape[1], 1 / R), 1e-3)
    shelf = 1 + (10 ** (4 / 20) - 1) / (1 + (1500 / w) ** 3)
    low = 1 / (1 + (38 / w) ** 4) ** 0.5
    p = 0.0
    for c in a:
        s = np.fft.irfft(np.fft.rfft(c) * shelf * low, a.shape[1])
        p += (s ** 2).mean()
    if len(a) == 1:
        p *= 2
    return -0.691 + 10 * np.log10(p + 1e-12)


def ogg(name, a, quality, exact=False):
    p = os.path.join(OUT, name + ".ogg")
    more = [] if exact else ["-fflags", "+bitexact", "-flags:a", "+bitexact"]
    subprocess.run(["ffmpeg", "-y", "-v", "error", "-f", "f32le", "-ar", str(R), "-ac", str(len(a)), "-i", "-", "-map_metadata", "-1", *more, "-c:a", "libvorbis", "-q:a", str(quality), p], input=a.T.astype(np.float32).tobytes(), check=True)
    print("%-14s %5.2f s  %6.1f dB, top %5.1f  %4d KB" % (name, a.shape[1] / R, loud(a), 20 * np.log10(np.abs(a).max()), os.path.getsize(p) // 1024), flush=True)


def wanted(name):
    return not ONLY or any(name.startswith(o) for o in ONLY)


def save(name, a, db, quality=5):
    """As loud as asked, but never over the top: what sticks out is pressed down."""
    if not wanted(name):
        return
    a = a * 10 ** ((db - loud(a)) / 20)
    top = np.abs(a).max()
    if top > 0.7:
        a = np.where(np.abs(a) > 0.7, np.sign(a) * (0.7 + 0.27 * np.tanh((np.abs(a) - 0.7) / 0.27)), a)
    a = a if a.ndim == 2 else a[None]
    tail = np.nonzero(np.abs(a).max(0) > 0.0007)[0]
    a = np.stack([ends(c[:tail[-1] + 200]) for c in a]) if len(tail) else a
    ogg(name, a, quality)
