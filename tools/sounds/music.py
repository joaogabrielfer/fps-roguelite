"""The band. One piece of music in D minor, in layers that are all as long as the piece and always play together.

    python3 -I tools/sounds/music.py DIR          # everything, about two minutes
    python3 -I tools/sounds/music.py DIR drums    # one layer
    SONG=maracatu python3 -I tools/sounds/music.py DIR    # another song: only the layers that are different in it
    SONG=frevo python3 -I tools/sounds/music.py DIR       # and one more

The other songs have the same length, speed and chords, so everything you earn stays in tune with them. Their drums,
riffs and tunes are their own. The game doesn't play them yet, so move their files out of data/sounds.

DIR comes from fetch.sh. The layers go to data/sounds, and data/sound.toml says when each one is heard.

140 beats a minute, so a sixteenth is exactly 4725 samples and nothing drifts. 48 bars, 82 seconds:

    bars  1-16   A      the riff on D, then B flat and C, then G, E flat and A
    bars 17-32   B      it opens up: B flat, C, D minor, and the long tune
    bars 33-40   break  the drums of the street, E flat over D, a roll at the end
    bars 41-48   A      the riff again, and home

Everything is written into circles: what rings past the last bar is heard in the first one, so there's no seam.
"""
from __future__ import annotations

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from base import *  # noqa: E402,F403

SONG = os.environ.get("SONG", "")
STEP = 4725
BARS = 48
WHOLE = BARS * 16 * STEP

# What each bar stands on: the bass note, and the chord as notes of the scale.
CHORDS = {
    "Dm": (38, (2, 5, 9)), "Bb": (34, (10, 2, 5)), "C": (36, (0, 4, 7)), "Gm": (31, (7, 10, 2)),
    "Eb": (39, (3, 7, 10)), "A": (33, (9, 1, 4)), "F": (41, (5, 9, 0)),
}
PLAN = ("Dm Dm Dm Dm Bb Bb C C Dm Dm Dm Dm Gm Gm Eb A "
        "Bb C Dm Dm Bb C F A Gm A Dm Bb Eb Eb A A "
        "Dm Dm Eb Dm Dm Dm Eb A "
        "Dm Dm Dm Dm Bb C Gm A").split()
A1, B1, BREAK, A2 = range(0, 16), range(16, 32), range(32, 40), range(40, 48)


# ---------- circles ----------

def silence(n=WHOLE):
    return np.zeros((2, n))


def put(out, a, at, db=0.0, side=0.0):
    """Adds a sound to a circle. `at` is in samples, `side` goes from -1 to 1."""
    n = out.shape[1]
    g = 10 ** (db / 20)
    lr = (math.cos((side + 1) * math.pi / 4) * 1.414 * g, math.sin((side + 1) * math.pi / 4) * 1.414 * g)
    a = np.atleast_2d(a)
    at = int(round(at)) % n
    for c in range(2):
        s = a[c % len(a)] * lr[c]
        i = at
        while len(s):
            k = min(len(s), n - i)
            out[c, i:i + k] += s[:k]
            s, i = s[k:], 0


def shape(a, *points):
    """Louder or quieter by pitch: (Hz, dB), with straight lines in between. Works on circles."""
    a = np.atleast_2d(a)
    w = np.log(np.maximum(np.fft.rfftfreq(a.shape[1], 1 / R), 5))
    g = 10 ** (np.interp(w, [math.log(p[0]) for p in points], [p[1] for p in points]) / 20)
    return np.stack([np.fft.irfft(np.fft.rfft(c) * g, a.shape[1]) for c in a])


def around(a, name, long, dark, wet, first=0.012, low=220):
    """A room around a circle: only the answer, as loud as `wet` says."""
    a = np.atleast_2d(a)
    n = a.shape[1]
    out = []
    for ir, c in zip(walls(name, long, dark, first, low), a if len(a) == 2 else (a[0], a[0])):
        out.append(np.fft.irfft(np.fft.rfft(c) * np.fft.rfft(ir[:n], n), n) * 10 ** (wet / 20))
    return np.stack(out)


def follow(a, ms):
    """How loud it is from moment to moment."""
    n = a.shape[1]
    e = (a ** 2).mean(0)
    t = np.minimum(np.arange(n), n - np.arange(n)) / R * 1000
    k = np.exp(-(t / ms) ** 2)
    return np.sqrt(np.maximum(np.fft.irfft(np.fft.rfft(e) * np.fft.rfft(k / k.sum()), n), 1e-12))


def press(a, over, ratio=3.0, ms=18.0):
    """Turns down what is louder than `over` dB, so that the rest can be louder."""
    db = 20 * np.log10(follow(a, ms))
    return a * 10 ** (-np.maximum(db - over, 0) * (1 - 1 / ratio) / 20)


def amp(a, drive, bias=0.12):
    """An overdriven valve. Worked out at four times the rate, or the highest sounds would fold back down."""
    a = np.atleast_2d(a)
    n = a.shape[1]
    out = []
    for c in a:
        f = np.fft.rfft(c)
        up = np.zeros(2 * n + 1, complex)
        up[:len(f)] = f
        s = np.fft.irfft(up, 4 * n) * 4 * drive
        s = np.tanh(s + bias) - math.tanh(bias)
        s = np.where(s > 0, s, np.tanh(s * 1.25) / 1.12)
        out.append(np.fft.irfft(np.fft.rfft(s)[:len(f)], n) / 4)
    return np.stack(out)


def level(a, want):
    return a * 10 ** ((want - lufs(a)) / 20)


def ceiling(a, top=0.89):
    """Peaks are rounded off just below `top`."""
    return np.where(np.abs(a) > top * 0.75, np.sign(a) * top * (0.75 + 0.25 * np.tanh((np.abs(a) / top - 0.75) / 0.25)), a)


class Hands:
    """People don't play like clocks: nearly in time, and never twice the same."""

    # How far the four sixteenths of a beat lean, in milliseconds. This is how street bands here swing.
    LEAN = (0.0, 1.5, -4.0, -7.0)

    def __init__(self, name, late=0.0, loose=2.5, lean=0.0, uneven=0.8):
        self.r, self.late, self.loose, self.lean, self.uneven = rng(name), late, loose, lean, uneven

    def at(self, bar, step):
        ms = self.late + float(np.clip(self.r.normal(0, self.loose), -2.2 * self.loose, 2.2 * self.loose)) + self.LEAN[int(step) % 4] * self.lean
        return (bar * 16 + step) * STEP + ms * R / 1000

    def db(self, v):
        """`v` from 1 to 9 is how hard, as dB."""
        return (v - 9) * 2.6 + float(self.r.normal(0, self.uneven))


# ---------- drums ----------

class Drum:
    """One drum or cymbal, heard by several microphones. `hard` goes from 1 to 9 and picks how hard it was hit."""

    def __init__(self, folder, mics, like=r".", first=0.004, long=None, tune=1.0):
        self.mics, self.takes, self.long, self.tune, self.n = mics, {}, long, tune, {}
        root = os.path.join(SRC, folder)
        USED.add(folder.split("/")[0])
        for f in sorted(os.listdir(os.path.join(root, mics[0][0]))):
            if re.search(like, f):
                m = re.search(r"_vl?(\d+)_", f)
                self.takes.setdefault(int(m[1]) if m else 1, []).append(f)
        self.root, self.kept = root, {}
        if not self.takes:
            raise SystemExit("not found: " + folder)

    def hit(self, hard):
        layers = sorted(self.takes)
        l = layers[int(round((min(max(hard, 1), 9) - 1) / 8 * (len(layers) - 1)))]
        self.n[l] = self.n.get(l, -1) + 1
        f = self.takes[l][self.n[l] % len(self.takes[l])]
        if f not in self.kept:
            parts = [raw(os.path.join(self.root, d, f)) * 10 ** (db / 20) for d, db in self.mics]
            n = max(map(len, parts))
            a = sum(np.pad(p, (0, n - len(p))) for p in parts)
            a = a / np.abs(a).max()
            a = a[max(0, int(np.argmax(np.abs(a) > 0.03)) - 25):]
            if self.tune != 1.0:
                a = pitch(a, self.tune)
            if self.long:
                a = a[:int(self.long * R)]
                a = a * np.minimum(1, np.linspace(1, 0, len(a)) * 2.5)
            self.kept[f] = ends(a, 0.0004)
        return self.kept[f]


def beat(out, drum, hands, bar, line, db=0.0, side=0.0):
    """`line` is one bar in sixteenths: 1 to 9 is how hard, anything else is a rest."""
    for i, c in enumerate(line.replace(" ", "")):
        if c.isdigit() and c != "0":
            put(out, drum.hit(int(c)), hands.at(bar, i), db + hands.db(int(c)), side)


