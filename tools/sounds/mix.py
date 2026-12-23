"""Mixes every sound of the game out of free recordings, and writes them to data/sounds.

    bash tools/sounds/fetch.sh DIR          # once: downloads the recordings (about 200 MB)
    python3 -I tools/sounds/mix.py DIR      # needs numpy, ffmpeg and fluidsynth

A sound with several files (hit_1, hit_2, ...) plays one of them at random. Where they come from is in
data/sounds/CREDITS.txt.
"""
import glob
import math
import os
import struct
import subprocess
import sys
import tempfile
import zlib

import numpy as np

R = 44100
SRC = sys.argv[1] if len(sys.argv) > 1 else "."
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../data/sounds")
ONLY = sys.argv[2:]
TAU = math.tau


# ---------- tools ----------

def rng(name):
    return np.random.default_rng(zlib.crc32(name.encode()))


USED = set()


def find(name):
    hits = [p for p in glob.glob(os.path.join(SRC, "**", name), recursive=True) if "/._" not in p and "__MACOSX" not in p]
    if not hits:
        raise SystemExit("not found: " + name)
    USED.add(os.path.relpath(sorted(hits)[0], SRC).split(os.sep)[0])
    return sorted(hits)[0]


CACHE = {}


def rec(name, start=0.0, long=None, trim=True):
    """A recording, from its first real sound on, as loud as it goes."""
    if name not in CACHE:
        raw = subprocess.run(["ffmpeg", "-v", "error", "-i", find(name), "-ac", "1", "-ar", str(R), "-f", "f32le", "-"], capture_output=True, check=True).stdout
        CACHE[name] = np.frombuffer(raw, np.float32).astype(float)
    a = CACHE[name]
    if trim:
        on = np.argmax(np.abs(a) > np.abs(a).max() * 0.06)
        a = a[max(0, on - 60):]
    a = a[int(start * R):]
    if long:
        a = a[:int(long * R)]
    a = a - a.mean()
    return ends(a / (np.abs(a).max() + 1e-9))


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


def room(a, name, long=0.5, dark=3500, wet=-14, first=0.018, stereo=True):
    """The echo of a square between houses."""
    out = []
    for side in range(2 if stereo else 1):
        r = rng(name + str(side))
        n = int(long * R)
        t = np.arange(n) / R
        ir = r.normal(0, 1, n) * np.exp(-t * 6.9 / long)
        ir[:int(first * R)] = 0
        # A few walls answer clearly.
        for i in range(5):
            at = int((first + r.uniform(0.0, 0.13)) * R)
            ir[at:at + 30] += r.uniform(4, 9) * (1 - i * 0.12)
        ir = band(ir, 180, dark)
        ir /= np.sqrt((ir ** 2).sum())
        m = len(a) + n
        w = np.fft.irfft(np.fft.rfft(a, m) * np.fft.rfft(ir, m), m)
        dry = np.concatenate([a, np.zeros(n)])
        out.append(dry + w * 10 ** (wet / 20) * 3)
    return np.stack(out) if stereo else out[0]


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