# The snare of a street band never stops: a carpet of quiet strokes, and accents in threes over it.
CAIXA = ["8237 2382 3382 7355", "8237 2382 3738 2566", "8237 2382 3382 7355", "8327 3283 7327 6788"]


def maracatu():
    """Big drums that walk, a bell that never agrees with them, shaken gourds and the rolling snare. No kit at all."""
    alfaia = [Drum("rusty/Samples/tom_22/mallet", [("cl", 0), ("oh", -4)], long=0.8, tune=k) for k in (1.173, 1.40)]
    kick = Drum("rusty/Samples/kick_24/kick", [("kick", 0), ("oh", -5)])
    rim = Drum("rusty/Samples/snare_14/rimshot", [("top", 0), ("btm", -9), ("oh", -1)])
    crash = Drum("rusty/Samples/crash_17/cr", [("oh", 0)], long=2.6)
    caixa = Drum("frankensnare/Samples/14p_basic", [("top", 0), ("oh", -5), ("btm", -8)], tune=1.067)
    cab = Drum("virtuosity/Samples/perc/close/cabasa", [("", 0)], long=0.2)
    bell = Player("vcsl/Idiophones/Struck Idiophones/Tubular Bells 1", r".", 0)
    low, high, street, metal = silence(), silence(), silence(), silence()
    h, hc, hb = Hands("alfaia", 2, 2.4, 0.5, 1.2), Hands("caixa2", 3, 2.6, 1.0, 1.3), Hands("gongue", 0, 2.0)
    # The low one carries the walk, the high one answers it and turns around in every fourth bar.
    walk = ["9..8 ..9. ..8. 7...", "9..8 ..9. ..8. 7.8.", "9..8 ..9. ..8. 7...", "9..8 ..9. 8.8. 9.98"]
    talk = [".... 7... 8..7 ..8.", "..7. 7..7 8..7 ..8.", ".... 7... 8..7 ..8.", "..7. 7.77 8.78 8.88"]
    roll = ["8335 3383 3533 8353", "8335 3383 3533 8366", "8335 3383 3533 8353", "8335 8338 3385 8788"]
    ring = ["9.77 .7.9 .77. 7.7.", "9.77 .7.9 .77. 7.77"]
    for bar in range(BARS):
        q = bar % 4
        rest = bar in BREAK
        for d, lines, db in ((alfaia[0], walk, 0), (alfaia[1], talk, -2)):
            beat(low if d is alfaia[0] else high, d, h, bar, lines[q] if not rest or bar >= 36 else ["9... .... 9... ....", "9..8 .... 9... ..8."][bar % 2], db, -0.25 if d is alfaia[0] else 0.3)
        beat(low, kick, h, bar, ["9... .... ..8. ....", "9..7 .... ..8. ...."][bar % 2], -2)
        if bar in B1:
            # It opens up here too: a stroke on two and four pulls it forward.
            beat(high, rim, h, bar, ".... 8... .... 8...", -3)
        beat(street, caixa, hc, bar, roll[q] if bar != 39 else "6677 7788 8888 9999", -5 if not rest else -3, -0.12)
        beat(metal, cab, hc, bar, "7364 7364 7364 7375", -6, 0.55)
        for s, c in enumerate(ring[bar % 2].replace(" ", "")):
            if c.isdigit():
                # Two iron mouths, one high and one low.
                put(metal, fall(band(bell.note(86 if c == "9" else 81, 0.16, 0.02), 700, 7000), 22), hb.at(bar, s), hb.db(int(c)) - 4, 0.4)
        if bar in (0, 16, 40):
            put(metal, crash.hit(9), h.at(bar, 0), -1, -0.45)
    low = shape(low, (30, -8), (50, 1), (80, 3), (130, 0), (320, -4), (900, -5), (3000, -4), (9000, -12))
    high = shape(high, (60, -10), (110, 1), (220, 1), (500, -2), (1500, 0), (3500, -1), (12000, -5))
    street = shape(street, (90, -18), (220, -2), (700, 0), (1800, 1), (3500, -2.5), (7000, 0), (14000, -5))
    metal = shape(metal, (300, -24), (700, -6), (1500, 0), (4000, -2), (9000, 0), (14000, -4))
    dry = level(low, -20.5) + level(high, -23.0) + level(street, -27.5) + level(metal, -33.5)
    near = around(high + street * 0.6 + low * 0.3, "yard", 0.6, 4600, 0, 0.010)
    out = dry + level(near, -30)
    out = out + level(amp(press(out, -30, 6, 12), 2.6), -28)
    out = shape(out, (40, 0), (70, 1.5), (110, 1), (180, -2), (500, -1.5), (1500, 0), (12000, 1))
    return level(amp(out / 0.9, 1.15, 0.05), -19.5)


def frevo():
    """A street band that runs: a snare that never lets go, a big drum on every second beat, a pandeiro, and a kit under it."""
    kick = Drum("rusty/Samples/kick_24/kick", [("kick", 0), ("oh", -6)])
    surdo = Drum("rusty/Samples/tom_22/mallet", [("cl", 0), ("oh", -4)], long=0.5, tune=1.173)
    caixa = Drum("frankensnare/Samples/14p_basic", [("top", 0), ("oh", -4), ("btm", -6)], tune=1.122)
    crack = Drum("rusty/Samples/snare_14/rimshot", [("top", 0), ("btm", -9), ("oh", -1)])
    tamb = Drum("vcsl/Idiophones/Struck Idiophones/Tambourine 1", [("", 0)], r"Hit", long=0.22)
    crash = Drum("rusty/Samples/crash_17/cr", [("oh", 0)], long=1.8)
    china = Drum("rusty/Samples/china_18/cn", [("oh", 0)], long=0.9)
    low, street, high, metal = silence(), silence(), silence(), silence()
    h, hc = Hands("frevo", 0, 1.8), Hands("caixa3", 1, 2.2, 1.0, 1.3)
    roll = ["8338 3383 8338 3838", "8338 3383 8383 8388", "8338 3383 8338 3838", "8338 3388 8888 8888"]
    for bar in range(BARS):
        q, rest = bar % 4, bar in BREAK
        beat(low, surdo, h, bar, [".... 9... .... 9...", ".... 9... ..7. 9..."][bar % 2] if not rest else ".... .... .... 9...", 0)
        if not rest or bar >= 36:
            beat(low, kick, h, bar, "9... 7... 9... 7...", -2)
        beat(street, caixa, hc, bar, roll[q] if bar != 39 else "6677 7788 8888 9999", -4 if not rest else -8, -0.12)
        beat(metal, tamb, hc, bar, "7485 7485 7485 7487", -6, 0.5)
        if bar in B1:
            beat(high, crack, h, bar, ".... 9... .... 9..9", -2)
        # The whole band stops on the same three strokes, at the end of every eighth bar.
        if bar % 8 == 7:
            for s in (8, 11, 14):
                put(high, crack.hit(9), h.at(bar, s), 0)
                put(metal, china.hit(8), h.at(bar, s), -7, 0.4)
        if bar in (0, 8, 16, 24, 40):
            put(metal, crash.hit(9), h.at(bar, 0), -2, -0.45)
    low = shape(low, (30, -8), (50, 1), (85, 3), (140, 0), (320, -5), (3000, -4), (9000, -12))
    street = shape(street, (90, -18), (220, -2), (700, 0), (1800, 1.5), (3500, -2), (7000, 1), (14000, -4))
    high = shape(high, (70, -12), (200, 1), (500, -2), (1500, 0), (8000, 1), (16000, -4))
    metal = shape(metal, (200, -24), (700, -8), (2000, -4), (6000, 0), (14000, -3))
    dry = level(low, -21) + level(street, -23.0) + level(high, -26.0) + level(metal, -32.0)
    out = dry + level(around(street + high, "yard", 0.4, 5200, 0, 0.008), -31)
    out = out + level(amp(press(out, -30, 6, 12), 2.4), -28)
    return level(amp(shape(out, (40, 0), (110, 1), (180, -2), (500, -1), (12000, 1)) / 0.9, 1.15, 0.05), -19.5)


def drums():
    """The kit, with a street snare rolling behind it."""
    if SONG:
        return {"maracatu": maracatu, "frevo": frevo}[SONG]()
    kick = Drum("rusty/Samples/kick_24/kick", [("kick", 0), ("oh", -7), ("sn", -16)])
    snare = Drum("rusty/Samples/snare_14/center", [("top", 0), ("btm", -9), ("oh", -1)])
    crack = Drum("rusty/Samples/snare_14/rimshot", [("top", 0), ("btm", -9), ("oh", -1)])
    hat = Drum("rusty/Samples/hihat_14/tc", [("cl", 0), ("oh", -10)])
    loose = Drum("rusty/Samples/hihat_14/open", [("cl", 0), ("oh", -8)], long=0.24)
    crash = Drum("rusty/Samples/crash_17/cr", [("oh", 0)], long=2.6)
    china = Drum("rusty/Samples/china_18/cn", [("oh", 0)], long=1.6)
    # Tuned to A, F and D, like everything else here that rings.
    toms = [Drum("rusty/Samples/tom_%d/center" % n, [("cl", 0), ("oh", -5)], tune=k) for n, k in ((14, 1.104), (15, 0.95), (18, 1.163))]
    caixa = Drum("frankensnare/Samples/14p_basic", [("top", 0), ("oh", -5), ("btm", -8)], tune=1.067)
    low, high, metal, street = silence(), silence(), silence(), silence()
    h, hc = Hands("kit", 0, 1.6), Hands("caixa", 3, 2.6, 1.0, 1.3)

    for bar in range(BARS):
        q = bar % 4
        if bar in BREAK:
            # The kit stops. What's left is the big drums of a maracatu and the roll.
            k = bar - 32
            put(low, kick.hit(9), h.at(bar, 0), 0)
            for i, (s, t, v) in enumerate([(0, 2, 9), (3, 2, 6), (6, 1, 8), (10, 2, 7), (12, 1, 8), (14, 0, 6)] if k % 2 == 0 else [(0, 2, 9), (3, 1, 7), (6, 2, 8), (8, 0, 6), (10, 1, 8), (12, 0, 7), (13, 0, 6), (14, 1, 8)]):
                put(high, toms[t].hit(v), h.at(bar, s), h.db(v) - 1, (t - 1) * -0.4)
            line = CAIXA[q] if k < 6 else ("3333 4444 5555 6666" if k == 6 else "6677 7788 8888 9999")
            beat(street, caixa, hc, bar, line, -3 + min(k, 6) * 0.5, -0.12)
            if k == 7:
                for s in (0, 6, 12):
                    put(low, kick.hit(9), h.at(bar, s), -1)
                for s, t in ((8, 0), (9, 0), (10, 1), (11, 1), (12, 1), (13, 2), (14, 2), (15, 2)):
                    put(high, toms[t].hit(9), h.at(bar, s), -2, (t - 1) * -0.5)
            if k == 0:
                put(metal, crash.hit(9), h.at(bar, 0), -1, 0.3)
            continue
        fill = bar in (7, 15, 23, 31, 47)
        if bar in B1:
            # Straight through: the kick on every beat and the hats between them.
            beat(low, kick, h, bar, ["9... 8..6 9... 8...", "9... 8... 9..7 8.7."][bar % 2])
            beat(high, crack, h, bar, ".... 9... .... 9..." if not fill else ".... 9... .... 9.89", -1)
            beat(high, snare, h, bar, ["...2 ..2. .2.. ..2.", ".2.. ..2. .3.2 ...."][bar % 2], -3)
            beat(metal, loose, h, bar, "..8. ..8. ..8. ..8.", -7, 0.35)
            beat(metal, hat, h, bar, "7.44 6.44 7.44 6.44", -9, 0.35)
        else:
            # The kick follows the riff, in threes against the beat.
            line = ["9..7 ..8. 8..8 ..7.", "9..7 ..8. 9.7. ..8.", "9..7 ..8. 8..8 ..7.", "9... ..9. 9.8. 8.7."][q]
            beat(low, kick, h, bar, line)
            beat(high, crack, h, bar, ".... 9... .... 9..." if not fill else ".... 9... 8... ....", -1)
            beat(high, snare, h, bar, ["..2. ..2. .2.. ..2.", ".2.. ..3. .2.. .2.3"][bar % 2], -3)
            beat(metal, hat, h, bar, "8.6. 7.6. 8.6. 7.65", -7, 0.35)
        beat(street, caixa, hc, bar, CAIXA[q] if bar not in B1 else CAIXA[q].replace("8", "7"), -4 if bar in A2 else -5.5, -0.12)
        if fill:
            for s, t, v in [(9, 0, 8), (10, 0, 8), (12, 1, 9), (13, 1, 8), (14, 2, 9), (15, 2, 9)] if bar != 47 else [(8, 0, 9), (9, 0, 8), (10, 0, 9), (11, 1, 8), (12, 1, 9), (13, 2, 8), (14, 2, 9), (15, 2, 9)]:
                put(high, toms[t].hit(v), h.at(bar, s), h.db(v) - 1, (t - 1) * -0.5)
        if bar in (0, 8, 16, 24, 40):
            put(metal, crash.hit(9), h.at(bar, 0), -1, -0.45)
        if bar in (4, 12, 20, 28, 44):
            put(metal, china.hit(8), h.at(bar, 0), -5, 0.5)

    low = shape(low, (30, -8), (48, 1), (75, 2.5), (120, 0), (300, -7), (900, -6), (3000, -1), (6000, 0), (12000, -8))
    high = shape(high, (70, -12), (130, 0), (210, 2), (450, -2.5), (1500, 0), (3500, -2), (8000, 1), (16000, -4))
    metal = shape(metal, (150, -24), (400, -9), (1500, -4), (3500, -4), (8000, 0), (14000, -3))
    street = shape(street, (90, -18), (220, -2), (700, 0), (1800, 1), (3500, -2.5), (7000, 0), (14000, -5))
    dry = level(low, -21.5) + level(high, -22.0) + level(metal, -33.0) + level(street, -28.5)
    near = around(high + metal * 0.25 + street * 0.6, "yard", 0.5, 5200, 0, 0.008)
    out = dry + level(near, -31)
    # Pressed hard and mixed back under itself: that's where the weight comes from.
    squeezed = amp(press(out, -30, 6, 12), 3.0)
    out = out + level(squeezed, -27)
    out = shape(out, (40, 0), (70, 1.5), (110, 1), (180, -2), (500, -1.5), (1500, 0), (12000, 1))
    return level(amp(out / 0.9, 1.15, 0.05), -19.5)


# ---------- the riff ----------

# (sixteenth, half tones above the root, length, open or muted). This is the hook that's always there.
RIFF = [
    [(0, 0, 2.6, "o"), (3, 0, 1, "m"), (4, 0, 1, "m"), (6, 3, 1.7, "o"), (8, 0, 1, "m"), (9, 0, 1, "m"), (11, 5, 2.4, "o"), (14, 3, 1.8, "o")],
    [(0, 0, 2.6, "o"), (3, 0, 1, "m"), (4, 0, 1, "m"), (6, 0, 1, "m"), (8, -2, 1.7, "o"), (10, -2, 1, "m"), (11, -1, 1.0, "o"), (12, 0, 2.6, "o"), (15, 0, 1, "m")],
    [(0, 0, 2.6, "o"), (3, 0, 1, "m"), (4, 0, 1, "m"), (6, 3, 1.7, "o"), (8, 0, 1, "m"), (9, 0, 1, "m"), (11, 5, 2.4, "o"), (14, 3, 1.8, "o")],
    [(0, 0, 2.6, "o"), (3, 0, 1, "m"), (4, 0, 1, "m"), (6, 7, 1.7, "o"), (8, 6, 1.7, "o"), (10, 5, 1.7, "o"), (12, 3, 1.7, "o"), (14, 1, 1.9, "o")],
]
# Under the other chords it stays on one note and only pushes into the next bar.
PUSH = [(0, 0, 2.6, "o"), (3, 0, 1, "m"), (4, 0, 1, "m"), (6, 0, 1.7, "o"), (8, 0, 1, "m"), (9, 0, 1, "m"), (11, 0, 2.4, "o"), (14, 0, 1.8, "o")]
OPEN = [(0, 0, 5.8, "o"), (6, 0, 5.8, "o"), (12, 0, 2.0, "o"), (14, 0, 1.9, "o")]

if SONG == "frevo":
    # Chords between the beats, short, and a run into the next bar.
    chop = lambda *k: [(0, 0, 1.6, "o"), (2, 0, 1, "m")] + [(s, n, 1.5, "o") for s, n in zip((4, 6, 10, 12, 14), k)] + [(8, 0, 1, "m")]
    RIFF = [sorted(chop(*k)) for k in ((0, 3, 3, 0, -2), (0, 3, 5, 3, 0), (0, 3, 3, 0, -2), (7, 5, 3, 1, 0))]
    PUSH = sorted(chop(0, 0, 0, 0, 0))
    OPEN = [(0, 0, 1.8, "o"), (3, 0, 2.6, "o"), (6, 0, 1.8, "o"), (8, 0, 1.8, "o"), (11, 0, 2.6, "o"), (14, 0, 1.8, "o")]