def save(name, a, db, quality=5):
    """As loud as asked, but never over the top: what sticks out is pressed down."""
    if ONLY and not any(name.startswith(o) for o in ONLY):
        return
    a = a * 10 ** ((db - loud(a)) / 20)
    top = np.abs(a).max()
    if top > 0.7:
        a = np.where(np.abs(a) > 0.7, np.sign(a) * (0.7 + 0.27 * np.tanh((np.abs(a) - 0.7) / 0.27)), a)
    a = a if a.ndim == 2 else a[None]
    tail = np.nonzero(np.abs(a).max(0) > 0.0007)[0]
    a = np.stack([ends(c[:tail[-1] + 200]) for c in a]) if len(tail) else a
    p = os.path.join(OUT, name + ".ogg")
    subprocess.run(["ffmpeg", "-y", "-v", "error", "-f", "f32le", "-ar", str(R), "-ac", str(len(a)), "-i", "-", "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact", "-c:a", "libvorbis", "-q:a", str(quality), p], input=a.T.astype(np.float32).tobytes(), check=True)
    print("%-12s %5.2f s  %6.1f dB, top %5.1f  %4d KB" % (name, a.shape[1] / R, loud(a), 20 * np.log10(np.abs(a).max()), os.path.getsize(p) // 1024))


# ---------- a small orchestra ----------

def midi(notes, tempo=120, programs=None, tail=1.5, gain=0.6):
    """notes: (beat, length, channel, key, loudness). Channel 9 is percussion. Gives left and right."""
    ev = [(0.0, 0, bytes([0xC0 | c, p])) for c, p in (programs or {}).items()]
    for b, l, c, k, v in notes:
        ev += [(b, 2, bytes([0x90 | c, k, max(1, min(127, int(v)))])), (b + l, 1, bytes([0x80 | c, k, 0]))]
    ev.sort(key=lambda e: (e[0], e[1]))

    def var(n):
        out = [n & 127]
        while n > 127:
            n >>= 7
            out.insert(0, n & 127 | 128)
        return bytes(out)
    data, last = b"\x00\xff\x51\x03" + int(60e6 / tempo).to_bytes(3, "big"), 0
    for b, _, m in ev:
        tick = round(b * 480)
        data, last = data + var(tick - last) + m, tick
    data += b"\x00\xff\x2f\x00"
    with tempfile.TemporaryDirectory() as d:
        open(d + "/a.mid", "wb").write(b"MThd" + struct.pack(">IHHH", 6, 0, 1, 480) + b"MTrk" + struct.pack(">I", len(data)) + data)
        subprocess.run(["fluidsynth", "-niq", "-g", str(gain), "-r", str(R), "-o", "synth.chorus.active=0", "-F", d + "/a.wav", find("FluidR3_GM.sf2"), d + "/a.mid"], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        raw = subprocess.run(["ffmpeg", "-v", "error", "-i", d + "/a.wav", "-ac", "2", "-f", "f32le", "-"], capture_output=True, check=True).stdout
    a = np.frombuffer(raw, np.float32).astype(float).reshape(-1, 2).T
    long = (max(b + l for b, l, *_ in notes) * 60 / tempo + tail)
    return a[:, :int(long * R)]


def drum(key, v=110, long=1.0):
    a = midi([(0, 0.5, 9, key, v)], tail=long).mean(0)
    on = np.argmax(np.abs(a) > np.abs(a).max() * 0.03)
    a = a[max(0, on - 40):][:int(long * R)]
    return ends(a / np.abs(a).max())


BASS, KICK, SNARE, LOW_TOM, FLOOR, HI_AGOGO, LO_AGOGO, SHAKER, TAMB, WHISTLE, LONG_WHISTLE = 35, 36, 38, 43, 41, 67, 68, 70, 54, 71, 72


# ---------- your weapons ----------

def weapons():
    for i, (name, low) in enumerate([("N_26P.wav", 1.0), ("O_17P.wav", 0.96), ("K_17P.wav", 0.93), ("L_17P.wav", 0.98)]):
        real = pitch(rec(name, 0, 1.5), low)
        body = fall(grit(band(real, 60, 9000), 3.2), 5.5, 0.05)
        crack = fall(band(real, 1800), 38)
        boom = tone(0.55, 128, 41, 26, 7.5)
        punch = fall(band(noise("punch%d" % i, 0.2), 90, 700), 26)
        save("shot_%d" % (i + 1), room(grit(mix((body, 0, 0), (crack, -3, 0), (boom, 1, 0), (punch, -4, 0)), 1.6), name, 0.9, 2600, -17), -8)

    air = [rec("swosh-22.flac"), rec("swosh-20.flac"), rec("swosh-26.flac"), rec("swosh-12.flac")]
    for i, (gun, k) in enumerate([("R_30P.wav", 1.25), ("S_11P.wav", 1.15), ("R_35P.wav", 1.32), ("S_14P.wav", 1.2)]):
        real = pitch(rec(gun, 0, 0.7), k)
        t = np.arange(int(0.070 * R)) / R
        rise = band(noise("rise%d" % i, 0.070), 700, 8000) * (t / 0.070) ** 1.8
        # Thin, dry and very short: a whip breaks the sound barrier with its last few centimetres.
        snap = fall(band(real, 1100), 44)
        body = fall(band(real, 260, 1600), 24)
        a = mix((air[i], -9, 0.0), (rise, -7, 0.0), (snap, 2, 0.066), (body, -7, 0.066), (tone(0.09, 330, 120, 40, 34), -10, 0.066))
        save("whip_%d" % (i + 1), room(a, "whip%d" % i, 0.55, 5000, -17, 0.03), -11.5)
    # The tip hit somebody, and everyone near them feels it.
    for i, gun in enumerate(["M_21P.wav", "U_14P.wav", "W_24P.wav"]):
        real = rec(gun, 0, 0.8)
        a = mix((fall(band(real, 900), 26), 0, 0), (fall(grit(band(real, 120, 1500), 2), 15), -2, 0), (tone(0.35, 170, 55, 24, 11), -1, 0))
        save("snap_%d" % (i + 1), room(a, gun, 0.6, 4200, -16, 0.025), -10)
    # The grab: leather goes around somebody and pulls tight.
    for i in range(2):
        creak = pitch(rec(["bfh1_wood_breaking_02.ogg", "bfh1_wood_breaking_04.ogg"][i], 0, 0.5), 1.35)
        a = mix((fall(band(rec("bfh1_hit_06.ogg"), 200), 20), 0, 0), (fall(band(rec("R_30P.wav", 0, 0.3), 1500), 60), -8, 0), (fall(band(creak, 400, 5000), 9), -8, 0.03), (rec("rustle09.flac"), -10, 0.01))
        save("caught_%d" % (i + 1), a, -17)
    for i, s in enumerate(["swosh-38.flac", "swosh-35.flac", "swosh-34.flac"]):
        w = rec(s)
        w = w[max(0, np.abs(w).argmax() - int(0.16 * R)):][:int(0.5 * R)]
        a = mix((pitch(w, 0.9), 0, 0), (swell(band(noise("th%d" % i, 0.42), 300, 2600), 0.13, 0.28), -9, 0.02), (tone(0.25, 150, 60, 12, 12), -8, 0.1))
        save("throw_%d" % (i + 1), a, -17)
    for i, s in enumerate(["swosh-14.flac", "swosh-05.flac", "swosh-40.flac"]):
        a = mix((pitch(rec(s), 0.85), 0, 0), (swell(band(noise("sw%d" % i, 0.22), 400, 3000), 0.07, 0.14), -10, 0))
        save("swing_%d" % (i + 1), a, -21)
    # Shells go in one by one, then it closes.
    shells = [fall(rec("First Shell.mp3", 0.0, 0.42), 5), fall(rec("Subsequent Shells.mp3", 0.35, 0.40), 5), fall(rec("Shell in Chamber.mp3", 0.6, 0.4), 5)]
    rack = rec("Rack.mp3")
    wood = fall(rec("wood_03.ogg"), 20)
    save("reload", mix((shells[0], -6, 0.02), (wood, -16, 0.03), (shells[1], -5, 0.27), (wood, -16, 0.29), (shells[2], -5, 0.50), (rack, 0, 0.72), (tone(0.12, 190, 90, 30, 28), -8, 1.0)), -19)
    save("shell", mix((pitch(shells[1], 1.12), -4, 0), (wood, -14, 0.02), (tone(0.10, 660, 520, 26, 8), -16, 0.0)), -17)
    # Something that burns down: a match, then hissing that rises.
    t = np.arange(int(1.0 * R)) / R
    hiss = band(noise("fuse", 1.0), 1800, 11000) * (0.25 + 0.75 * t) * (0.75 + 0.25 * np.sign(np.sin(TAU * (9 + 14 * t) * t)))
    save("fuse", mix((fall(band(rec("bfh1_hit_06.ogg"), 200), 22), -2, 0), (hiss, -9, 0.02), (band(rec("fire-1.wav", 1.0, 1.0), 900), -6, 0.0)), -20)
    # The rocket leaves.
    up = np.arange(int(0.45 * R)) / R
    whine = np.sin(TAU * np.cumsum(900 + 2600 * up / 0.45) / R) * np.exp(-up * 6)
    save("rocket", room(mix((fall(band(rec("cannon_02.ogg", 0, 0.6), 80, 5000), 12), 0, 0), (fall(band(noise("rocket", 0.45), 600, 8000), 7), -6, 0), (whine, -17, 0.01)), "rocket", 0.6, 4000, -18), -13)


# ---------- bodies ----------

def bodies():
    thuds = ["bfh1_hit_06.ogg", "hit_03.ogg", "slam_06.ogg", "bfh1_hit_08.ogg", "slam_04.ogg"]
    wet = ["squish_01_0.mp3", "squish_02.mp3", "squish_04.mp3", "squish_06.mp3", "squishpop.mp3"]
    for i in range(5):
        a = mix((fall(rec(thuds[i]), 16), 0, 0), (tone(0.16, 190 - i * 9, 75, 30, 24), -2, 0), (fall(pitch(rec(wet[i]), 0.9 + i * 0.04), 13), -5, 0.004), (fall(band(rec("squishsplat_impact.mp3"), 1500), 40), -8, 0))
        save("hit_%d" % (i + 1), grit(a, 1.6), -15.5)
    # The same with the strong part of a weapon: a crack in it, and something bright.
    for i in range(3):
        a = mix((fall(rec(thuds[(i * 2) % 5]), 13), 0, 0), (tone(0.26, 240, 58, 26, 15), 0, 0), (fall(pitch(rec(wet[(i + 2) % 5]), 0.82), 10), -4, 0.005),
                (fall(band(rec(["M_21P.wav", "E_18P.wav", "T_17P.wav"][i], 0, 0.3), 1300), 48), -5, 0), (tone(0.3, 1480 + i * 60, None, 1, 15, [(2.76, 0.35, 24)]), -21, 0.004))
        save("sweet_%d" % (i + 1), grit(a, 1.9), -12.5)
    # A death: a deep push, cloth, bones, and what comes out.
    splat = ["slime_10.ogg", "slime_04.ogg", "slime_09.ogg", "mud_03.ogg", "mud_04.ogg", "slime_13.ogg"]
    big = ["slam_02.ogg", "slam_03.ogg", "bfh1_hit_07.ogg", "slam_04.ogg", "bfh1_hit_02.ogg", "slam_07.ogg"]
    bones = [("crack12.mp3.flac", 0.0), ("crack11.mp3.flac", 0.45), ("crack12.mp3.flac", 1.1), ("crack11.mp3.flac", 1.4), ("crack12.mp3.flac", 2.2), ("crack11.mp3.flac", 2.6)]
    for i in range(6):
        a = mix((fall(rec(big[i]), 9), 0, 0), (tone(0.4, 165 + i * 6, 44, 20, 10), 1, 0), (fall(pitch(rec(splat[i]), 0.78 + i * 0.03), 5), -2, 0.012),
                (fall(rec(bones[i][0], bones[i][1], 0.35), 12), -6, 0.0), (fall(pitch(rec(wet[i % 5]), 0.7), 8), -5, 0.06), (fall(rec("rustle1%d.flac" % (4 + i % 4)), 6), -14, 0.03),
                (fall(rec(splat[(i + 3) % 6]), 9), -13, 0.2))
        save("kill_%d" % (i + 1), room(grit(a, 1.8), "kill%d" % i, 0.35, 2500, -20), -11.5)
    for i in range(3):
        a = mix((fall(rec(["slam_02.ogg", "bfh1_hit_07.ogg", "slam_03.ogg"][i]), 10), 0, 0), (tone(0.3, 120, 48, 16, 11), 1, 0), (fall(rec(["wooden_01.ogg", "wooded_box_open.ogg", "bfh1_wood_hit_01.ogg"][i]), 16), -4, 0),
                (tone(0.7, 2300 + i * 140, None, 1, 7), -27, 0.01), (fall(rec("rustle15.flac"), 9), -15, 0))
        save("hurt_%d" % (i + 1), grit(a, 1.8), -11.5)


# ---------- moving ----------

def crashes():
    """You go into somebody, and somebody goes into somebody else."""
    for i in range(3):
        a = mix((fall(rec(["slam_07.ogg", "bfh1_hit_02.ogg", "slam_03.ogg"][i]), 11), 0, 0), (tone(0.28, 160, 44, 18, 12), 1, 0), (rec("swosh-1%d.flac" % (i + 1)), -7, 0.0),
                (fall(rec(["bfh1_hit_06.ogg", "hit_03.ogg", "bfh1_hit_08.ogg"][i]), 20), -3, 0.012))
        save("ram_%d" % (i + 1), room(grit(a, 1.9), "ram%d" % i, 0.35, 2200, -19), -11.5)
    for i in range(3):
        a = mix((fall(rec(["slam_04.ogg", "slam_06.ogg", "bfh1_hit_07.ogg"][i]), 14), 0, 0), (fall(rec(["bfh1_wood_hit_01.ogg", "bfh1_wood_hit_02.ogg", "bfh1_wood_hit_03.ogg"][i]), 20), -5, 0.006),
                (tone(0.2, 130, 60, 20, 16), -1, 0))
        save("crash_%d" % (i + 1), room(grit(a, 1.6), "crash%d" % i, 0.45, 2600, -16), -13)


def moving():
    feet = ["Fantozzi-StoneL1.flac", "Fantozzi-StoneR1.flac", "Fantozzi-StoneL2.flac", "Fantozzi-StoneR2.flac", "Fantozzi-StoneL3.flac", "Fantozzi-StoneR3.flac"]
    for i, f in enumerate(feet):
        a = mix((fall(band(rec(f), 120, 5200), 13), 0, 0), (tone(0.08, 130, 70, 30, 45), -4, 0.004))
        save("step_%d" % (i + 1), a, -26)
    cloth = ["rustle09.flac", "rustle15.flac", "rustle16.flac"]
    for i in range(3):
        a = mix((fall(band(rec(feet[i]), 150, 4000), 22), 0, 0), (fall(rec(cloth[i], 0, 0.3), 11), -7, 0), (tone(0.13, 120, 210, 14, 22), -5, 0))
        save("jump_%d" % (i + 1), a, -22)
        a = mix((fall(rec(["slam_03.ogg", "slam_02.ogg", "bfh1_wood_hit_02.ogg"][i]), 15), 0, 0), (fall(rec(["stones_04.ogg", "stones_01.ogg", "stones_03.ogg"][i]), 14), -12, 0.004), (fall(band(rec(feet[i + 3]), 100, 5000), 12), -4, 0), (tone(0.2, 105, 50, 20, 18), 0, 0))
        save("land_%d" % (i + 1), a, -18)
        # Off a wall: a boot on plaster, and dust.
        a = mix((fall(rec(["slam_06.ogg", "bfh1_hit_08.ogg", "bfh1_wood_hit_03.ogg"][i]), 18), 0, 0), (fall(rec("stones_0%d.ogg" % (i + 1)), 8), -10, 0.02), (rec("swosh-1%d.flac" % (i + 1)), -9, 0.03), (tone(0.14, 150, 80, 22, 24), -1, 0))
        save("kick_%d" % (i + 1), a, -18)
    for i in range(2):
        a = mix((fall(rec(["impactwood07.mp3.flac", "impactwood14.mp3.flac"][i], 0, 0.9), 6), -3, 0), (rec("stomp_01.ogg"), 0, 0), (tone(0.7, 92, 32, 9, 6), 2, 0), (fall(rec(["bfh1_rock_falling_02.ogg", "bfh1_rock_falling_05.ogg"][i], 0, 0.8), 5), -9, 0.03), (drum(BASS, 120), -1, 0))
        save("slam_%d" % (i + 1), room(grit(a, 1.7), "slam%d" % i, 0.6, 1800, -17), -11)
    # Something to bounce on: a drum skin that gives way.
    for i in range(3):
        a = mix((drum([FLOOR, LOW_TOM, 45][i], 120, 0.6), 0, 0), (tone(0.3, 95, 260, 11, 10), -3, 0.01), (fall(rec("squish_0%d.mp3" % (i + 2)), 14), -12, 0))
        save("bounce_%d" % (i + 1), a, -16)
    # Two notes on an agogô.
    for i, v in enumerate([(LO_AGOGO, HI_AGOGO), (HI_AGOGO, HI_AGOGO), (HI_AGOGO, LO_AGOGO)][:1]):
        a = mix((drum(v[0], 115, 0.7), -2, 0), (drum(v[1], 120, 0.9), 0, 0.078), (drum(SHAKER, 90, 0.2), -10, 0.0))
        save("perfect", room(a, "agogo", 0.5, 6000, -19), -18)
    save("late", fall(band(rec("bfh1_wood_hit_01.ogg"), 100, 900), 25), -24)
    a = mix((drum(HI_AGOGO, 110, 0.8), 0, 0), (drum(TAMB, 100, 0.5), -8, 0))
    save("gate", room(a, "gate", 0.6, 6000, -18), -20)


# ---------- the others ----------

def others():
    # One sound for each attack, always the same kind, and always at least half a second before it.
    for i, (n, k) in enumerate([("monster.5.ogg", 0.82), ("monster_17.ogg", 0.70), ("monster.8.ogg", 0.95)]):
        a = pitch(rec(n), k)
        a = a[:int(0.62 * R)]
        t = np.arange(len(a)) / R
        a = grit(a, 2.2) * np.minimum(t * 7, 1) * (0.55 + 0.45 * np.minimum(t / 0.4, 1))
        save("claw_%d" % (i + 1), swell(mix((a, 0, 0), (pitch(a, 0.5), -6, 0)), 0.0, 0.10)[:int(0.68 * R)], -15)
    # A samba whistle: two notes, with the pea rattling in it.
    for i in range(2):
        parts = []
        for at, f, l in [(0.0, 2050, 0.19), (0.235, 2480, 0.33)]:
            t = np.arange(int(l * R)) / R
            rattle = 1 + 0.030 * np.sign(np.sin(t * TAU * (37 + i * 3)))
            p = np.cumsum(f * (1 + i * 0.03) * rattle) / R * TAU
            breath = band(rng("pea%d%f" % (i, at)).normal(0, 1, len(t)), f * 0.8, f * 1.4)
            s = (np.sin(p) + 0.5 * np.sin(p * 1.19) + 0.12 * np.sin(p * 2)) * (0.72 + 0.28 * np.sin(t * TAU * (37 + i * 3))) + breath * 0.45
            parts.append((swell(ends(s / 2, 0.006, 0.03), 0.006), 0, at))
        save("rush_%d" % (i + 1), room(mix(*parts), "rush%d" % i, 0.5, 5000, -18), -17)
    # Somebody fills their lungs, and a fire waits.
    for i in range(2):
        n = 1.0
        t = np.arange(int(n * R)) / R
        air = band(noise("lungs%d" % i, n), 500, 2300) * (t / n) ** 1.6 + band(noise("teeth%d" % i, n), 3500, 8000) * (t / n) ** 2.4 * 0.5
        fire = rec("fire-1.wav", 0.3 + i * 0.7, n)
        voice = pitch(rec("breath_02.ogg"), 0.6)
        save("breath_%d" % (i + 1), swell(mix((air, 0, 0), (band(fire, 300), -8, 0), (voice, -10, 0.1)), 0.05, 0.05), -17)
    for i, (n, k) in enumerate([("spell_fire_01.ogg", 0.9), ("spell_fire_06.ogg", 0.8)]):
        a = mix((pitch(rec(n), k), 0, 0), (swell(band(noise("spit%d" % i, 0.5), 200, 1800), 0.05, 0.4), -6, 0), (tone(0.3, 160, 70, 10, 10), -7, 0))
        save("spit_%d" % (i + 1), a, -17)
    for i, (n, f) in enumerate([("cannon_01.ogg", "spell_fire_03.ogg"), ("cannon_04.ogg", "spell_fire_04.ogg"), ("bang_03.ogg", "spell_fire_02.ogg")]):
        a = mix((fall(rec(n), 6), 0, 0), (pitch(rec(f), 0.85), -3, 0.02), (tone(0.6, 105, 36, 12, 7), 1, 0), (fall(rec("NenadSimic - Muffled Distant Explosion.wav", 0, 1.0), 5), -4, 0))
        save("burst_%d" % (i + 1), room(grit(a, 1.8), n, 0.7, 2400, -17), -13)


# ---------- the run ----------

def run():
    f = pitch(rec("spell_fire_03.ogg"), 1.25)
    for i in range(2):
        a = mix((f, 0, 0), (swell(band(noise("flare%d" % i, 0.45), 300, 2600), 0.03, 0.4), -4, 0), (tone(0.35, 320, 620, 9, 9), -16, 0))
        save("flare_%d" % (i + 1), a, -17)
    b = rec("heartbeat.mp3_.flac", 0, 0.36)
    save("heart", mix((fall(b, 7), 0, 0), (tone(0.3, 74, 42, 16, 13), -1, 0), (fall(band(rec("bfh1_wood_hit_02.ogg"), 90, 500), 20), -9, 0)), -13)
    # A band that plays one bar and stops: snare, trumpets, trombones.
    brass = {0: 56, 1: 57, 2: 61}

    def chord(b, l, keys, v):
        return [(b, l, 0, k + 12, v) for k in keys[1:]] + [(b, l, 1, keys[0], v), (b, l, 1, keys[0] - 12, v), (b, l, 2, keys[2] + 12, v * 0.8)]
    roll = [(i * 0.125, 0.1, 9, SNARE, 45 + i * 9) for i in range(4)]
    hit = roll + chord(0.5, 0.2, [58, 62, 65, 70], 96) + chord(1.0, 0.18, [58, 62, 65, 70], 88) + chord(1.25, 0.18, [60, 63, 67, 72], 92) + chord(1.5, 0.7, [62, 65, 70, 74], 112)
    hit += [(1.5, 0.5, 9, 49, 84), (0.5, 0.2, 9, KICK, 110), (1.5, 0.3, 9, KICK, 120), (1.0, 0.1, 9, SNARE, 80), (1.25, 0.1, 9, SNARE, 90), (1.5, 0.1, 9, SNARE, 115)]
    save("level", midi(hit, 164, brass, 0.9), -15.5)
    won = []
    for i, (ks, l) in enumerate([([58, 62, 65, 70], 0.4), ([58, 62, 65, 70], 0.4), ([60, 63, 67, 72], 0.4), ([62, 65, 70, 74], 0.8), ([60, 63, 69, 72], 0.4), ([62, 65, 70, 74], 0.4), ([65, 70, 74, 77], 2.2)]):
        won += chord([0.5, 1.0, 1.5, 2.0, 3.0, 3.5, 4.0][i], l, ks, 96 + i * 3)
    won += [(i * 0.25, 0.1, 9, SNARE, 60 + (i % 4 == 0) * 45 + (i % 4 == 3) * 20) for i in range(24)] + [(i * 0.5, 0.2, 9, KICK if i % 2 == 0 else FLOOR, 112) for i in range(12)] + [(4.0, 1, 9, 49, 110), (2.0, 1, 9, 57, 80)]
    save("won", midi(won, 152, brass, 1.6), -14)
    # The way on is open: church bells, far off.
    bells = [(0, 2, 0, 62, 88), (0.45, 2, 0, 69, 80), (0.9, 3, 0, 74, 92)]
    save("open", room(band(midi(bells, 110, {0: 14}, 1.6).mean(0), 200, 5000), "church", 1.2, 3200, -14), -18)
    # Gold teeth, picked up.
    for i, n in enumerate(["chips-stack-1.ogg", "chips-stack-3.ogg", "chips-stack-5.ogg"]):
        t = 2300 + i * 170
        save("tooth_%d" % (i + 1), mix((fall(pitch(rec(n), 1.3), 30), -4, 0), (tone(0.16, t, None, 1, 26, ((2.76, 0.4, 34),)), -7, 0.004)), -25)
    # Paid for.
    save("paid", mix((fall(rec("item_coins_02.ogg"), 5), 0, 0), (fall(rec("wood_02.ogg"), 26), -4, 0.02), (drum(HI_AGOGO, 104, 0.7), -9, 0.1)), -18)
    save("poor", mix((fall(pitch(rec("wood_02.ogg"), 0.6), 18), 0, 0), (fall(pitch(rec("wood_02.ogg"), 0.52), 18), -1, 0.13), (tone(0.2, 130, 80, 14, 16), -3, 0)), -19)
    # Through a door into the next street.
    save("door", room(mix((fall(rec("door_open.ogg"), 5), 0, 0), (swell(band(noise("street", 0.6), 200, 2600), 0.12, 0.4), -10, 0.05), (tone(0.35, 90, 48, 10, 11), -3, 0.02)), "door", 0.6, 3000, -14), -18)
    # A mask grows: wood that stretches, then a small bell.
    save("grew", room(mix((swell(pitch(rec("wooden_01.ogg"), 0.7), 0.1, 0.2), -2, 0), (midi([(0, 1.2, 0, 70, 90), (0.18, 1.2, 0, 77, 96), (0.36, 1.6, 0, 82, 104)], 120, {0: 11}, 0.9).mean(0), -3, 0.1)), "grew", 0.7, 4500, -15), -19)
    # A church bell, right in front of you.
    big = midi([(0, 5, 0, 45, 124), (0, 5, 0, 57, 96)], 60, {0: 14}, 0.6).mean(0)
    save("bell", room(mix((fall(big / np.abs(big).max(), 1.3)[:int(3.2 * R)], 0, 0), (fall(rec("bfh1_metal_hit_03.ogg"), 12), -5, 0)), "tower", 1.4, 3600, -13), -12)
    # Faster than sound.
    save("bang", room(mix((fall(band(noise("boom", 0.5), 60, 5200), 14), 0, 0), (tone(0.5, 120, 34, 14, 8), 1, 0)), "bang", 0.9, 3600, -11), -11)
    # The candle is out and somebody knows you: a cracked bell, and a voice that is hardly there.
    b = midi([(0, 4, 0, 38, 120), (0, 4, 0, 39, 88), (0.1, 4, 1, 26, 90)], 60, {0: 14, 1: 14}, 0.2).mean(0)[:int(3.4 * R)]
    b = b / np.abs(b).max()
    ghost = rec("qubodup-GhostMoan03.wav", 0, 3.0)
    save("known", room(mix((fall(b, 0.8), 0, 0), (swell(ghost, 0.8, 1.6), -7, 0.3), (fall(band(noise("blown", 0.5), 200, 2200), 9), -9, 0), (tone(1.6, 62, 38, 2, 2), -3, 0)), "known", 1.2, 2200, -15), -14)
    a = mix((swell(pitch(b, 1.5)[::-1][-int(1.4 * R):], 0.9, 0.05), -4, 0), (fall(pitch(b, 2.0), 2.5), -6, 1.4))
    save("gone", room(a, "gone", 1.0, 3000, -15), -20)
    # They pulled at it: cloth tears, wood knocks.
    tear = pitch(rec("rustle07.flac", 0.9, 0.7), 0.9)
    save("pulled", mix((tear, 0, 0), (fall(rec("wooden_01.ogg"), 9), -1, 0.03), (tone(0.7, 88, 36, 6, 5), 2, 0.03), (fall(b, 2.2)[:int(1.4 * R)], -5, 0.03), (fall(rec("wooded_box_open.ogg"), 10), -5, 0.16)), -12)
    lost = [(0, 1.0, 1, 50, 80), (1.0, 1.0, 1, 49, 74), (2.0, 1.0, 1, 48, 70), (3.0, 3.0, 1, 43, 82), (3.0, 3.0, 1, 46, 70), (3.0, 3.0, 1, 31, 88), (0, 0.3, 9, BASS, 90), (1, 0.3, 9, BASS, 84), (2, 0.3, 9, BASS, 84), (3, 0.3, 9, BASS, 110)]
    save("lost", midi(lost, 88, {1: 57}, 1.6), -16)


# ---------- cards and menu ----------

def paper():
    for i, n in enumerate(["card-place-2.ogg", "card-place-3.ogg", "card-place-4.ogg", "card-shove-4.ogg"]):
        a = mix((fall(rec(n), 9), 0, 0), (tone(0.09, 170, 90, 30, 34), -5, 0.01))
        save("deal_%d" % (i + 1), a, -22)
    for i, n in enumerate(["card-slide-7.ogg", "card-slide-8.ogg", "card-slide-4.ogg", "card-slide-6.ogg"]):
        save("flip_%d" % (i + 1), mix((fall(rec(n), 10), 0, 0), (fall(band(rec("paper_01.ogg"), 800), 14), -9, 0)), -22)
    a = mix((fall(rec("card-shove-2.ogg"), 6), 0, 0), (drum(HI_AGOGO, 118, 0.8), -3, 0.02), (drum(TAMB, 110, 0.6), -6, 0.02), (tone(0.3, 110, 50, 16, 12), 0, 0), (swell(band(noise("fly", 0.45), 700, 5000), 0.2, 0.22), -13, 0.12))
    save("pick", room(a, "pick", 0.5, 5000, -18), -17)
    save("hover", fall(band(rec("contact1.wav"), 300), 30), -30)
    save("tick", mix((fall(rec("wood_02.ogg"), 45), 0, 0), (tone(0.05, 900, None, 1, 70), -8, 0)), -27)


# ---------- without an end ----------

def loops():
    """These come in two halves that fade into each other, see `hum` in sound.rs. Their loudness doesn't matter much there."""
    long = 4.0
    t = np.arange(int(long * R)) / R
    fade = np.sin(t / long * math.pi)
    slow = lambda name, hz: np.interp(t, np.arange(0, long + 1, 1 / hz), rng(name).uniform(0, 1, len(np.arange(0, long + 1, 1 / hz))))
    wind = band(noise("wind", long), 90, 900) * (0.6 + 0.4 * slow("w1", 3)) + band(noise("howl", long), 700, 1500, 0.15) * slow("w2", 2) * 0.7
    save("wind", wind * fade, -18)
    grind = band(noise("grind", long), 500, 3800) * (0.7 + 0.3 * slow("g1", 24)) + band(noise("low", long), 60, 260) * 1.6
    for i in range(70):
        at = int(rng("peb%d" % i).uniform(0, long - 0.2) * R)
        s = fall(rec("stones_0%d.ogg" % (1 + i % 4), 0, 0.12), 30)
        grind[at:at + len(s)] += s * rng("lou%d" % i).uniform(0.1, 0.5)
    save("scrape", grind * fade, -17)
    drone = sum(np.sin(TAU * f * t + p) * g for f, p, g in [(55, 0, 1), (58.2, 1, 0.9), (110.7, 2, 0.35), (164, 3, 0.2)]) * 0.4
    ghost = np.resize(pitch(rec("qubodup-GhostMoan02.wav"), 0.7), len(t))
    save("dread", (drone + ghost * 0.6 + band(noise("dr", long), 60, 300) * 0.5) * fade, -17)

    # The party that never stops, some streets away. Eight bars of maracatu that run into each other without a seam.
    bpm, bars = 92, 8
    beats = bars * 4
    n = int(round(beats * 60 / bpm * R))
    r = rng("band")
    notes = []
    for bar in range(bars):
        o = bar * 4
        big = [0, 0.75, 1.5, 2.0, 2.75, 3.5] if bar % 4 != 3 else [0, 0.75, 1.5, 2.25, 2.5, 3.0, 3.25, 3.5, 3.75]
        for i, b in enumerate(big):
            notes.append((o + b, 0.3, 9, BASS if i % 2 == 0 else FLOOR, 118 if i in (0, 2, 5) else 92))
            notes.append((o + b, 0.3, 9, LOW_TOM, 70))
        for i in range(16):
            notes.append((o + i * 0.25 + r.uniform(0, 0.012), 0.1, 9, SNARE, (74 if i % 4 in (0, 3) else 42) + r.uniform(-7, 7)))
            notes.append((o + i * 0.25, 0.1, 9, SHAKER, 66 if i % 2 == 0 else 44))
        for b, k in [(0, LO_AGOGO), (0.5, HI_AGOGO), (1.25, HI_AGOGO), (1.75, LO_AGOGO), (2.25, HI_AGOGO), (2.75, HI_AGOGO), (3.5, LO_AGOGO)]:
            notes.append((o + b, 0.2, 9, k, 84))
    # The tune: in minor, played by people who have been at it for years.
    tune = [(0, 1.5, 62), (1.5, 0.5, 65), (2, 1, 69), (3, 1, 67), (4, 1.5, 65), (5.5, 0.5, 64), (6, 2, 62), (8, 1.5, 65), (9.5, 0.5, 69), (10, 1, 72), (11, 1, 70), (12, 1, 69), (13, 1, 67), (14, 2, 69),
            (16, 1.5, 70), (17.5, 0.5, 69), (18, 1, 67), (19, 1, 65), (20, 1.5, 69), (21.5, 0.5, 67), (22, 2, 65), (24, 1, 67), (25, 1, 65), (26, 1, 64), (27, 1, 61), (28, 3, 62)]
    for b, l, k in tune:
        notes += [(b, l * 0.92, 0, k, 78), (b + 0.02, l * 0.92, 1, k - 12, 82), (b + 0.035, l * 0.9, 2, k + 12, 40)]
    a = midi(notes, bpm, {0: 56, 1: 57, 2: 71}, 3.0)
    # Far away: no edges, a lot of houses in between, and it leans a little out of tune with the wind.
    out = []
    for side in range(2):
        far = band(a[side], 55, 1100, 0.3)
        far = room(far, "far%d" % side, 1.8, 900, -4, 0.06, stereo=False)
        far = np.pad(far, (0, max(0, 2 * n - len(far))))[:2 * n]
        far = far[:n] + far[n:]
        out.append(far)
    tt = np.arange(n) / n
    wave = 0.75 + 0.25 * np.sin(TAU * tt * 3) * np.sin(TAU * tt * 2 + 1)
    crowd = np.resize(band(rec("crowd_shouting_0.ogg", 2, None, False), 200, 1500), n + R)
    crowd = np.concatenate([crowd[:R] * np.linspace(0, 1, R) + crowd[n:n + R] * np.linspace(1, 0, R), crowd[R:n]])
    far = np.stack(out)
    far = far / np.abs(far).max() * wave + crowd / np.abs(crowd).max() * 0.16
    save_loop("band", far, -20)
    # And the night around you.
    c = rec("crickets_1.mp3", 0, None, False)
    c = np.concatenate([c[:R // 2] * np.linspace(0, 1, R // 2) + c[len(c) - R // 2:] * np.linspace(1, 0, R // 2), c[R // 2:len(c) - R // 2]])
    m = len(c)
    air = [band(noise("night%d" % s, m / R + 1.1), 60, 420)[:m + R] for s in range(2)]
    fade = np.linspace(0, 1, R)
    air = [np.concatenate([x[:R] * fade + x[m:m + R] * (1 - fade), x[R:m]]) for x in air]
    save_loop("night", np.stack([c * 0.25 + x * 0.5 for x in air]), -30)


def save_loop(name, a, db):
    """Exactly as long as it should be, with nothing faded at the ends."""
    if ONLY and not any(name.startswith(o) for o in ONLY):
        return
    a = a * 10 ** ((db - loud(a)) / 20)
    p = os.path.join(OUT, name + ".ogg")
    subprocess.run(["ffmpeg", "-y", "-v", "error", "-f", "f32le", "-ar", str(R), "-ac", "2", "-i", "-", "-map_metadata", "-1", "-c:a", "libvorbis", "-q:a", "3", p], input=a.T.astype(np.float32).tobytes(), check=True)
    print("%-12s %5.2f s  %6.1f dB, top %5.1f  %4d KB" % (name, a.shape[1] / R, loud(a), 20 * np.log10(np.abs(a).max()), os.path.getsize(p) // 1024))


if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    for part in (weapons, bodies, crashes, moving, others, run, paper, loops):
        part()
    print("from:", *sorted(USED))