elif SONG:
    # Every bar steps like the big drums do, and answers itself at the end.
    walk = lambda *k: [(s, n, l, "o") for (s, l), n in zip(((0, 2.7), (3, 2.7), (6, 3.6), (10, 1.8), (12, 1.8), (14, 1.8)), k)]
    RIFF = [walk(0, 0, -2, 0, 3, 0), walk(0, 0, 5, 3, 0, -2), walk(0, 0, -2, 0, 3, 5), walk(0, 0, 7, 5, 3, 1)]
    PUSH = walk(0, 0, 0, 0, 0, 0)
    OPEN = [(0, 0, 2.7, "o"), (3, 0, 6.6, "o"), (10, 0, 3.8, "o"), (14, 0, 1.9, "o")]


def riff(bar):
    """(sixteenth, key, length, how) for this bar."""
    root = CHORDS[PLAN[bar]][0]
    after = CHORDS[PLAN[(bar + 1) % BARS]][0]
    if bar in BREAK:
        return [(0, 38, 15.5, "o")] if bar % 2 == 0 else [(0, 38, 7.5, "o"), (11, 38, 2.4, "o"), (14, 39, 1.8, "o")]
    if PLAN[bar] == "Dm" and bar not in B1:
        return [(s, 38 + k, l, w) for s, k, l, w in RIFF[bar % 4]]
    line = OPEN if bar in B1 else PUSH
    out = [(s, root + k, l, w) for s, k, l, w in line]
    if after != root and abs(after - root) > 1:
        # One step before the next chord.
        out[-1] = (14, after + (1 if after < root else -1) if bar not in B1 else root, 1.9, "o")
    return out


def bass():
    sus = Player("growlybass/sustain", r"_ff_", -12)
    short = Player("growlybass/staccato", r"\.wav", -12)
    out, sub = silence(), silence()
    h = Hands("bass", 4, 2.0)
    for bar in range(BARS):
        if bar in B1:
            root = CHORDS[PLAN[bar]][0]
            after = CHORDS[PLAN[(bar + 1) % BARS]][0]
            line = [(0, root, 2, 9), (3, root, 1, 7), (4, root, 2, 8), (6, root + 12, 1.5, 7), (8, root, 2, 8), (11, root, 1, 7), (12, root + 7, 1.8, 8), (14, after + (1 if after < root else -1 if after > root else 12), 1.8, 7)]
            line = [(s, k if k > 30 else k + 12, l, v) for s, k, l, v in line]
        else:
            line = [(s, k, l * (1.0 if w == "o" else 0.75), 9 if w == "o" else 7) for s, k, l, w in riff(bar)]
        for s, k, l, v in line:
            a = (sus if l > 1.2 else short).note(k, l * STEP / R, 0.03)
            at = h.at(bar, s)
            put(out, a, at, h.db(v))
            t = np.arange(int(l * STEP * 1.02)) / R
            f = 440 * 2 ** ((k - 69) / 12)
            f = f if f < 62 else f / 2
            put(sub, ends(np.sin(TAU * f * t) * np.exp(-t * 1.2), 0.004, 0.02), at, h.db(v))
    clean = shape(press(out, -20, 4, 25), (28, -14), (55, 0), (110, 1), (260, -2), (700, -5), (2500, -14), (6000, -30))
    dirt = amp(shape(level(out, -16), (60, -14), (150, 0), (500, 2), (1200, 3), (3000, 0)), 9.0)
    dirt = shape(dirt, (90, -20), (180, -3), (700, 0), (1400, 1), (2400, -4), (4200, -16), (8000, -40))
    mono = level(clean, -20) + level(dirt, -27) + level(shape(sub, (25, -10), (40, 0), (90, 0), (160, -20)), -27)
    return level(shape(mono, (35, 0), (75, 2.5), (110, 1), (170, -2), (300, -2), (800, -1), (2000, 0)), -20.5)


STRINGS = ((0, 0), (7, 0), (12, 0))


def guitars():
    """Two tired guitars, one on each side, tuned down to D and turned up too far. And a viola caipira between them."""
    twang = Player("guitars/Samples/black/ord", r"[a-g]b?[345]_f_rr[12]", -12)
    short = Player("guitars/Samples/black/stac", r"[a-g]b?[345]_rr\d", -12)
    sides = []
    for side in range(2):
        di = silence()
        h = Hands("guitar%d" % side, 2 + side * 5, 2.8)
        for bar in range(BARS):
            for s, k, l, w in riff(bar):
                k = k if k >= 38 else k + 12
                if bar in BREAK and side == 1:
                    continue
                voices = [(k, 0), (k + 7, -2), (k + 12, -3)] if w == "o" else [(k, 0), (k + 7, -6)]
                at = h.at(bar, s)
                down = 1 if s % 4 < 2 else -1
                for i, (n, db) in enumerate(voices[::down]):
                    n = n + (0.05 if side else -0.04)
                    a = (twang if w == "o" else short).note(n, l * STEP / R if w == "o" else 0.085, 0.025)
                    if w == "m":
                        a = fall(band(a, None, 2600), 16)
                    put(di, a, at + i * 0.0045 * R, db + h.db(9 if w == "o" else 8) + (0 if w == "o" else 8))
        di = di[0]
        di = shape(level(di, -18), (60, -20), (110, -3), (400, 0), (900, 4), (2500, 5), (6000, 0))
        s = amp(di, 5.5 if side else 6.5)
        # The box the speaker sits in: nothing below, a chest, and very little above 5000.
        box = [(70, -26), (105, 0), (180, 1), (420, -4), (1100, 0), (2100, 2.5 - side), (3300, -2), (4700, -8), (7000, -26), (12000, -60)]
        sides.append(shape(s, *box)[0])
    wide = np.stack([sides[0] + sides[1] * 0.18, sides[1] + sides[0] * 0.18])
    wide = wide + level(around(wide, "shed", 0.35, 3000, 0, 0.006), lufs(wide) - 13)

    # In B and the break the viola runs in sixteenths. Its strings come in pairs, one of them an octave up.
    v = silence()
    steel = Player("shinyguitar/Samples/acoustic", r"^[a-g]b?\d_vl4_", 0)
    stick = Player("vcsl/Chordophones/Composite Chordophones/Strumstick/Finger", r"rr1", 0)
    h = Hands("viola", 0, 2.6, 0.7, 1.2)
    walk = [0, 2, 1, 3, 2, 1, 4, 2, 3, 1, 2, 0, 3, 2, 4, 1]
    for bar in [*B1, *BREAK]:
        tones = CHORDS[PLAN[bar]][1]
        ladder = [k for k in range(50, 80) if k % 12 in tones][:5]
        for s, i in enumerate(walk):
            if bar in BREAK and s % 8 in (1, 5, 7):
                continue
            k = ladder[i]
            hard = 9 if s in (0, 3, 6, 10, 12) else 5
            at = h.at(bar, s)
            long = (3.2 if hard == 9 else 1.8) * STEP / R
            put(v, steel.note(k, long, 0.08), at, h.db(hard), -0.15)
            put(v, stick.note(k + 12 + 0.06, long, 0.08), at + 0.006 * R, h.db(hard) - 7, 0.2)
    # The end of the riff in the break: the viola says the first half of the tune, alone.
    for bar, line in zip(BREAK, [TUNE[0], TUNE[1], [], [], TUNE[0], TUNE[3], [], []]):
        for s, k, l in line:
            for d, db, side in ((0, 0, -0.1), (12.05, -8, 0.15)):
                put(v, steel.note(k + d, (l + 1) * STEP / R, 0.12), h.at(bar, s) + (d > 0) * 0.008 * R, h.db(9) + db + 3, side)
    v = shape(v, (90, -20), (200, -3), (500, -1), (1500, 1), (3000, -1), (6000, 0), (12000, -5))
    v = amp(level(v, -20), 1.6, 0.05)
    v = level(v, -20)
    v = v + level(around(v, "arcade", 0.9, 4200, 0, 0.02), -31)
    # In A only the guitars play, so the two are weighed by section.
    wide = level(wide, -20)
    out = wide * bars_at(((*A1, *A2), 0), (B1, -2.5), (BREAK, -6)) + v * 10 ** (-5.5 / 20)
    return level(shape(out, (90, -1), (170, -3), (320, -3), (900, -2), (2000, 1), (6000, 2)), -21.5)


def bars_at(*parts):
    """A line that is this many dB in these bars, and moves in between."""
    x = np.zeros(BARS)
    for bars, db in parts:
        for b in bars:
            x[b] = db
    g = np.repeat(10 ** (x / 20), 16 * STEP)
    n = len(g)
    t = np.minimum(np.arange(n), n - np.arange(n)) / R
    k = np.exp(-(t / 0.02) ** 2)
    return np.fft.irfft(np.fft.rfft(g) * np.fft.rfft(k / k.sum()), n)


# ---------- the tune ----------

# (sixteenth, key, length). It starts before the beat and stumbles in threes, like people singing while they walk.
TUNE = [
    [(2, 69, 1), (3, 74, 3), (6, 77, 3), (9, 76, 1), (10, 74, 2), (12, 73, 2), (14, 74, 2)],
    [(0, 69, 5), (8, 70, 1), (9, 69, 1), (10, 67, 2), (12, 64, 2), (14, 65, 2)],
    [(2, 69, 1), (3, 74, 3), (6, 79, 3), (9, 77, 1), (10, 76, 2), (12, 74, 2), (14, 76, 2)],
    [(0, 77, 3), (3, 76, 3), (6, 74, 9)],
]
# The long one, over B.
LONG = [
    [(0, 74, 6), (6, 77, 4), (10, 79, 2), (12, 77, 4)],
    [(0, 76, 6), (6, 79, 4), (10, 81, 2), (12, 79, 4)],
    [(0, 77, 3), (3, 76, 3), (6, 74, 9)],
    [],
    [(0, 74, 6), (6, 77, 4), (10, 79, 2), (12, 77, 4)],
    [(0, 76, 6), (6, 79, 4), (10, 81, 2), (12, 82, 4)],
    [(0, 81, 6), (6, 79, 2), (8, 77, 4), (12, 72, 4)],
    [(0, 76, 6), (6, 73, 4), (10, 69, 5)],
    [(0, 70, 3), (3, 74, 3), (6, 79, 6), (12, 77, 4)],
    [(0, 76, 3), (3, 73, 3), (6, 76, 6), (12, 79, 4)],
    [(0, 77, 6), (6, 74, 6), (12, 69, 4)],
    [(0, 74, 3), (3, 77, 3), (6, 82, 6), (12, 81, 4)],
    [(0, 79, 12), (12, 75, 4)],
    [(0, 82, 3), (3, 79, 3), (6, 75, 9)],
    [(0, 76, 3), (3, 77, 3), (6, 76, 2), (8, 73, 8)],
    [(0, 73, 3), (3, 76, 3), (6, 79, 2), (8, 81, 8)],
]

if SONG == "frevo":
    # Fast, and full of jokes: the trumpets ask, everybody runs down the stairs to answer.
    TUNE = [
        [(0, 74, 1), (1, 73, 1), (2, 74, 1), (3, 76, 1), (4, 77, 2), (6, 74, 2), (8, 69, 3), (11, 69, 1), (12, 74, 2), (14, 77, 2)],
        [(0, 77, 1), (1, 76, 1), (2, 77, 1), (3, 79, 1), (4, 81, 2), (6, 77, 2), (8, 74, 3), (11, 74, 1), (12, 77, 2), (14, 81, 2)],
        [(0, 82, 1), (1, 81, 1), (2, 79, 1), (3, 77, 1), (4, 76, 1), (5, 77, 1), (6, 79, 1), (7, 76, 1), (8, 77, 1), (9, 76, 1), (10, 74, 1), (11, 73, 1), (12, 74, 2), (14, 69, 2)],
        [(0, 74, 2), (3, 74, 1), (4, 77, 2), (7, 77, 1), (8, 81, 3), (12, 74, 3)],
    ]

    def asks(bar):
        tones = CHORDS[PLAN[bar]][1]
        up = [k for k in range(69, 84) if k % 12 in tones]
        return [(s, up[min(i, len(up) - 1)], l) for s, i, l in ((0, 2, 2), (2, 1, 1), (3, 2, 2), (5, 3, 1), (6, 3, 2), (8, 2, 2), (10, 1, 1), (11, 2, 1), (12, 3, 3))]

    def runs(bar):
        tones = CHORDS[PLAN[bar]][1]
        steps = [k for k in range(62, 84) if k % 12 in ((2, 4, 5, 7, 9, 10, 1) if PLAN[bar] == "A" else (2, 3, 5, 7, 9, 10, 0) if PLAN[bar] == "Eb" else (2, 4, 5, 7, 9, 10, 0))]
        top = max(i for i, k in enumerate(steps) if k % 12 in tones)
        line = [(s, steps[top - s], 1) for s in range(8)]
        end = [k for k in range(66, 80) if k % 12 in tones]
        return line + [(8, end[0], 2), (11, end[1], 1), (12, end[min(2, len(end) - 1)], 3)]

    LONG = [(asks if b % 2 == 0 else runs)(b) for b in B1]
    HOME = {b: (asks if b % 2 == 0 else runs)(b) for b in (12, 13, 14, 15, 44, 45, 46, 47)}
elif SONG:
    # Longer notes that lean on each other: one sings, everybody answers.
    TUNE = [
        [(0, 74, 3), (3, 72, 3), (6, 74, 2), (8, 77, 4), (12, 74, 3)],
        [(0, 72, 3), (3, 70, 3), (6, 69, 8)],
        [(0, 74, 3), (3, 76, 3), (6, 77, 2), (8, 79, 4), (12, 77, 3)],
        [(0, 76, 3), (3, 73, 3), (6, 74, 9)],
    ]
    LONG = [
        [(0, 77, 8), (8, 74, 4), (12, 70, 4)],
        [(0, 79, 8), (8, 76, 4), (12, 72, 4)],
        [(0, 81, 6), (6, 77, 6), (12, 74, 4)],
        [(0, 74, 10)],
        [(0, 82, 8), (8, 77, 4), (12, 74, 4)],
        [(0, 79, 6), (6, 76, 6), (12, 79, 4)],
        [(0, 81, 8), (8, 77, 7)],
        [(0, 76, 6), (6, 73, 4), (10, 76, 5)],
        [(0, 74, 6), (6, 79, 6), (12, 82, 4)],
        [(0, 81, 6), (6, 76, 6), (12, 73, 4)],
        [(0, 74, 6), (6, 77, 6), (12, 81, 4)],
        [(0, 82, 10), (12, 77, 4)],
        [(0, 79, 6), (6, 75, 6), (12, 79, 4)],
        [(0, 82, 12)],
        [(0, 81, 4), (4, 79, 4), (8, 76, 7)],
        [(0, 73, 4), (4, 76, 4), (8, 81, 7)],
    ]
    HOME = {12: [(0, 74, 6), (6, 79, 9)], 13: [(0, 77, 3), (3, 74, 3), (6, 70, 9)], 14: [(0, 75, 8), (8, 79, 7)], 15: [(0, 76, 6), (6, 73, 9)],
            44: [(0, 77, 6), (6, 74, 9)], 45: [(0, 79, 6), (6, 76, 9)], 46: [(0, 82, 6), (6, 79, 6), (12, 74, 4)], 47: [(0, 76, 3), (3, 77, 3), (6, 76, 2), (8, 73, 7)]}


def tune(bar):
    if bar in B1:
        return LONG[bar - 16]
    if bar in range(8, 12) or bar in range(40, 44):
        return TUNE[bar % 4]
    if SONG and bar not in BREAK:
        return HOME.get(bar, [])
    if bar == 12:
        return [(0, 70, 6), (6, 74, 6), (12, 79, 4)]
    if bar == 13:
        return [(0, 77, 3), (3, 74, 3), (6, 70, 9)]
    if bar == 14:
        return [(0, 75, 6), (6, 79, 6), (12, 82, 4)]
    if bar == 15:
        return [(0, 81, 6), (6, 79, 2), (8, 76, 4), (12, 73, 4)]
    if bar in range(44, 48):
        return [[(0, 77, 6), (6, 74, 6), (12, 77, 4)], [(0, 79, 6), (6, 76, 6), (12, 79, 4)], [(0, 82, 6), (6, 79, 6), (12, 74, 4)], [(0, 76, 3), (3, 77, 3), (6, 76, 2), (8, 73, 7)]][bar - 44]
    return []


def under(key, bar, least=3):
    """The next note of the chord below."""
    k = key - least
    while k % 12 not in CHORDS[PLAN[bar]][1]:
        k -= 1
    return k


# Short answers of the brass in the holes of the riff. Bars of A without the tune: (sixteenth, length).
ANSWERS = [[], [(4, 1), (6, 1), (10, 2)], [], [(2, 1), (3, 2), (14, 2)], [(3, 1), (6, 3)], [(3, 1), (6, 1), (8, 1), (11, 4)], [(3, 1), (6, 3)], [(0, 1), (3, 1), (6, 1), (8, 1), (10, 1), (12, 3)]]


def heat():
    """The brass, a lead guitar that sings with it, and hand percussion. For when the street is full."""
    stac = Player("vsco/Brass/Trumpet/stac", r"_v3_", 12)
    sus = Player("vsco/Brass/Trumpet/sus", r"_v3_", 12)
    bone = Player("vsco/Brass/OldTrombone/Short", r"_v3_", 12)
    long = Player("vsco/Brass/OldTrombone/Sustain", r"_v4_1", 12)
    drop = Player("vsco/Brass/OldTrombone/Fall", r".", 12)
    tuba = Player("tuba/Samples", r"_s_vl4_rr\d_dyn", 12)
    sax = Player("bearsax/Samples", r"_vl4_rr", 12)
    twang = Player("guitars/Samples/black/ord", r"[a-g]b?[456]_f_rr[12]", -12)
    brass, reeds, lead = silence(), silence(), silence()
    # Six people, each a little out of tune and late in their own way.
    who = [Hands("brass%d" % i, 3 + 2.2 * i, 3.4, 0.4, 1.0) for i in range(6)]
    off = [0.05, -0.07, 0.04, -0.05, 0.02, -0.04]

    def blow(i, bar, s, key, l, hard, side):
        """One note of one player. Long ones start hard, step back and grow again."""
        sec = l * STEP / R
        low = i >= 2
        if l <= 2:
            a = (bone if low else stac).note(key + off[i], min(sec * 0.92, 0.30), 0.05)
        else:
            a = (long if low else sus).note(key + off[i], sec * 0.95, 0.06)
            t = np.linspace(0, 1, len(a))
            a = a * (0.62 + 0.38 * np.exp(-t * 7) + 0.42 * t ** 2)
        put(brass, a, who[i].at(bar, s), who[i].db(hard) - (2 if low else 0), side)

    for bar in range(BARS):
        line = tune(bar)
        for s, k, l in line:
            hard = 9 if s in (0, 3, 6) else 8
            blow(0, bar, s, k, l, hard, -0.35)
            blow(1, bar, s, under(k, bar), l, hard - 1, 0.4)
            blow(2, bar, s, k - 12, l, hard, 0.15)
            if l > 2:
                blow(3, bar, s, under(k - 12, bar, 4), l, hard - 1, -0.15)
            # The guitar sings the same an octave up in the strings, and slides into the long ones.
            a = twang.note(k, l * STEP / R, 0.05)
            t = np.arange(len(a)) / R
            wob = 1 + 0.006 * np.sin(TAU * 5.6 * t) * np.clip((t - 0.16) * 5, 0, 1) - (0.045 * np.exp(-t * 45) if l > 2 else 0)
            put(lead, np.interp(np.cumsum(wob), np.arange(len(a)), a) * np.exp(t * 0.8), who[4].at(bar, s) - 0.004 * R, 0)
        if not line and bar in (*A1, *A2):
            tones = CHORDS[PLAN[bar]][1]
            top = [k for k in range(70, 82) if k % 12 in tones][0]
            for s, l in ANSWERS[bar % 8]:
                keys = [top, under(top, bar), under(top - 12, bar, 0), under(top - 12, bar, 4)]
                for i, k in enumerate(keys):
                    blow(i, bar, s, k, l, 9, (-0.4, 0.4, 0.15, -0.15)[i])
        if bar in B1 and not line:
            for s, l in ((4, 1), (6, 1), (8, 2), (11, 1), (12, 3)):
                for i, k in enumerate((74, 69, 65, 62)):
                    blow(i, bar, s, k, l, 8, (-0.4, 0.4, 0.15, -0.15)[i])
        if bar in BREAK:
            # Low brass, waiting: D, then the note above it that doesn't belong.
            if bar % 2 == 0:
                for i, k in ((2, 50 if PLAN[bar] == "Dm" else 51), (3, 57 if PLAN[bar] == "Dm" else 58), (5, 62 if PLAN[bar] == "Dm" else 63)):
                    blow(i, bar, 0, k, 29, 7, (0, 0, 0.3, -0.3, 0, 0)[i])
            if bar == 39:
                for n, s in enumerate((0, 3, 6, 8, 10, 12, 13, 14, 15)):
                    for i, k in enumerate((73, 69, 64, 57)):
                        blow(i, bar, s, k, 1 if s < 15 else 1, 6 + n * 3 / 8, (-0.4, 0.4, 0.15, -0.15)[i])
        # The low end of the band doubles the open notes of the riff.
        for s, k, l, w in riff(bar):
            if w == "o" and bar not in BREAK:
                k = k if k >= 34 else k + 12
                sec = min(l * STEP / R, 0.42)
                put(reeds, tuba.note(k, sec, 0.06), who[5].at(bar, s), who[5].db(8), 0.0)
                put(reeds, sax.note(k + 12, sec, 0.05), who[4].at(bar, s), who[4].db(8) - 2, -0.3)
        if bar in (3, 11, 15, 23, 31, 43):
            put(brass, drop.note({"Dm": 57, "A": 57}.get(PLAN[bar], 58), 0.75, 0.1), who[3].at(bar, 13), 0, 0.3)

    brass = shape(brass, (90, -16), (200, -2), (500, 0), (1200, 1.5), (2600, 0), (4200, -4), (8000, -5), (14000, -14))
    brass = amp(press(level(brass, -19), -21, 3, 25), 2.4, 0.18)
    reeds = amp(shape(level(reeds, -19), (60, -8), (120, 0), (900, 1), (3000, -4), (6000, -12)), 2.6, 0.18)
    lead = shape(amp(shape(level(lead, -18), (120, -14), (400, 0), (1200, 4), (4000, 2)), 12.0), (150, -26), (320, -3), (800, 1), (1700, 1.5), (3000, -3), (4600, -12), (7000, -32), (12000, -60))
    lead = lead + level(around(lead, "echo", 1.1, 2600, 0, 0.11), lufs(lead) - 9)

    # Hands: shaken, scraped and slapped sixteenths, and a pair of big drums from a maracatu.
    p = silence()
    tamb = Drum("vcsl/Idiophones/Struck Idiophones/Tambourine 1", [("", 0)], r"Hit", long=0.3)
    cab = Drum("virtuosity/Samples/perc/close/cabasa", [("", 0)], long=0.2)
    conga = Drum("virtuosity/Samples/perc/close/conga", [("", 0)], r"HitN_(51|101)", long=0.4, tune=1.061)
    big = Drum("rusty/Samples/tom_22/mallet", [("cl", 0), ("oh", -4)], long=0.9, tune=1.173)
    ht = Hands("shake", 0, 3, 1.0, 1.4)
    for bar in range(BARS):
        beat(p, cab, ht, bar, "7354 7354 7354 7365", -9, 0.55)
        if bar in BREAK and bar < 36:
            beat(p, big, ht, bar, ["9... .... ..7. ....", "9..7 .... 8... ..7."][bar % 2], 0, 0.0)
            continue
        beat(p, tamb, ht, bar, ["..5. 8.5. ..5. 8.55", "..5. 8.5. .56. 8.5."][bar % 2], -8, -0.55)
        beat(p, conga, ht, bar, ["...6 ..7. ..6. 7..6", "6..7 ..7. .67. 7.56"][bar % 2], -5, 0.3)
        beat(p, big, ht, bar, ["9..7 ..8. ..8. ..7.", "9... ..8. 9..7 ..8."][bar % 2], 0, 0.0)
    p = shape(p, (45, -10), (80, 0), (300, -2), (2000, 0), (3500, -3), (8000, 0), (14000, -6))

    wind = level(brass, -21.5) + level(reeds, -25.5)
    out = wind + level(around(wind, "square", 0.8, 4200, 0, 0.016), -30) + level(lead, -24.5) + level(p, -27)
    out = shape(out, (70, 0), (180, -3), (400, -2), (1300, -2), (2600, 0.5), (9000, 1.5))
    return level(press(out, -20, 2, 30), -21)


# ---------- far away, and always there ----------

def pulse():
    """What never stops: a soft big drum like a slow heart, a plucked thumb piano, breath and a low D."""
    big = Drum("rusty/Samples/tom_22/mallet", [("cl", 0), ("oh", -6)], long=1.2, tune=1.173)
    cab = Drum("virtuosity/Samples/perc/close/cabasa", [("", 0)], long=0.2)
    brush = Drum("rusty/Samples/snare_14/brush", [("top", 0), ("oh", -4)], long=0.3)
    tines = Player("vcsl/Idiophones/Plucked Idiophones/Mbira Mavembe (Gandanga), Zimbabwe, Low G", r".", 0)
    pick = Player("growlybass/staccato", r"\.wav", -12)
    low, air, keys, thumb = silence(), silence(), silence(), silence()
    h, ht = Hands("heart", 0, 2), Hands("pulse", 0, 3, 1.0, 1.4)
    figure = [
        [(0, 50, 9), (3, 57, 6), (6, 62, 8), (10, 60, 7), (12, 57, 5)],
        [(0, 50, 8), (3, 57, 6), (6, 65, 8), (8, 64, 6), (10, 62, 7), (14, 57, 5)],
        [(0, 50, 9), (3, 57, 6), (6, 62, 8), (10, 60, 7), (12, 57, 5), (15, 57, 4)],
        [(0, 50, 8), (3, 57, 6), (6, 67, 7), (8, 65, 7), (10, 62, 7), (12, 60, 5), (14, 57, 5)],
    ]
    for bar in range(BARS):
        beat(low, big, h, bar, ["9... ..7. .... ....", "9... ..7. ..6. ...."][bar % 2])
        beat(air, cab, ht, bar, "5243 5243 5243 5254", -4, 0.4)
        beat(air, brush, ht, bar, "..3. 6..3 ..3. 6.3.", 0, -0.3)
        for s, k, v in figure[bar % 4]:
            put(keys, tines.note(k, 5 * STEP / R, 0.3), ht.at(bar, s), ht.db(v), 0.25 if k > 58 else -0.2)
        for s in (0, 3, 6, 8, 11, 14):
            put(thumb, band(pick.note(38, 0.11, 0.05), None, 700), h.at(bar, s), h.db(8 if s in (0, 6) else 6))
    t = np.arange(WHOLE) / WHOLE
    # A low D that breathes once every four bars. Whole turns, so that it closes.
    drone = sum(np.sin(TAU * round(f * WHOLE / R) * t + i) * g for i, (f, g) in enumerate([(73.42, 1.0), (73.6, 0.8), (110.0, 0.35), (146.9, 0.28), (147.3, 0.22), (220.2, 0.06)]))
    drone = np.stack([drone, np.roll(drone, 900)]) * (0.62 + 0.38 * np.sin(TAU * 12 * t - 1.2))
    drone = amp(level(drone, -20), 1.5, 0.2)
    keys = shape(keys, (100, -8), (250, 0), (900, 0), (1200, -5), (1600, -7), (2500, -4), (6000, -8))
    keys = keys + level(around(keys, "alley", 1.6, 2600, 0, 0.16), lufs(keys) - 8)
    out = level(shape(low, (30, -8), (55, 0), (110, 0), (400, -8), (2000, -16)), -28) + level(shape(air, (300, -20), (1500, -3), (4000, -2), (9000, 0)), -36.5)
    out = out + level(keys, -29.5) + level(thumb, -31) + level(drone, -34)
    return level(out, -24.5)


def street():
    """The same piece, played by a band some streets away. This is all there is when nobody is around."""
    stac = Player("vsco/Brass/Trumpet/stac", r"_v3_", 12)
    sus = Player("vsco/Brass/Trumpet/sus", r"_v3_", 12)
    long = Player("vsco/Brass/OldTrombone/Sustain", r"_v4_1", 12)
    tuba = Player("tuba/Samples", r"_s_vl[34]_rr\d_dyn", 12)
    caixa = Drum("frankensnare/Samples/14p_basic", [("top", 0), ("oh", -3)], tune=1.067)
    big = Drum("rusty/Samples/kick_24/kick", [("oh", 0)])
    a = silence()
    d = silence()
    who = [Hands("far%d" % i, 4 * i, 6, 0.6, 1.5) for i in range(4)]
    hd = Hands("fardrums", 0, 4, 1.0, 1.5)
    for bar in range(BARS):
        beat(d, caixa, hd, bar, CAIXA[bar % 4], -5)
        beat(d, big, hd, bar, ["6... 9... 6... 9..7", "6... 9..6 ..6. 9..."][bar % 2], 1)
        # In the first bars they play the tune too, so you know it long before it comes close.
        line = TUNE[bar] if bar < 4 else tune(bar)
        for s, k, l in line:
            sec = l * STEP / R
            for i, (n, p) in enumerate(((k + 0.08, sus if l > 2 else stac), (k - 0.09, sus if l > 2 else stac), (k - 12, long))):
                put(a, p.note(n, sec * 0.95, 0.07), who[i].at(bar, s), who[i].db(8) - (3 if i == 1 else 0))
        root = CHORDS[PLAN[bar]][0]
        root = root if root > 34 else root + 12
        for s, k in ((0, root), (6, root), (8, root + 7), (14, root)) if bar not in BREAK else ((0, 38),):
            put(a, tuba.note(k, 0.3, 0.06), who[3].at(bar, s), who[3].db(8) - 1)
    # A lot of houses in between: no edges, long answers, and the wind carries it away now and then.
    both = level(a, -20) + level(d, -21)
    both = shape(both, (45, -14), (90, -1), (250, 0), (600, 0), (1000, -6), (1800, -18), (3500, -38), (8000, -70))
    far = level(both, -25) + level(around(both, "far", 2.4, 1300, 0, 0.05, 120), -22)
    t = np.arange(WHOLE) / WHOLE
    wave = 0.80 + 0.20 * np.sin(TAU * t * 7) * np.sin(TAU * t * 4 + 1)
    far = far * np.stack([wave, np.roll(wave, WHOLE // 29)])
    crowd = band(raw(find("crowd_shouting_0.ogg")), 200, 1300)
    n = min(len(crowd) - R, WHOLE)
    turn = WHOLE // max(1, math.ceil(WHOLE / n))
    piece = crowd[:turn + R].copy()
    fade = np.linspace(0, 1, R)
    piece[:R] = piece[:R] * np.sqrt(fade) + piece[turn:turn + R] * np.sqrt(1 - fade)
    crowd = np.resize(piece[:turn], WHOLE)
    out = level(far, -24) + level(np.stack([crowd, np.roll(crowd, 7777)]), -40)
    return level(out, -24)


# ---------- what only comes when you earn it, or when they come for you ----------

def flow():
    """For somebody who lands right again and again: bright plucked sixteenths that run through the chords, and the
    small hand percussion of a street band."""
    wood = Player("vcsl/Idiophones/Struck Idiophones/Balafon/Hard Mallet", r".", 0)
    stick = Player("vcsl/Chordophones/Composite Chordophones/Strumstick/Finger", r"rr1", 0)
    tines = Player("vcsl/Idiophones/Plucked Idiophones/Mbira Mavembe (Gandanga), Zimbabwe, Low G", r".", 0)
    tamb = Drum("vcsl/Idiophones/Struck Idiophones/Tambourine 1", [("", 0)], r"Hit", long=0.3)
    cab = Drum("virtuosity/Samples/perc/close/cabasa", [("", 0)], long=0.2)
    keys, strings, p = silence(), silence(), silence()
    h, ht = Hands("flow", 0, 1.6, 0.5, 1.0), Hands("flowhands", 0, 2.5, 1.0, 1.4)
    # Up in threes, and a different way down in every second bar.
    ways = [[0, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 5, 4, 3, 2, 1], [5, 4, 3, 4, 3, 2, 3, 2, 1, 2, 3, 4, 5, 6, 5, 4]]
    for bar in range(BARS):
        tones = CHORDS[PLAN[bar]][1]
        ladder = [k for k in range(62, 98) if k % 12 in tones]
        for s, i in enumerate(ways[bar % 2]):
            hard = 9 if s in (0, 3, 6, 9, 12) else 6
            k = ladder[i]
            put(keys, fall(wood.note(k, 0.4, 0.1), 7), h.at(bar, s), h.db(hard), -0.3 if s % 2 else 0.3)
            if hard == 9:
                put(strings, stick.note(k, 2.6 * STEP / R, 0.1), h.at(bar, s) + 0.004 * R, h.db(8), 0.35)
                put(keys, fall(tines.note(k - 12, 0.6, 0.2), 4), h.at(bar, s), h.db(6), -0.1)
        beat(p, cab, ht, bar, "7465 7465 7465 7566", -3, 0.5)
        beat(p, tamb, ht, bar, ["..7. .7.. 7..7 ..7.", "..7. .7.. 7..7 .787"][bar % 2], -3, -0.5)
    keys = shape(keys, (200, -14), (450, -2), (900, 0), (2200, -3), (4000, -6), (9000, -8))
    strings = shape(strings, (200, -10), (600, 0), (2000, -1), (3500, -4), (9000, -6))
    p = shape(p, (300, -20), (1500, -6), (3500, -5), (8000, 0), (14000, -4))
    dry = level(keys, -22) + level(strings, -26)
    out = dry + level(around(dry, "alley", 0.9, 4200, 0, 0.015), -31) + level(p, -33)
    return level(press(out, -19, 2.5, 20), -23)


def near():
    """They are close: low strings that shake, a note that doesn't belong, and a drum like a heart that runs."""
    shake = Player("vsco/Strings/Cello Section/trem", r"_v2_", 12)
    bow = Player("vsco/Strings/Solo Contrabass/SusNV", r"_v3_", 12)
    big = Drum("rusty/Samples/tom_22/mallet", [("cl", 0), ("oh", -6)], long=0.5, tune=1.173)
    strings, low, heart = silence(), silence(), silence()
    h, hh = Hands("near", 0, 6), Hands("nearheart", 0, 1.5)
    for bar in range(BARS):
        root, tones = CHORDS[PLAN[bar]]
        root = root if root >= 38 else root + 12
        fifth = [k for k in range(root + 5, root + 12) if k % 12 in tones][-1]
        for k, db, side in ((root, 0, -0.5), (fifth, -3, 0.5)):
            a = shake.note(k + 12, 16.6 * STEP / R, 0.12)
            put(strings, swell(a, 0.12), h.at(bar, 0), h.db(8) + db, side)
        # In the second half of every other bar the note above leans on it.
        if bar % 2:
            a = shake.note(root + 13, 8 * STEP / R, 0.15)
            put(strings, swell(a, 0.35), h.at(bar, 8), h.db(8) - 2, 0.0)
        a = bow.note(root, 16.4 * STEP / R, 0.1)
        put(low, swell(a, 0.05), h.at(bar, 0), h.db(8))
        beat(heart, big, hh, bar, "86.. 86.. 86.. 86..")
    strings = shape(strings, (90, -10), (180, 0), (500, 1), (1100, -2), (2200, -9), (5000, -24))
    out = level(strings, -24) + level(shape(low, (45, -6), (90, 0), (300, -4), (900, -16)), -28)
    out = out + level(around(strings, "cellar", 1.2, 1500, 0, 0.02), -33) + level(shape(heart, (40, -6), (70, 0), (200, -3), (700, -14)), -28)
    return level(out, -24)


# ---------- the menu and the stall ----------

def plucked(steel, stick, v, h, bar, s, k, l, hard=8, side=0.0):
    """One pair of strings of the viola: the low one, and a thin one an octave above it, a moment later."""
    sec = l * STEP / R
    put(v, steel.note(k, sec, 0.35), h.at(bar, s), h.db(hard), side - 0.12)
    put(v, stick.note(k + 12.05, sec, 0.35) if k + 12 < 76 else steel.note(k + 12.05, sec, 0.35), h.at(bar, s) + 0.009 * R, h.db(hard) - 9, side + 0.2)


def menu():
    """Before the night begins: a viola on an empty square plays the tune at half the speed."""
    bars = 32
    n = bars * 16 * STEP
    v, keys, bells = silence(n), silence(n), silence(n)
    steel = Player("shinyguitar/Samples/acoustic", r"^[a-g]b?\d_vl3_", 0)
    stick = Player("vcsl/Chordophones/Composite Chordophones/Strumstick/Finger", r"rr1", 0)
    tines = Player("vcsl/Idiophones/Plucked Idiophones/Mbira Mavembe (Gandanga), Zimbabwe, Low G", r".", 0)
    chime = Player("vcsl/Idiophones/Struck Idiophones/Tubular Bells 1", r".", 0)
    bow = Player("vsco/Strings/Solo Contrabass/SusNV", r"_v1_", 12)
    h = Hands("menu", 0, 9, 0, 1.5)
    # Two bars of 140 are one slow bar here. (chord of each slow bar)
    slow = "Dm Dm Bb A Dm C Bb Dm Bb C Dm Dm Gm Eb A Dm".split()
    for i, name in enumerate(slow):
        bar = i * 2
        root, tones = CHORDS[name]
        root = root if root >= 38 else root + 12
        ladder = [root] + [k for k in range(root + 5, 72) if k % 12 in tones]
        for s, (j, hard) in {0: (0, 7), 4: (1, 4), 6: (2, 4), 12: (3, 5), 16: (1, 5), 22: (2, 4), 26: (3, 4)}.items():
            plucked(steel, stick, v, h, bar, s, ladder[min(j, len(ladder) - 1)], 14, hard, -0.2)
    for start, lines in ((0, TUNE), (8, [TUNE[0], TUNE[1], TUNE[0], TUNE[3]])):
        for i, line in enumerate(lines):
            for s, k, l in line:
                plucked(steel, stick, v, h, start + i * 2, s * 2, k, l * 2 + 3, 9, 0.12)
    for i, line in enumerate([LONG[0], LONG[1], LONG[2], [], LONG[8], LONG[12], LONG[14], []]):
        for s, k, l in line:
            plucked(steel, stick, v, h, 16 + i * 2, s * 2, k if i < 4 else k - 0, l * 2 + 3, 8, 0.12)
    # A thumb piano answers from somewhere else.
    for bar in (7, 15, 22, 23, 30, 31):
        for s, k in ((0, 62), (4, 65), (6, 69), (12, 67)) if bar % 2 else ((8, 57), (12, 60)):
            put(keys, tines.note(k, 1.2, 0.5), h.at(bar, s), h.db(6), 0.5)
    for bar, k in ((0, 50), (16, 62), (24, 57)):
        put(bells, chime.note(k, 7.0, 1.0), h.at(bar, 0), 0, -0.4)
    low = silence(n)
    for i, name in enumerate(slow):
        root = CHORDS[name][0]
        a = bow.note(root if root >= 33 else root + 12, 32.5 * STEP / R, 0.6)
        put(low, swell(a, min(0.5, len(a) / R / 3), 0.3), h.at(i * 2, 0), h.db(8))
    v = shape(v, (80, -12), (180, -1), (600, 0), (2500, -1), (6000, -3), (12000, -10))
    v = level(v, -21) + level(around(v, "square", 2.2, 2600, 0, 0.03), -29)
    out = v + level(around(keys, "alley", 2.0, 2200, 0, 0.05) + keys * 0.4, -36) + level(around(bells, "tower", 3.0, 1500, 0, 0.08), -37) + level(shape(low, (50, -3), (100, 0), (500, -6), (1500, -18)), -30)
    t = np.arange(n) / R
    hiss = np.stack([np.fft.irfft(np.fft.rfft(rng("tape%d" % s).normal(0, 1, n)) * (1 / (1 + (np.fft.rfftfreq(n, 1 / R) / 2500) ** 2)), n) for s in range(2)])
    return level(out + level(hiss, -58) * (1 + 0.1 * np.sin(TAU * t * round(0.2 * n / R) * R / n)), -23)


def stall():
    """Behind the counter somebody plucks along. Sixteen bars over the pulse, in the same key."""
    bars = 16
    n = bars * 16 * STEP
    v, p = silence(n), silence(n)
    steel = Player("shinyguitar/Samples/acoustic", r"^[a-g]b?\d_vl3_", 0)
    stick = Player("vcsl/Chordophones/Composite Chordophones/Strumstick/Finger", r"rr1", 0)
    conga = Drum("virtuosity/Samples/perc/close/conga", [("", 0)], r"HitN_(51|101)", long=0.4, tune=1.061)
    tamb = Drum("vcsl/Idiophones/Struck Idiophones/Tambourine 1", [("", 0)], r"Hit", long=0.3)
    h = Hands("stall", 0, 5, 1.0, 1.4)
    for bar, name in enumerate("Dm Dm Bb C Dm Dm Gm A Bb C Dm Dm Gm A Dm Dm".split()):
        root, tones = CHORDS[name]
        root = root if root >= 38 else root + 12
        up = [k for k in range(root + 7, 74) if k % 12 in tones]
        for s, k, hard in ((0, root, 8), (6, up[0], 6), (8, root, 6), (14, up[0], 6)):
            plucked(steel, stick, v, h, bar, s, k, 4, hard, -0.2)
        for s in (3, 4, 10, 11, 12):
            for i, k in enumerate(up[1:4]):
                put(v, steel.note(k, 1.6 * STEP / R, 0.08), h.at(bar, s) + i * 0.007 * R, h.db(5 if s != 4 else 6), 0.25)
        beat(p, conga, h, bar, ["8..5 ..7. 5.6. ..7.", "8..5 ..7. 5.6. 6.75"][bar % 2], 0, 0.2)
        beat(p, tamb, h, bar, ".... 6... .... 6..4", -8, -0.4)
    for start in (4, 10):
        for i, line in enumerate([TUNE[0], TUNE[3]]):
            for s, k, l in line:
                plucked(steel, stick, v, h, start + i, s, k, l + 2, 9, 0.1)
    v = shape(v, (80, -14), (180, -2), (600, 0), (2500, 0), (6000, -2), (12000, -8))
    out = level(v, -22) + level(p, -29)
    return level(out + level(around(out, "awning", 0.45, 3800, 0, 0.007), -33), -23.5)


LAYERS = [pulse, street, drums, bass, guitars, heat, flow, near, menu, stall]


def main():
    for layer in LAYERS:
        name = "band_" + (SONG + "_" if SONG else "") + layer.__name__
        if SONG and layer not in (street, drums, bass, guitars, heat):
            continue
        if ONLY and layer.__name__ not in ONLY:
            continue
        a = ceiling(layer())
        # As numbers too, to look at and to mix the films with.
        if os.environ.get("STEMS"):
            np.save(os.path.join(os.environ["STEMS"], name), a.astype(np.float32))
        print("%-14s %.1f LUFS" % (name, lufs(a)), end="  ")
        ogg(name, a, 4, True)


if __name__ == "__main__":
    main()
