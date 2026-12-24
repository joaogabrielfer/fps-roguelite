"""The band. One piece of music in D minor, in layers that are all as long as the piece and always play together.

    python3 -I tools/sounds/music.py DIR          # everything, about two minutes
    python3 -I tools/sounds/music.py DIR drums    # one layer
    SONG=stomp python3 -I tools/sounds/music.py DIR    # another song: only the layers that are different in it
    SONG=chase python3 -I tools/sounds/music.py DIR    # and one more

It's always our band: two tired guitars, a kit, a bass, brass and a viola. The street (maracatu, frevo) only colours it.
The songs have the same speed, and D as home. Their lengths, chords, riffs, drums and tunes are their own, so each one
needs its own `plan` in data/sound.toml, or what you earn is out of tune.

    stomp   heavy and half as fast. It begins as a machine in D minor that lands on the beat, with a synth hidden under
            the bass, and opens into a dirty major. The saxophones lead: a solo in seven, and two against each other
    chase   fast, in sevens over a straight snare. Trumpets ask, saxophones answer, and once only the drums go on

Both are whole songs of more than two minutes, from a beginning to an end: see ROLE. The game plays the ones in `songs` in data/sound.toml, in pieces.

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

# What each bar stands on: the bass note, and the chord as notes of the scale.
CHORDS = {
    "Dm": (38, (2, 5, 9)), "Bb": (34, (10, 2, 5)), "C": (36, (0, 4, 7)), "Gm": (31, (7, 10, 2)),
    "Eb": (39, (3, 7, 10)), "A": (33, (9, 1, 4)), "F": (41, (5, 9, 0)),
    "D": (38, (2, 6, 9)), "G": (31, (7, 11, 2)), "Em": (40, (4, 7, 11)), "Bm": (35, (11, 2, 6)), "B": (35, (11, 3, 6)),
}
PLAN = ("Dm Dm Dm Dm Bb Bb C C Dm Dm Dm Dm Gm Gm Eb A "
        "Bb C Dm Dm Bb C F A Gm A Dm Bb Eb Eb A A "
        "Dm Dm Eb Dm Dm Dm Eb A "
        "Dm Dm Dm Dm Bb C Gm A").split()
if SONG == "stomp":
    # Major with a low seventh, the scale of the dry country here (mixolydian). The bass walks down under it, because on
    # one chord alone it sounded odd. The new parts lean on chords that don't belong: B flat, E flat, a B that is major.
    PLAN = ("D D C D G G C D D D C D G G C D "
            "G G D D C C G D Em Em Bm Bm C C A A "
            "D D Eb D D D Eb A "
            "D D C D G C A A "
            "G D").split()
    PLAN = dict(enumerate(PLAN)) | dict(zip(range(100, 108), "D D Bb Bb C C D D".split()))
    PLAN |= dict(zip(range(110, 118), "Em Em Bb Bb Em Em Eb D".split())) | dict(zip(range(120, 128), "Bm Bm G G Em Em C B".split()))
    PLAN |= dict(zip(range(136, 152), "Dm Dm Dm Eb Dm Dm Bb A Dm Dm Bb Bb Gm Gm Eb D".split()))
elif SONG == "chase":
    # The middle falls from chord to chord in fifths and never seems to land.
    PLAN = ("Dm Dm Dm Dm F F Gm A Dm Dm Dm Dm Bb Gm Eb A "
            "Gm C F Bb Eb A Dm Dm Gm C F Bb Eb Gm A A "
            "Dm Dm Eb Dm Dm Dm Eb A "
            "Dm Dm Dm Dm Bb Gm Eb A "
            "Dm Dm Dm Dm Dm Dm Eb A "
            "Dm Dm Bb C Dm Dm Gm A "
            "Gm A Bb D "
            "Gm C F Bb Eb Gm A A "
            "Dm Dm Bb Dm").split()
HOME_CHORD = "D" if SONG == "stomp" else "Dm"
A1, B1, BREAK, A2 = range(0, 16), range(16, 32), range(32, 40), range(40, 48)
# More parts that a finished song has. The bars above are what is written, ROLE is the order they are played in, and an
# empty bar at the end lets the last chord ring. data/sound.toml says which of them are heard where in a night.
INTRO, SOLO, BUILD, TOP, STABS, LAST = (), (), (), (), None, None
HAZE, SEVEN, DUEL, GRIND = (), (), (), ()
ROLE = list(range(BARS))
if SONG == "stomp":
    STABS, LAST = 48, 49
    HAZE, SEVEN, DUEL = range(100, 108), range(110, 118), range(120, 128)
    # Bars 0 to 15 are the first riff and tune. João found them odd three times, so they aren't played any more: nearly
    # everything in them came a sixteenth late. The tune still comes back once, in 40 to 47.
    GRIND = range(136, 152)
    #        out of the haze   the machine        wide part        sax in seven      street drums    tune again      two saxes         wide, the top   the end
    ROLE = [*range(100, 108), *range(136, 152), *range(16, 32), *range(110, 118), *range(32, 40), *range(40, 48), *range(120, 128), *range(24, 32), 48, 49, None]
elif SONG == "chase":
    INTRO, SOLO, BUILD, TOP, STABS, LAST = range(48, 56), range(56, 64), range(64, 68), range(68, 76), 78, 79
    B1 = [*B1, *TOP]
    #        intro          riff and tune  chorus          street drums    solo            climb           chorus twice    the end
    ROLE = [*range(48, 56), *range(0, 16), *range(16, 32), *range(32, 40), *range(56, 64), *range(64, 68), *range(16, 24), *range(68, 80), None]
WHOLE = len(ROLE) * 16 * STEP
SHIFT = 0
# dB for bars as they are played, measured with everybody playing: `tools/sounds/even.py`.
EVEN = {}
if SONG == "stomp":
    # The machine is a little under the others: its deep drums make it feel louder than it measures.
    EVEN = {(0, 8): 2.5, (8, 16): -1.1, (16, 24): -1.3, (24, 40): -0.2, (40, 48): 1.6, (48, 56): -0.2, (56, 64): 0.9, (64, 72): -0.6, (72, 80): -0.4, (80, 83): 1.5}


def bars(only=None):
    """The written bars in the order they are played. Hands know from SHIFT where that is."""
    global SHIFT
    for real, bar in enumerate(ROLE):
        if bar is not None and (only is None or bar in only):
            SHIFT = real - bar
            yield bar
    SHIFT = 0


def then(bar):
    """The chord of the bar that is played after this one."""
    after = ROLE[(bar + SHIFT + 1) % len(ROLE)]
    return PLAN[bar if after is None else after]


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
        return ((bar + SHIFT) * 16 + step) * STEP + ms * R / 1000

    def db(self, v):
        """`v` from 1 to 9 is how hard, as dB."""
        return (v - 9) * 2.6 + float(self.r.normal(0, self.uneven))


def wire(keys, sec, low, high, close=6.0, open_=0.0, bite=0.5, apart=0.09):
    """A synth: three saws a little apart, through a filter that jumps up to `high` Hz and falls back to `low`. `keys` is
    a note, or a list of notes it glides through. Built from sines, so nothing folds back down."""
    n = int(sec * R)
    t = np.arange(n) / R
    key = np.full(n, float(keys)) if np.isscalar(keys) else np.interp(np.linspace(0, 1, n), np.linspace(0, 1, len(keys)), keys)
    cut = low + (high - low) * (np.exp(-t * close) if not open_ else np.linspace(0, 1, n) ** open_)
    out = np.zeros(n)
    for d in (-apart, 0.0, apart):
        f = 440 * 2 ** ((key + d - 69) / 12)
        turn = np.cumsum(f) / R * TAU + d * 40
        for i in range(1, int(min(60, 9000 / f.max())) + 1):
            x = i * f / cut
            out += np.sin(turn * i) / i / np.sqrt(1 + x ** 6) * (1 + bite * 3 * np.exp(-((x - 0.9) / 0.25) ** 2))
    return ends(out * 0.3, 0.003, 0.02)


def played(real, db, rest=0.0):
    """Like bars_at, but for bars as they are played, for a part that comes twice."""
    x = np.array([db if i in real else rest for i in range(len(ROLE))])
    g = np.repeat(10 ** (x / 20), 16 * STEP)
    w = np.hanning(int(0.06 * R))
    return np.convolve(np.pad(g, len(w), "edge"), w / w.sum(), "same")[len(w):-len(w)]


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


# What the kit plays, a line for each bar. `big` are big drums under it, only in the songs that have them.
GROOVE = {
    "": dict(
        # The kick follows the riff, in threes against the beat.
        kick=["9..7 ..8. 8..8 ..7.", "9..7 ..8. 9.7. ..8.", "9..7 ..8. 8..8 ..7.", "9... ..9. 9.8. 8.7."],
        crack=".... 9... .... 9...", ghost=["..2. ..2. .2.. ..2.", ".2.. ..3. .2.. .2.3"], hat="8.6. 7.6. 8.6. 7.65", open="", big=[],
        # In B straight through: the kick on every beat and the hats between them.
        kick_b=["9... 8..6 9... 8...", "9... 8... 9..7 8.7."], crack_b=".... 9... .... 9...", open_b="..8. ..8. ..8. ..8.", hat_b="7.44 6.44 7.44 6.44", caixa=CAIXA),
    "stomp": dict(
        # Half as fast. Every push comes a sixteenth after the beat, the way the big drums of a maracatu drag (arrasto).
        kick=["9... .8.. .9.. .8..", "9... .8.. .9.. .8..", "9... .8.. .9.. .8..", "9..8 .8.. .9.8 .9.8"],
        crack=".... .... 9... ....", ghost=["...2 ..2. .... ..2.", "..2. ...3 .... .2.3"], hat="..5. ..5. ..5. ..5.", open="8... 7... 8... 7...",
        big=["9... 58.. 59.. 58..", "9... 58.. 59.. 58.."],
        kick_b=["9... .8.. 8... .7..", "9... .8.. 8..7 .8.."], crack_b=".... 9... .... 9...", open_b="8... 7... 8... 7...", hat_b="..5. ..5. ..5. ..5.",
        caixa=["8232 3823 2823 3823"] * 3 + ["8232 3823 2883 3888"]),
    "chase": dict(
        # The kick runs in sevens with the riff, the snare doesn't care and stays on two and four.
        kick=["9... 7..9 ...7 ..9.", "..7. .9.. .7.. 9.7."] * 2,
        crack=".... 9... .... 9...", ghost=["..2. ..2. .2.. .2..", "2..2 ..2. 2..2 ...3"], hat="8.6. 8.6. 8.6. 8.6.", open="", big=[],
        # As fast as it gets: down, up, down, up.
        kick_b=["9... 8... 9... 8...", "9... 8... 9... 8.7."], crack_b="..8. ..9. ..8. ..9.", open_b="8... 7... 8... 7...", hat_b="",
        # The snare that never lets go is all that's left of the frevo here.
        caixa=["8338 3383 8338 3838", "8338 3383 8383 8388", "8338 3383 8338 3838", "8338 3388 8888 8888"]),
}


def drums():
    """The kit, with a street snare rolling behind it."""
    g = GROOVE[SONG]
    slow = Drum("rusty/Samples/tom_22/mallet", [("cl", 0), ("oh", -4)], long=0.7, tune=1.173) if SONG else None
    big = slow if g["big"] else None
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
    scrap = Drum("vcsl/Idiophones/Struck Idiophones/Anvil", [("", 0)], long=0.35) if GRIND else None
    low, high, metal, street = silence(), silence(), silence(), silence()
    h, hc = Hands("kit", 0, 1.6), Hands("caixa", 3, 2.6, 1.0, 1.3)

    for bar in bars():
        q = bar % 4
        if bar in HAZE:
            k = bar - 100
            beat(low, slow, h, bar, "8... .6.. .7.. .6..", -3)
            if k >= 4:
                beat(low, kick, h, bar, "9... .7.. .8.. .7..", -1)
                beat(high, crack, h, bar, ".... .... 8... ...." if k < 7 else ".... 7... 8.8. 8889", -3)
                beat(metal, hat, h, bar, "8.5. 7.5. 8.5. 7.5.", -10 + k, 0.35)
            if k == 0:
                put(metal, crash.hit(5), h.at(bar, 0), -8, 0.3)
            continue
        if bar in GRIND:
            # On the beat, like something that is switched on. The kick goes with the riff, and the snare has the third
            # beat for itself, with a big drum and a piece of iron under it.
            k = bar - 136
            hole, turn = k == 3, k in (7, 15)
            beat(low, kick, h, bar, "9... ..9. .... ...." if hole else "9... ..9. ..9. 9.9." if k % 2 else "9... ..9. ..9. ..8.", 0)
            beat(low, slow, h, bar, "9... ..7. 9... ...." if hole else "9... ..7. 9.8. ..7.", -4)
            beat(high, crack, h, bar, ".... .... 9... 8.99" if turn else ".... .... 9... ....", 1)
            beat(high, snare, h, bar, ".... .... 9... ...." if hole else ".... ...2 9... .2..", 0)
            put(high, toms[2].hit(9), h.at(bar, 8), -2, 0.1)
            put(metal, scrap.hit(9), h.at(bar, 8), -5, -0.4)
            if k % 2:
                put(metal, scrap.hit(5), h.at(bar, 3), -13, 0.5)
            beat(metal, loose, h, bar, "8... 7... 8... 7..." if k < 8 else "8.6. 7.6. 8.6. 7.6.", -5, 0.35)
            if k >= 8:
                beat(metal, china, h, bar, "8... .... .... ....", -5, 0.5)
                beat(street, caixa, hc, bar, g["caixa"][q], -8 + (k - 8) * 0.5, -0.12)
            if k in (0, 4, 8, 12):
                put(metal, crash.hit(9), h.at(bar, 0), 0, -0.45)
            if hole:
                for s, t, v in ((12, 1, 7), (13, 1, 8), (14, 2, 8), (15, 2, 9)):
                    put(high, toms[t].hit(v), h.at(bar, s), h.db(v), (t - 1) * -0.5)
            if turn:
                for s, t in ((10, 0), (11, 0), (12, 1), (13, 1), (14, 2), (15, 2)):
                    put(high, toms[t].hit(9), h.at(bar, s), -1, (t - 1) * -0.5)
            continue
        if bar in SEVEN:
            # Seven eighths, nine times and a bit, over a street that still walks in four. They meet again after eight bars.
            for s in range(16):
                at = (bar - 110) * 16 + s
                c = at % 14 if at < 112 else at - 112
                if at < 112 or c < 8:
                    if c in (0, 5, 8):
                        put(low, kick.hit(9), h.at(bar, s), 0)
                    if c in (4, 11):
                        put(high, crack.hit(9), h.at(bar, s), -1)
                    if c % 2 == 0:
                        put(metal, loose.hit(8 if c == 0 else 6), h.at(bar, s), -8 if c else -5, 0.35)
                else:
                    put(high, toms[(c - 8) // 3].hit(8), h.at(bar, s), -1, ((c - 8) // 3 - 1) * -0.5)
            if bar in (110, 114):
                put(metal, crash.hit(9), h.at(bar, 0), 0, -0.45)
            continue
        if bar in DUEL:
            # Two feet on the big drum, faster the longer they argue.
            k = bar - 120
            beat(low, kick, h, bar, "9... .8.. .9.. .8.." if k < 4 else "9.88 9.88 9.88 9.88" if k < 6 else "9888 9888 9888 9888", 0 if k < 4 else -2)
            beat(low, slow, h, bar, g["big"][0], -5)
            beat(high, crack, h, bar, ".... .... 9... ...." if k < 4 else ".... 9... .... 9..." if k < 7 else "9... 9... 9.9. 9999", 0)
            beat(metal, loose, h, bar, "8... 7... 8... 7...", -5, 0.35)
            beat(street, caixa, hc, bar, g["caixa"][q], -8 + k, -0.12)
            put(high, toms[2].hit(9), h.at(bar, 8 if k < 4 else 4), -3, 0.1)
            put(metal, scrap.hit(8), h.at(bar, 8 if k < 4 else 4), -7, -0.4)
            if k in (0, 4):
                put(metal, crash.hit(9), h.at(bar, 0), 0, -0.45)
            continue
        if bar in INTRO:
            # Hats first, then the kick, then the roll.
            k = bar - 48
            beat(metal, hat, h, bar, "8.6. 7.6. 8.6. 7.65", -10 + min(k, 4), 0.35)
            if k >= 2:
                beat(low, kick, h, bar, "9... .... .... ...." if k < 4 else "9... 8... 9... 8...", -1)
            if k >= 4:
                beat(street, caixa, hc, bar, g["caixa"][q], -10 + k, -0.12)
            if k == 7:
                for s, t in ((8, 0), (9, 0), (10, 1), (11, 1), (12, 1), (13, 2), (14, 2), (15, 2)):
                    put(high, toms[t].hit(8), h.at(bar, s), -2, (t - 1) * -0.5)
            continue
        if bar in SOLO:
            # Half as fast, like the heavy song. It says hello.
            o = GROOVE["stomp"]
            beat(low, kick, h, bar, o["kick"][q])
            beat(low, slow, h, bar, o["big"][0], -5)
            beat(high, crack, h, bar, o["crack"] if bar != 63 else ".... .... 9.89 8999", 0)
            beat(high, snare, h, bar, o["ghost"][bar % 2], -3)
            beat(metal, loose, h, bar, o["open"], -5, 0.35)
            if bar in (56, 60):
                put(metal, crash.hit(9), h.at(bar, 0), 0, -0.45)
            continue
        if bar in BUILD:
            # Twice as many strokes every bar.
            k = bar - 64
            beat(low, kick, h, bar, "9... 9... 9... 9...")
            beat(high, crack, h, bar, ["9... 9... 9... 9...", "9.7. 9.7. 9.7. 9.7.", "8.8. 8.8. 8.8. 9.9.", "7777 8888 8888 9999"][k], -4 + k)
            beat(street, caixa, hc, bar, "6666 6666 7777 7777", -6 + 2 * k, -0.12)
            continue
        if bar in (STABS, LAST):
            for s, _, _, _ in riff(bar):
                put(low, kick.hit(9), h.at(bar, s), 0)
                put(high, crack.hit(9), h.at(bar, s), -1)
                put(metal, crash.hit(9), h.at(bar, s), 0 if bar == LAST else -4, -0.45)
            if bar == LAST:
                put(metal, china.hit(9), h.at(bar, 0), -3, 0.5)
                put(high, toms[2].hit(9), h.at(bar, 0), 0)
            else:
                beat(street, caixa, hc, bar, "9368 3693 6893 8888", -3, -0.12)
            continue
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
            beat(low, kick, h, bar, g["kick_b"][bar % 2])
            beat(high, crack, h, bar, g["crack_b"] if not fill else ".... 9... .... 9.89", -1)
            beat(high, snare, h, bar, ["...2 ..2. .2.. ..2.", ".2.. ..2. .3.2 ...."][bar % 2], -3)
            beat(metal, loose, h, bar, g["open_b"], -7, 0.35)
            beat(metal, hat, h, bar, g["hat_b"], -9, 0.35)
        else:
            plain = SONG == "stomp" and bar >= 8
            beat(low, kick, h, bar, g["kick_b"][bar % 2] if plain else g["kick"][q])
            beat(high, crack, h, bar, g["crack_b" if plain else "crack"] if not fill else ".... 9... 8... ....", -1)
            beat(high, snare, h, bar, g["ghost"][bar % 2], -3)
            beat(metal, hat, h, bar, g["hat"], -7, 0.35)
            beat(metal, loose, h, bar, g["open"], -6, 0.35)
        if big:
            beat(low, big, h, bar, g["big"][bar % 2], -5)
        beat(street, caixa, hc, bar, g["caixa"][q] if bar not in B1 else g["caixa"][q].replace("8", "7"), -4 if bar in A2 else -5.5, -0.12)
        if SONG == "chase" and bar in (15, 47):
            beat(street, caixa, hc, bar, ".... ..56 6677 8899", 3, -0.12)
            for s, t, v in ((6, 0, 7), (7, 0, 7), (8, 1, 8)):
                put(high, toms[t].hit(v), h.at(bar, s), h.db(v), (t - 1) * -0.5)
        if fill:
            for s, t, v in [(9, 0, 8), (10, 0, 8), (12, 1, 9), (13, 1, 8), (14, 2, 9), (15, 2, 9)] if bar != 47 else [(8, 0, 9), (9, 0, 8), (10, 0, 9), (11, 1, 8), (12, 1, 9), (13, 2, 8), (14, 2, 9), (15, 2, 9)]:
                put(high, toms[t].hit(v), h.at(bar, s), h.db(v) - 1, (t - 1) * -0.5)
        if bar in (0, 8, 16, 24, 40, 68, 72, 76) or SHIFT > 40 and bar % 4 == 0:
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
    if GRIND:
        # A second kit, crushed in a box, only where it gets dirty: the machine, the two saxophones, and the last wide part.
        box = amp(press(out, -34, 8, 8), 9.0, 0.25)
        box = level(shape(box, (50, -6), (90, 2), (200, 1), (500, 0), (1600, 1), (3200, -5), (6000, -16), (12000, -34)), -24)
        out = out * (played(range(8, 24), -0.5) * played(range(64, 80), 0.5)) + box * np.maximum(np.maximum(played(range(8, 24), 0, -60), played(range(64, 80), -1.5, -60)), played(range(48, 56), -5, -60))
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

if SONG == "stomp":
    # Down on the one, and then always a sixteenth late. Every open note goes with what the tune sings over it: with
    # guitars this dirty, two notes that rub sound out of tune. João heard that at once.
    late = lambda a, b, c, d: [(0, a, 3.4, "o"), (4, 0, 1, "m"), (5, b, 2.6, "o"), (8, 0, 1, "m"), (9, c, 2.6, "o"), (12, 0, 1, "m"), (13, d, 2.4, "o")]
    RIFF = [late(0, 0, 7, 0), late(0, 0, -2, 7), late(0, -2, 0, -2), late(0, 7, 5, 0)]
    PUSH = late(0, 0, 0, 0)
    OPEN = [(0, 0, 4.8, "o"), (5, 0, 3.8, "o"), (9, 0, 3.8, "o"), (13, 0, 2.8, "o")]
elif SONG == "chase":
    # Four times seven sixteenths and four to catch up: it falls over its own feet for two bars and lands on the one.
    def sevens(tops, end):
        out = [[], []]
        for i, top in enumerate(tops):
            for s, k, l, w in ((0, 0, 1.8, "o"), (2, 0, 1, "m"), (3, 0, 1, "m"), (4, top, 1.8, "o"), (6, 0, 1, "m")):
                out[(i * 7 + s) // 16].append(((i * 7 + s) % 16, k, l, w))
        out[1] += [(12, end[0], 1.8, "o"), (14, end[1], 1.8, "o")]
        return out
    RIFF = sevens((3, 5, 6, 5), (3, 1)) + sevens((3, 5, 7, 6), (5, 3))
    PUSHES = sevens((0, 0, 0, 0), (0, 0))
    OPEN = [(0, 0, 2.7, "o"), (3, 0, 2.7, "o"), (6, 0, 1.8, "o"), (8, 0, 2.7, "o"), (11, 0, 2.7, "o"), (14, 0, 1.8, "o")]


def riff(bar):
    """(sixteenth, key, length, how) for this bar."""
    root = CHORDS[PLAN[bar]][0]
    after = CHORDS[then(bar)][0]
    if bar == LAST:
        return [(0, 38, 15.5, "o")]
    if bar == STABS:
        return [(0, 31, 3.4, "o"), (5, 36, 2.6, "o"), (9, 33, 2.6, "o"), (13, 33, 2.4, "o")] if SONG == "stomp" else [(s, k, 1.8, "o") for s, k in ((0, 34), (3, 34), (6, 36), (9, 36), (12, 33), (14, 33))]
    if bar in HAZE:
        return [] if bar < 104 else [(s, root, 1, "m") for s in (0, 4, 5, 8, 9, 12, 13)]
    if bar in GRIND:
        k = bar - 136
        if k == 3:
            return [(0, root, 3.4, "o"), (4, root, 1, "m"), (5, root, 1, "m"), (6, root, 4.4, "o")]
        if k == 7:
            return [(0, root, 3.4, "o"), (4, root, 1, "m"), (6, root, 1.8, "o"), (10, root + 1, 1.8, "o"), (12, root, 1.8, "o"), (14, root + 4, 1.8, "o")]
        if k in (1, 5):
            # Down from the note that belongs nowhere.
            return [(0, root, 3.4, "o"), (4, root, 1, "m"), (5, root, 1, "m"), (6, root, 1.8, "o"), (10, root + 6, 1.8, "o"), (12, root + 5, 1.8, "o"), (14, root + 3, 1.8, "o")]
        up = 3 if root == 38 and PLAN[bar] == "Dm" else 0
        return [(0, root, 3.4, "o"), (4, root, 1, "m"), (5, root, 1, "m"), (6, root, 1.8, "o"), (10, root + up, 1.8, "o"), (12, root, 1, "m"), (13, root, 1, "m"), (14, root, 1.8, "o")]
    if bar in SEVEN:
        # The chord changes with the bar and the figure doesn't care where the bar is.
        figure = {0: (0, 2.7, "o"), 3: (0, 1, "m"), 4: (0, 1, "m"), 5: (0, 1.8, "o"), 7: (-2 if root == 40 else 0, 1.8, "o"), 9: (0, 1, "m"), 10: (0, 3.4, "o")}
        first = (bar - 110) * 16
        return [(s, root + figure[c][0], *figure[c][1:]) for s in range(16) for c in [(first + s) % 14 if first + s < 112 else first + s - 112] if c in figure]
    if bar in DUEL:
        return [(s, root, l, w) for s, _, l, w in PUSH]
    if bar in INTRO[:4]:
        # Only the hand on the strings: you know the rhythm before you know the notes.
        return [(s, 38, 1, "m") for s, _, _, _ in RIFF[bar % 4]]
    if bar in SOLO:
        return [(s, root + k, l, w) for s, k, l, w in ((0, 0, 3.4, "o"), (4, 0, 1, "m"), (5, 0, 2.6, "o"), (8, 0, 1, "m"), (9, -2 if root == 38 else 0, 2.6, "o"), (12, 0, 1, "m"), (13, 3 if root == 38 else 0, 2.4, "o"))]
    if bar in BREAK and GRIND and PLAN[bar] == "Eb":
        return [(0, 39, 15.5, "o")]  # a D held against it was one of the things that sounded wrong here
    if bar in BREAK:
        return [(0, 38, 15.5, "o")] if bar % 2 == 0 else [(0, 38, 7.5, "o"), (11, 38, 2.4, "o"), (14, 39, 1.8, "o")]
    if PLAN[bar] == HOME_CHORD and bar not in B1:
        return [(s, 38 + k, l, w) for s, k, l, w in RIFF[bar % 4]]
    line = OPEN if bar in B1 else PUSHES[bar % 2] if SONG == "chase" else PUSH
    out = [(s, root + k, l, w) for s, k, l, w in line]
    if after != root and abs(after - root) > 1 and (SONG != "stomp" or bar in B1):
        # One step before the next chord.
        out[-1] = (out[-1][0], after + (1 if after < root else -1) if bar not in B1 else root, 1.9, "o")
    return out


def bass():
    sus = Player("growlybass/sustain", r"_ff_", -12)
    short = Player("growlybass/staccato", r"\.wav", -12)
    out, sub, synth = silence(), silence(), silence()
    h = Hands("bass", 4, 2.0)
    for bar in bars():
        if bar in B1:
            root = CHORDS[PLAN[bar]][0]
            after = CHORDS[then(bar)][0]
            line = [(0, root, 2, 9), (3, root, 1, 7), (4, root, 2, 8), (6, root + 12, 1.5, 7), (8, root, 2, 8), (11, root, 1, 7), (12, root + 7, 1.8, 8), (14, after + (1 if after < root else -1 if after > root else 12), 1.8, 7)]
            line = [(s, k if k > 30 else k + 12, l, v) for s, k, l, v in line]
        elif bar in HAZE:
            line = [(s, CHORDS[PLAN[bar]][0], 2, v) for s, v in ((0, 8), (5, 6), (9, 7), (13, 6))]
        elif bar in INTRO[:4]:
            line = [(0, 38, 14, 7)] if bar % 2 == 0 else []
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
            if bar in GRIND or bar in DUEL:
                # The same line on a synth, hidden inside the bass. You hear it when the filter opens.
                put(synth, wire(k + 12 if k < 36 else k, l * STEP / R, 130, 1500 if v == 9 else 600, 9), at, h.db(v))
    for bar in bars(BREAK if GRIND else ()):
        # Under the street drums the machine from the beginning goes on, and its filter opens for eight bars.
        k, root = bar - 32, CHORDS[PLAN[bar]][0]
        root = root if root >= 36 else root + 12
        for s, up, l, v in ((0, 0, 3.2, 9), (4, 0, 0.8, 6), (5, 0, 0.8, 6), (6, 0, 1.8, 9), (10, 12 if k % 2 else 0, 1.8, 9), (12, 0, 0.8, 6), (13, 0, 0.8, 7), (14, 0, 1.8, 8)):
            put(synth, wire(root + up, l * STEP / R, 150, (900 if v == 9 else 500) + 190 * k, 7, bite=0.8), h.at(bar, s), h.db(v) + 3)
    clean = shape(press(out, -20, 4, 25), (28, -14), (55, 0), (110, 1), (260, -2), (700, -5), (2500, -14), (6000, -30))
    dirt = amp(shape(level(out, -16), (60, -14), (150, 0), (500, 2), (1200, 3), (3000, 0)), 9.0)
    dirt = shape(dirt, (90, -20), (180, -3), (700, 0), (1400, 1), (2400, -4), (4200, -16), (8000, -40))
    if GRIND:
        dirt = dirt * bars_at((GRIND, 4.5), (DUEL, 3), (BREAK, 3))
        synth = amp(shape(level(synth, -18), (60, -10), (110, 0), (3000, 0), (6000, -10)), 2.0, 0.2)
    mono = level(clean, -20) + level(dirt, -27) + level(shape(sub, (25, -10), (40, 0), (90, 0), (160, -20)), -27)
    if GRIND:
        mono = mono + level(synth, -25.5)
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
        for bar in bars():
            for s, k, l, w in riff(bar):
                k = k if k >= 38 else k + 12
                if (bar in BREAK or bar in INTRO[:4] or bar in HAZE) and side == 1:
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
    walks = [[0, 2, 1, 3, 2, 1, 4, 2, 3, 1, 2, 0, 3, 2, 4, 1]]
    if SONG:
        # It used to run through every chorus in the same way, and João got tired of it. Now it runs for two bars, strums
        # for two, and lets the others play for four.
        walks += [[4, None, None, 3, None, None, 2, None, 4, None, None, 3, None, None, 1, 2], [0, None, 1, None, 2, None, 3, None, 4, None, 3, None, 2, None, 1, None]]
    for bar in bars([*B1, *BREAK]):
        tones = CHORDS[PLAN[bar]][1]
        ladder = [k for k in range(50, 80) if k % 12 in tones][:5]
        if SONG and (bar % 8 >= 4 or SHIFT > 40):
            continue
        for s, i in enumerate(walks[(1 if bar % 4 >= 2 else 0) if bar in B1 else 2] if SONG else walks[0]):
            if i is None or not SONG and bar in BREAK and s % 8 in (1, 5, 7):
                continue
            k = ladder[i]
            hard = 9 if s in (0, 3, 6, 10, 12) else 5
            at = h.at(bar, s)
            long = (3.2 if hard == 9 else 1.8) * STEP / R
            put(v, steel.note(k, long, 0.08), at, h.db(hard), -0.15)
            put(v, stick.note(k + 12 + 0.06, long, 0.08), at + 0.006 * R, h.db(hard) - 7, 0.2)
    # In the break the viola says the first half of the tune, alone. And in one song it's the first one there: it asks,
    # leaves a hole, asks lower, and answers itself.
    alone = {b: l for b, l in zip(BREAK, [TUNE[0], TUNE[1], [], [], TUNE[0], TUNE[3], [], []])}
    if SONG == "chase":
        alone = {48: TUNE[0], 49: [(0, 77, 1), (1, 81, 9)], 50: [(0, 69, 1), (1, 70, 1), (2, 74, 1), (3, 77, 4), (8, 76, 3), (11, 74, 3), (14, 70, 2)], 51: [(0, 69, 3), (3, 73, 3), (6, 76, 3), (9, 81, 6)], 33: [(8, 74, 1), (9, 76, 1), (10, 77, 1), (11, 81, 5)]}
    elif SONG:
        alone = {}
    for bar in bars(list(alone)):
        for s, k, l in alone[bar]:
            for d, db, side in ((0, 0, -0.1), (12.05, -8, 0.15)):
                put(v, steel.note(k + d, (l + 1) * STEP / R, 0.12), h.at(bar, s) + (d > 0) * 0.008 * R, h.db(9) + db + 3, side)
    v = shape(v, (90, -20), (200, -3), (500, -1), (1500, 1), (3000, -1), (6000, 0), (12000, -5))
    v = amp(level(v, -20), 1.6, 0.05)
    v = level(v, -20)
    v = v + level(around(v, "arcade", 0.9, 4200, 0, 0.02), -31)
    # In A only the guitars play, so the two are weighed by section.
    wide = level(wide, -20)
    out = wide * bars_at((GRIND[:8], 0.5), (GRIND[8:], -2.5), ((*A1, *A2), -2 if SONG == "stomp" else 0), (HAZE, -5), (SEVEN, -5), (DUEL, -4.5), (B1, -2.5), (BREAK, -4 if GRIND else -6), (INTRO, -2), (SOLO, -1.5), (BUILD, -2)) + v * 10 ** (-5.5 / 20)
    return level(shape(out, (90, -1), (170, -3), (320, -3), (900, -2), (2000, 1), (6000, 2)), -21.5)


def bars_at(*parts):
    """A line that is this many dB in these bars, and moves in between."""
    x = np.array([next((db for some, db in parts if b in some), 0.0) for b in ROLE])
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

if SONG == "stomp":
    # It comes down through the low seventh, the way people sing in the dry country. Sung on the late sixteenths, like the riff.
    TUNE = [
        [(0, 74, 2), (3, 74, 1), (5, 72, 3), (9, 69, 3), (13, 66, 3)],
        [(1, 66, 1), (2, 67, 1), (3, 69, 4), (9, 72, 3), (13, 69, 3)],
        [(0, 74, 2), (3, 74, 1), (5, 76, 3), (9, 74, 3), (13, 72, 3)],
        [(0, 69, 1), (1, 67, 1), (2, 66, 1), (3, 67, 1), (5, 69, 3), (9, 74, 7)],
    ]
    # Wide and slow over the heavy kit. The top is in the ninth to the twelfth bar.
    LONG = [
        [(0, 74, 6), (6, 79, 6), (13, 78, 3)],
        [(0, 79, 5), (5, 74, 4), (9, 71, 7)],
        [(0, 74, 6), (6, 78, 6), (13, 76, 3)],
        [(0, 78, 5), (5, 74, 4), (9, 69, 7)],
        [(0, 72, 6), (6, 76, 6), (13, 74, 3)],
        [(0, 76, 5), (5, 72, 4), (9, 67, 7)],
        [(0, 71, 3), (3, 74, 3), (6, 79, 10)],
        [],
        [(0, 83, 9), (9, 79, 4), (13, 81, 3)],
        [(0, 83, 5), (5, 79, 4), (9, 76, 7)],
        [(0, 78, 9), (9, 81, 4), (13, 83, 3)],
        [(0, 83, 5), (5, 78, 4), (9, 74, 7)],
        [(0, 84, 9), (9, 83, 4), (13, 79, 3)],
        [(0, 76, 5), (5, 79, 4), (9, 84, 7)],
        [(0, 81, 3), (3, 79, 3), (6, 76, 3), (9, 73, 7)],
        [(0, 73, 3), (3, 76, 3), (6, 79, 3), (9, 81, 7)],
    ]
    HOME = {12: [(0, 71, 4), (5, 74, 3), (9, 79, 7)], 13: [(0, 79, 4), (5, 76, 3), (9, 74, 3), (13, 71, 3)], 14: [(0, 76, 4), (5, 79, 3), (9, 76, 3), (13, 72, 3)], 15: [(0, 74, 4), (5, 78, 3), (9, 81, 7)],
            44: [(0, 71, 4), (5, 74, 3), (9, 79, 7)], 45: [(0, 79, 4), (5, 76, 3), (9, 72, 7)], 46: [(0, 73, 4), (5, 76, 3), (9, 81, 7)], 47: [(0, 79, 3), (3, 76, 3), (6, 73, 3), (9, 76, 3), (13, 73, 3)]}
    # Over the machine: one small question, asked again from higher up every two bars, until the light goes on (F sharp).
    HOME.update(zip(range(144, 152), [
        [(0, 69, 4), (4, 72, 2), (6, 74, 7), (14, 77, 2)], [(0, 76, 2), (2, 74, 2), (4, 72, 2), (6, 69, 9)],
        [(0, 70, 4), (4, 74, 2), (6, 77, 7), (14, 79, 2)], [(0, 77, 2), (2, 74, 2), (4, 72, 2), (6, 70, 9)],
        [(0, 74, 4), (4, 77, 2), (6, 79, 7), (14, 82, 2)], [(0, 81, 2), (2, 79, 2), (4, 77, 2), (6, 74, 9)],
        [(0, 75, 4), (4, 79, 2), (6, 82, 9)], [(0, 81, 6), (6, 78, 2), (8, 81, 8)],
    ]))
elif SONG == "chase":
    # Three steps up and a scream, again and again, every seven sixteenths and a little higher.
    TUNE = [
        [(0, 74, 1), (1, 76, 1), (2, 77, 1), (3, 81, 3), (7, 74, 1), (8, 76, 1), (9, 77, 1), (10, 82, 3), (14, 74, 1), (15, 76, 1)],
        [(0, 77, 1), (1, 81, 3), (5, 74, 1), (6, 76, 1), (7, 77, 1), (8, 79, 3), (12, 77, 2), (14, 76, 2)],
        [(0, 74, 1), (1, 76, 1), (2, 77, 1), (3, 81, 3), (7, 74, 1), (8, 76, 1), (9, 77, 1), (10, 82, 3), (14, 74, 1), (15, 76, 1)],
        [(0, 77, 1), (1, 84, 3), (5, 82, 1), (6, 81, 1), (7, 79, 1), (8, 77, 1), (9, 76, 1), (10, 73, 1), (12, 74, 4)],
    ]

    def runs(bar):
        """The wind (ventania): sixteenths down the stairs and halfway up again."""
        tones = CHORDS[PLAN[bar]][1]
        sevenths = (2, 4, 5, 7, 9, 10, 1) if PLAN[bar] == "A" else (2, 4, 5, 7, 9, 10, 0)
        steps = [k for k in range(60, 83) if k % 12 in sevenths]
        top = max(i for i, k in enumerate(steps) if k % 12 in tones)
        way = [0, 1, 2, 3, 2, 3, 4, 5, 4, 5, 6, 7, 6, 5, 4, 3]
        return [(s, steps[top - i], 1) for s, i in enumerate(way)]

    # One bar asks, the next one answers. Then the high part, where nobody has time to answer.
    LONG = [
        [(0, 79, 3), (3, 82, 3), (6, 81, 2), (8, 79, 7)],
        runs(17),
        [(0, 77, 3), (3, 81, 3), (6, 79, 2), (8, 77, 7)],
        runs(19),
        [(0, 75, 3), (3, 79, 3), (6, 77, 2), (8, 75, 7)],
        runs(21),
        [(0, 74, 3), (3, 77, 3), (6, 81, 10)],
        [],
        [(0, 82, 6), (6, 79, 2), (8, 82, 7)],
        [(0, 84, 6), (6, 79, 2), (8, 76, 7)],
        [(0, 81, 6), (6, 77, 2), (8, 81, 7)],
        [(0, 82, 6), (6, 77, 2), (8, 74, 7)],
        [(0, 79, 3), (3, 82, 3), (6, 79, 3), (9, 75, 7)],
        [(0, 79, 3), (3, 74, 3), (6, 70, 3), (9, 74, 7)],
        [(0, 69, 1), (1, 70, 1), (2, 73, 1), (3, 74, 1), (4, 76, 1), (5, 77, 1), (6, 79, 1), (7, 81, 1), (8, 82, 3), (11, 81, 1), (12, 79, 4)],
        [(0, 81, 3), (3, 79, 3), (6, 76, 2), (8, 73, 7)],
    ]
    END = [
        [(0, 77, 3), (3, 82, 3), (6, 81, 1), (7, 79, 1), (8, 77, 4), (13, 74, 3)],
        [(0, 74, 3), (3, 79, 3), (6, 77, 1), (7, 76, 1), (8, 74, 4), (13, 70, 3)],
        [(0, 79, 3), (3, 82, 3), (6, 79, 1), (7, 77, 1), (8, 75, 7)],
        [(0, 73, 1), (1, 76, 1), (2, 79, 1), (3, 81, 2), (12, 81, 1), (13, 79, 1), (14, 76, 1), (15, 73, 1)],
    ]
    HOME = {**dict(zip(range(12, 16), END)), **dict(zip(range(44, 48), END))}
    three = lambda *k: [(s, k[s % 3], 1) for s in range(15)]
    # The guitar alone. It begins by screaming, tries to talk, and runs out of patience in threes.
    HOME.update(zip(SOLO, [
        [(0, 81, 6), (6, 79, 2), (8, 77, 3), (11, 74, 5)],
        [(0, 77, 1), (1, 79, 1), (2, 81, 1), (3, 84, 3), (6, 81, 2), (8, 79, 1), (9, 77, 1), (10, 74, 1), (11, 72, 1), (12, 74, 4)],
        [(0, 82, 4), (4, 86, 6), (10, 84, 2), (12, 82, 4)],
        [(0, 84, 3), (3, 82, 1), (4, 79, 2), (6, 76, 4), (10, 79, 1), (11, 81, 1), (12, 84, 4)],
        three(86, 81, 77) + [(15, 74, 1)],
        three(84, 81, 74) + [(15, 77, 1)],
        [(s, (82, 79, 74)[s % 3], 1) for s in range(9)] + [(9, 86, 3), (12, 84, 2), (14, 82, 2)],
        [(0, 81, 1), (1, 82, 1), (2, 81, 1), (3, 79, 1), (4, 76, 1), (5, 79, 1), (6, 76, 1), (7, 73, 1), (8, 76, 8)],
    ]))

    def climb(bar, start):
        """Up the stairs, four at a time and one back."""
        notes = {"A": (2, 4, 5, 7, 9, 10, 1), "D": (2, 4, 6, 7, 9, 10, 0)}.get(PLAN[bar], (2, 4, 5, 7, 9, 10, 0))
        steps = [k for k in range(start, 96) if k % 12 in notes]
        return [(s, steps[s // 4 + s % 4], 1) for s in range(16)]

    HOME.update({b: climb(b, k) for b, k in zip(BUILD, (62, 64, 67, 69))})
    HOME.update({76: TUNE[0], 77: TUNE[3]})
# In these bars the saxophones answer, and everybody else shuts up.
WIND = (17, 19, 21, 10, 11, 42, 43, 64, 65) if SONG == "chase" else ()


def tune(bar):
    if bar in B1:
        return LONG[bar - 16 if bar < 32 else bar - 60]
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


if SONG == "stomp":
    ANSWERS = [[], [(13, 2)], [], [(9, 1), (13, 2)], [(0, 1), (5, 1)], [(0, 1), (5, 1), (9, 1), (13, 2)], [], [(5, 1), (9, 1), (13, 2)]]
elif SONG == "chase":
    ANSWERS = [[(4, 1), (11, 1)], [(2, 1), (9, 1)], [(4, 1), (11, 1)], [(2, 1), (9, 1), (12, 1), (14, 1)], [(4, 1), (11, 1)], [(2, 1), (9, 1)], [(4, 1), (11, 1)], [(0, 1), (3, 1), (6, 1), (8, 1), (10, 1), (12, 3)]]


def saxes():
    """The saxophones when they are in front: the tune, the solos, and one that isn't alone although only one plays. Each
    note can come with others beside it, all moving together, like a voice in a broken machine. And a thing that sings
    without anybody touching it."""
    horn = Player("bearsax/Samples", r"_vl4_rr", 12)
    front, back, ghost = silence(), silence(), silence()
    h = [Hands("horn%d" % i, 4, 5.0, 0.8, 1.0) for i in range(3)]

    def play(bar, s, k, l, db=0.0, side=0.0, who=0, others=(), out=None, scoop=0.9):
        """It slides up into every note, long ones start to shake, and the very long ones grow."""
        for n, (up, less) in enumerate(((0, 0), *others)):
            a = horn.note(k + up + 0.06 * n, l * STEP / R + 0.02, 0.05)
            t = np.arange(len(a)) / R
            half = -scoop * np.exp(-t * 30) + 0.32 * np.sin(TAU * 5.4 * t) * np.clip((t - 0.2) * 3, 0, 1)
            a = np.interp(np.cumsum(2 ** (half / 12)), np.arange(len(a)), a)
            if l >= 5:
                a = a * (0.75 + 0.5 * np.linspace(0, 1, len(a)) ** 1.5)
            put(front if out is None else out, ends(a, 0.002, 0.02), h[who].at(bar, s) + n * 0.004 * R, db - less + float(h[who].r.normal(0, 0.7)), side + (0.25 * n if side <= 0 else -0.25 * n))

    def phrase(first, notes, **how):
        """Notes counted in sixteenths from the first bar of a part."""
        for bar in bars([first + i for i in range(8)]):
            for at, k, l in notes:
                if at // 16 == bar - first:
                    db = how.get("db", 0) + (how["grow"] * at / 128 if "grow" in how else 0)
                    play(bar, at % 16, k, l, db, how.get("side", 0), how.get("who", 0), how["others"](at) if "others" in how else ())

    def theremin(first, points, db=0.0):
        """One sine that glides from note to note and shakes when it stays. (sixteenth, key, length)"""
        for bar in bars([first]):
            if first == 24 and SHIFT < 40:
                continue
            n = 128 * STEP
            key, gain = np.zeros(n), np.zeros(n)
            for at, k, l in points:
                key[at * STEP:] = k
                gain[at * STEP:(at + l) * STEP] = 1
            ease = np.hanning(int(0.16 * R))
            pad = len(ease)
            smooth = lambda x, w: np.convolve(np.pad(x, w, "edge"), np.hanning(w) / np.hanning(w).sum(), "same")[w:-w]
            key, gain = smooth(key, pad), smooth(gain, pad)
            t = np.arange(n) / R
            key = key + 0.28 * np.sin(TAU * 5.8 * t) * (0.6 + 0.4 * np.sin(TAU * 0.31 * t))
            p = np.cumsum(440 * 2 ** ((key - 69) / 12)) / R * TAU
            a = (np.sin(p) + 0.22 * np.sin(2 * p) + 0.08 * np.sin(3 * p)) * gain
            put(ghost, a, h[2].at(bar, 0), db - 12, 0.0)

    if SONG == "stomp":
        # Out of the haze.
        haze = [(0, 81, 12), (12, 78, 8), (20, 79, 4), (24, 74, 8), (32, 77, 12), (44, 74, 8), (52, 70, 10), (64, 76, 12), (76, 79, 8), (84, 72, 10), (96, 78, 10), (106, 81, 6), (112, 86, 14)]
        theremin(100, haze)
        machine = lambda at: ((-5, 3), (-12, 4)) if at < 64 else ((7, 3), (-5, 4), (-12, 4))
        phrase(100, [(22, 62, 2), (24, 66, 1), (25, 67, 1), (26, 69, 5), (54, 65, 2), (56, 70, 6), (86, 64, 2), (88, 67, 1), (89, 69, 1), (90, 72, 5), (118, 69, 1), (119, 72, 1), (120, 74, 8)], db=-3, side=-0.3, others=machine)

        # The tune: two of them close together, and a third one an octave up when it comes back.
        for bar in bars([*GRIND, *A1, *A2, *B1]):
            for s, k, l in tune(bar):
                low, big_ = k - 12, SHIFT > 40
                if bar in B1:
                    play(bar, s, low, l, -4 if not big_ else 0, 0.3)
                    if big_:
                        play(bar, s, under(low, bar), l, -2, -0.35, 1)
                    continue
                play(bar, s, low, l, 1, -0.25)
                play(bar, s, under(low, bar), l, -2, 0.35, 1)
                if (bar in A2 or bar in GRIND[12:]) and l > 2:
                    play(bar, s, k, l, -5, 0.1, 2)
        # What they say in the holes.
        for bar in bars([23, 7, 3]):
            fill = {23: [(2, 62, 1), (3, 64, 1), (4, 66, 1), (5, 69, 3), (8, 72, 1), (9, 71, 1), (10, 69, 1), (11, 66, 1), (12, 74, 4)],
                    3: [(9, 69, 1), (10, 72, 1), (11, 74, 4)], 7: [(6, 66, 1), (7, 69, 1), (8, 72, 2), (10, 74, 1), (11, 76, 1), (12, 78, 4)]}[bar]
            for s, k, l in fill:
                play(bar, s, k, l, 0, 0.2)

        # In the holes of the machine: a honk that falls over, and a run into the tune.
        phrase(136, [(27, 72, 1), (28, 74, 2), (30, 69, 2), (59, 70, 1), (60, 69, 1), (61, 67, 1), (62, 63, 2), (120, 64, 1), (121, 67, 1), (122, 70, 1), (123, 74, 1), (124, 76, 4)],
               db=1, side=0.25, others=lambda at: ((-12, 3),))

        # In seven: it starts cool, stumbles over B flat, begins to scream, and two more voices come out of it.
        phrase(110, [
            (0, 64, 3), (3, 67, 1), (4, 69, 2), (6, 70, 1), (7, 71, 5),
            (14, 74, 2), (16, 73, 1), (17, 71, 1), (18, 69, 1), (19, 70, 1), (20, 67, 3), (24, 64, 3),
            (28, 64, 1), (29, 65, 1), (30, 67, 1), (31, 69, 1), (32, 70, 4), (36, 74, 2), (38, 76, 4),
            (42, 77, 3), (45, 76, 1), (46, 74, 1), (47, 72, 1), (48, 70, 1), (49, 69, 1), (50, 70, 2), (52, 65, 4),
            (56, 67, 1), (57, 69, 1), (58, 70, 1), (59, 67, 1), (60, 69, 1), (61, 70, 1), (62, 72, 2), (64, 71, 6),
            (70, 76, 2), (72, 76, 1), (73, 76, 1), (75, 74, 1), (76, 76, 3), (80, 71, 1), (81, 74, 1), (82, 76, 2),
            (84, 79, 4), (88, 78, 1), (89, 76, 1), (90, 74, 1), (91, 73, 1), (92, 71, 1), (93, 69, 1), (94, 67, 1), (95, 66, 1),
            (96, 70, 2), (98, 67, 1), (99, 65, 1), (100, 67, 1), (101, 69, 1), (102, 70, 1), (103, 72, 1), (104, 74, 1), (105, 75, 1), (106, 77, 1), (107, 79, 4),
            (112, 78, 6), (118, 76, 2), (120, 74, 2), (122, 72, 2), (124, 69, 4),
        ], db=3, side=-0.1, others=lambda at: () if at < 28 else ((-5, 5),) if at < 64 else ((-5, 4), (7, 6), (-12, 4)))

        # Between the street drums, nobody touches it.
        theremin(32, [(0, 74, 20), (20, 78, 12), (32, 79, 10), (42, 75, 6), (48, 74, 16), (64, 81, 16), (80, 78, 16), (96, 82, 10), (106, 79, 6), (112, 76, 8), (120, 73, 8)], 1)
        phrase(32, [(56, 62, 1), (57, 63, 1), (58, 62, 6), (88, 62, 1), (89, 63, 1), (90, 66, 1), (91, 69, 5), (116, 64, 2), (118, 67, 2), (120, 69, 2), (122, 73, 5)], db=-2, side=0.4, others=lambda at: ((-12, 2),))

        # Two of them, one on each side. The low one growls, the high one laughs, then they stop listening to each other.
        phrase(120, [
            (0, 59, 2), (3, 59, 1), (5, 62, 2), (7, 64, 1), (8, 66, 6),
            (32, 55, 2), (35, 55, 1), (37, 59, 2), (39, 62, 1), (40, 67, 6),
            *((64 + i, (64, 67, 71)[i % 3], 1) for i in range(15)), (80, 64, 3), (83, 62, 3), (86, 59, 2), (88, 64, 7),
            *((96 + 2 * i, k, 2) for i, k in enumerate((72, 71, 69, 67, 66, 64, 62, 60))), (112, 63, 8), (120, 59, 8),
        ], db=3, side=-0.6, grow=1.5, others=lambda at: ((-12, 5),))
        phrase(120, [
            (16, 74, 1), (17, 73, 1), (18, 71, 1), (19, 69, 1), (20, 71, 3), (24, 78, 7),
            (48, 79, 1), (49, 78, 1), (50, 76, 1), (51, 74, 1), (52, 73, 1), (53, 74, 1), (54, 71, 2), (56, 74, 2), (58, 79, 5),
            (72, 76, 2), (74, 79, 5), *((80 + i, (76, 74, 71)[i % 3], 1) for i in range(15)),
            *((96 + 2 * i, k, 2) for i, k in enumerate((67, 69, 71, 72, 74, 76, 78, 79))),
            *((112 + i, (75, 76)[i % 2], 1) for i in range(8)), (120, 71, 1), (121, 73, 1), (122, 75, 1), (123, 76, 1), (124, 78, 1), (125, 79, 1), (126, 81, 1), (127, 83, 1),
        ], db=3, side=0.6, who=1, grow=1.5, others=lambda at: () if at < 64 else ((-5, 5),))
        # On top of the last wide part.
        theremin(24, [(0, 83, 9), (9, 79, 4), (13, 81, 3), (16, 83, 5), (21, 79, 4), (25, 76, 7), (32, 78, 9), (41, 81, 4), (45, 83, 3), (48, 83, 5), (53, 78, 4), (57, 74, 7), (64, 84, 9), (73, 83, 4), (77, 79, 3), (80, 76, 5), (85, 79, 4), (89, 84, 7), (96, 81, 6), (102, 76, 8), (112, 81, 14)], -3)
        for bar in bars([LAST]):
            for k, side in ((62, -0.5), (66, 0.5), (74, 0.0)):
                play(bar, 0, k, 13, 0, side, others=((-5, 4),))
    else:
        # In the street drums of the fast song a saxophone talks to itself, where the viola used to repeat the tune.
        phrase(32, [(2, 57, 2), (4, 62, 1), (5, 64, 1), (6, 65, 8), (34, 63, 2), (36, 65, 1), (37, 67, 1), (38, 70, 3), (41, 69, 1), (42, 67, 1), (43, 65, 4), (64, 69, 1), (66, 69, 1), (67, 65, 1), (69, 62, 1), (70, 65, 2), (72, 74, 7),
                    (82, 72, 1), (83, 70, 1), (84, 69, 1), (85, 67, 1), (86, 65, 1), (87, 64, 1), (88, 62, 6), (98, 63, 1), (99, 67, 1), (100, 70, 1), (101, 74, 1), (102, 75, 6), (112, 73, 3), (115, 76, 3), (118, 79, 2), (120, 81, 7)], db=0, side=0.15)

    front = amp(shape(front * 0.5, (80, -14), (180, -1), (600, 0), (1300, 2.5), (3000, 1), (7000, -8)), 2.2, 0.2)
    front = front * bars_at((SEVEN, 4), (DUEL, 4))  # in the solos nobody stands in front of them
    front = front + level(around(front, "tiles", 1.3, 3400, 0, 0.03), lufs(front) - 10)
    ghost = ghost + 0.9 * around(ghost, "far", 2.4, 3000, 0, 0.05)
    out = level(front, -23.0 if SONG == "stomp" else -31.0)
    return out + (level(ghost, -31.0) if SONG == "stomp" else 0)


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

    def sing(bar, s, k, l, db=0):
        """The guitar sings the same an octave up in the strings, and slides into the long ones."""
        a = twang.note(k, l * STEP / R, 0.05)
        t = np.arange(len(a)) / R
        wob = 1 + 0.006 * np.sin(TAU * 5.6 * t) * np.clip((t - 0.16) * 5, 0, 1) - (0.045 * np.exp(-t * 45) if l > 2 else 0)
        put(lead, np.interp(np.cumsum(wob), np.arange(len(a)), a) * np.exp(t * 0.8), who[4].at(bar, s) - 0.004 * R, db)

    def chord(bar, s, l, root, hard=9):
        """Everybody on one chord, the trumpets on top."""
        tones = CHORDS[{34: "Bb", 36: "C", 33: "A", 31: "Gm" if SONG == "chase" else "G", 38: HOME_CHORD}[root]][1]
        top = [k for k in range(82, 60, -1) if k % 12 in tones]
        for i, k in ((0, top[0]), (1, top[1]), (2, top[2] - 12), (3, top[0] - 24)):
            blow(i, bar, s, k, l, hard, (-0.4, 0.4, 0.15, -0.15)[i])

    wires = silence()
    hw = Hands("wires", 0, 1.0)
    for bar in bars([*GRIND, *HAZE[7:], *B1]):
        # A synth far behind everybody. It runs through the chord, and its filter opens so slowly that nobody notices.
        if bar in B1 and SHIFT < 40:
            continue
        ladder = [k for k in range(50, 90) if k % 12 in CHORDS[PLAN[bar]][1]]
        k = bar - 136
        if bar in HAZE:
            put(wires, wire(50, 16 * STEP / R, 120, 3500, open_=2.5), hw.at(bar, 0), 2)
            continue
        if k == 3:
            # Alone for a moment: it slips, as if somebody held the tape.
            put(wires, wire([75, 75, 74, 70, 60, 46], 6 * STEP / R, 500, 3800, 3, bite=0.9), hw.at(bar, 10), 6)
        light = 700 + (k * 110 if bar in GRIND else 1800)
        for s, i in enumerate((0, 2, 1, 3, 0, 2, 4, 1, 0, 3, 1, 2, 0, 4, 3, 1)):
            if k < 4 and bar in GRIND and s % 4 != 2:
                continue
            put(wires, wire(ladder[i], 0.9 * STEP / R, 250, light, 16), hw.at(bar, s), hw.db(9 if s % 4 == 0 else 7), 0.6 if s % 2 else -0.6)
        if bar in GRIND[8:]:
            for j, key in enumerate(ladder[1:4]):
                put(wires, swell(wire(key, 16.5 * STEP / R, 300, 500 + 90 * k, open_=1.0, bite=0.2, apart=0.14), 0.5, 0.2), hw.at(bar, 0), -9, (j - 1) * 0.7)

    # In the street drums they hide in the dirt: a fifth that opens and shuts like a mouth, and the song of the theremin an
    # octave lower, both through a broken speaker.
    rust, voice = silence(), silence()
    song = [(0, 74, 20), (20, 78, 12), (32, 79, 10), (42, 75, 6), (48, 74, 16), (64, 81, 16), (80, 78, 16), (96, 82, 10), (106, 79, 6), (112, 76, 8), (120, 73, 8)]
    for bar in bars(BREAK if GRIND else ()):
        k, root = bar - 32, CHORDS[PLAN[bar]][0]
        root = root + 12 if root >= 38 else root + 24
        for s in (0, 3, 6, 8, 11, 14):
            l = 2.8 if s in (0, 3, 8, 11) else 1.8
            for up, side in ((0, -0.5), (7, 0.5)):
                put(rust, wire(root + up, l * STEP / R, 300, 1100 + 230 * k, 9, bite=1.0), hw.at(bar, s), hw.db(9 if s in (0, 6, 11) else 7), side)
        for i, (at, key, l) in enumerate(song):
            if at // 16 == k:
                before = song[i - 1][1] if i else key
                put(voice, swell(wire([before - 12] + [key - 12] * max(4, l), l * STEP / R, 500, 1300 + 120 * k, open_=0.7, bite=0.6), 0.04, 0.05), hw.at(bar, at % 16), 0, 0.1)

    for bar in bars():
        line = tune(bar)
        # The second time around nobody waits for an answer: the saxophones run under the tune.
        again_ = SONG == "chase" and bar in B1 and SHIFT > 40 or bar in TOP
        if again_ and bar not in WIND:
            for s, k, l in runs(bar):
                put(reeds, sax.note(k - 12, l * STEP / R, 0.04), who[5].at(bar, s), who[5].db(7), -0.35)
        if bar in SOLO:
            for s, k, l in line:
                sing(bar, s, k, l, 7)
            for i, k in ((2, 50), (3, 57)):
                blow(i, bar, 0, under(k + 3, bar, 1), 15, 5, (0.3, -0.3)[i - 2])
        if bar in INTRO[4:]:
            for i, k in ((2, 50), (3, 57)):
                blow(i, bar, 0, under(k + 3, bar, 1), 15, 4 + bar - 52, (0.3, -0.3)[i - 2])
        if bar in HAZE[4:]:
            for i, k in ((2, 50), (3, 57)):
                blow(i, bar, 0, under(k + 3, bar, 1), 15, 3 + bar - 104, (0.3, -0.3)[i - 2])
        if bar in DUEL[4:]:
            # The others start shouting too.
            for s in (0, 5, 9, 13):
                for i, k in enumerate([k for k in range(76, 58, -1) if k % 12 in CHORDS[PLAN[bar]][1]][:4]):
                    blow(i, bar, s, k, 2, 4 + bar - 124, (-0.4, 0.4, 0.15, -0.15)[i])
        if bar in (STABS, LAST):
            for s, root, l, _ in riff(bar):
                chord(bar, s, min(l, 14), root)
            if bar == LAST:
                sing(bar, 0, 81, 14)
        for s, k, l in line if bar not in SOLO else ():
            if again_ and bar in WIND:
                blow(0, bar, s, k, l, 7, -0.35)
                blow(1, bar, s, k - 12, l, 7, 0.4)
            hard = 9 if s in (0, 3, 6) else 8
            if bar in WIND:
                for t, i, side in ((k - 12, 4, 0.35), (under(k - 12, bar), 5, -0.35)):
                    put(reeds, sax.note(t, l * STEP / R, 0.04), who[i].at(bar, s), who[i].db(hard) + 3, side)
                continue
            if SONG == "stomp":
                # The saxophones sing it (see `saxes`), the guitar and the trombones stand behind them.
                wide_ = bar in B1
                blow(2, bar, s, k - 12, l, 9 if wide_ else 6, 0.15)
                if wide_:
                    blow(3, bar, s, under(k - 12, bar, 4), l, 8, -0.2)
                for n in (4, 6) if l >= 9 else ():
                    blow(0, bar, s + n, k, 1, 7, -0.45)
                    blow(1, bar, s + n, under(k, bar), 1, 7, 0.45)
                if SHIFT > 40 and wide_ and l > 2:
                    blow(0, bar, s, k, l, 8, -0.35)
                    blow(1, bar, s, under(k, bar), l, 7, 0.4)
                sing(bar, s, k, l, 0 if wide_ else -7)
                continue
            blow(0, bar, s, k, l, hard, -0.35)
            blow(1, bar, s, under(k, bar), l, hard - 1, 0.4)
            blow(2, bar, s, k - 12, l, hard, 0.15)
            if l > 2:
                blow(3, bar, s, under(k - 12, bar, 4), l, hard - 1, -0.15)
            sing(bar, s, k, l)
        if not line and bar in (*A1, *A2):
            tones = CHORDS[PLAN[bar]][1]
            top = [k for k in range(70, 82) if k % 12 in tones][0]
            for s, l in ANSWERS[bar % 8]:
                keys = [top, under(top, bar), under(top - 12, bar, 0), under(top - 12, bar, 4)]
                for i, k in enumerate(keys):
                    blow(i, bar, s, k, l, 9, (-0.4, 0.4, 0.15, -0.15)[i])
        if bar in B1 and not line:
            for s, l in ((4, 1), (6, 1), (8, 2), (11, 1), (12, 3)):
                for i, k in enumerate([k for k in range(74, 58, -1) if k % 12 in CHORDS[PLAN[bar]][1]][:4] if SONG else (74, 69, 65, 62)):
                    blow(i, bar, s, k, l, 8, (-0.4, 0.4, 0.15, -0.15)[i])
        if bar in BREAK:
            # Low brass, waiting: D, then the note above it that doesn't belong.
            if bar % 2 == 0:
                for i, k in ((2, 50 if PLAN[bar] != "Eb" else 51), (3, 57 if PLAN[bar] != "Eb" else 58), (5, 62 if PLAN[bar] != "Eb" else 63)):
                    blow(i, bar, 0, k, 15 if GRIND and PLAN[bar] == "Eb" else 29, 7, (0, 0, 0.3, -0.3, 0, 0)[i])
            if bar == 39:
                for n, s in enumerate((0, 3, 6, 8, 10, 12, 13, 14, 15)):
                    for i, k in enumerate((73, 69, 64, 57)):
                        blow(i, bar, s, k, 1 if s < 15 else 1, 6 + n * 3 / 8, (-0.4, 0.4, 0.15, -0.15)[i])
        # The low end of the band doubles the open notes of the riff.
        for s, k, l, w in riff(bar):
            if w == "o" and bar not in BREAK:
                k = k if k >= 34 else k + 12
                sec = min(l * STEP / R, 0.42)
                if bar not in GRIND:
                    put(reeds, tuba.note(k, sec, 0.06), who[5].at(bar, s), who[5].db(8), 0.0)
                put(reeds, sax.note(k + 12, sec, 0.05), who[4].at(bar, s), who[4].db(8) - 2, -0.3)
        if bar in (3, 11, 15, 23, 31, 43, 55):
            put(brass, drop.note(next(k for k in (57, 58, 55, 59) if k % 12 in CHORDS[PLAN[bar]][1]), 0.75, 0.1), who[3].at(bar, 13), 0, 0.3)

    brass = shape(brass, (90, -16), (200, -2), (500, 0), (1200, 1.5), (2600, 0), (4200, -4), (8000, -5), (14000, -14))
    brass = amp(press(level(brass, -19), -21, 3, 25), 2.4, 0.18)
    reeds = amp(shape(level(reeds, -19), (60, -8), (120, 0), (900, 1), (3000, -4), (6000, -12)), 2.6, 0.18)
    lead = shape(amp(shape(level(lead, -18), (120, -14), (400, 0), (1200, 4), (4000, 2)), 12.0), (150, -26), (320, -3), (800, 1), (1700, 1.5), (3000, -3), (4600, -12), (7000, -32), (12000, -60))
    lead = lead + level(around(lead, "echo", 1.1, 2600, 0, 0.11), lufs(lead) - 9)
    if SOLO:
        # Overdrive makes everything as loud as everything else, so the solo comes forward only after it.
        lead = lead * bars_at((SOLO, 5.0))

    # Hands: shaken, scraped and slapped sixteenths, and a pair of big drums from a maracatu.
    p = silence()
    tamb = Drum("vcsl/Idiophones/Struck Idiophones/Tambourine 1", [("", 0)], r"Hit", long=0.3)
    cab = Drum("virtuosity/Samples/perc/close/cabasa", [("", 0)], long=0.2)
    conga = Drum("virtuosity/Samples/perc/close/conga", [("", 0)], r"HitN_(51|101)", long=0.4, tune=1.061)
    big = Drum("rusty/Samples/tom_22/mallet", [("cl", 0), ("oh", -4)], long=0.9, tune=1.173)
    ht = Hands("shake", 0, 3, 1.0, 1.4)
    for bar in bars():
        if bar in INTRO[:4] or bar in (STABS, LAST):
            continue
        beat(p, cab, ht, bar, "7354 7354 7354 7365", -9, 0.55)
        if bar in GRIND:
            continue
        if bar in BREAK and bar < 36:
            beat(p, big, ht, bar, ["9... .... ..7. ....", "9..7 .... 8... ..7."][bar % 2], 0, 0.0)
            continue
        beat(p, tamb, ht, bar, ["..5. 8.5. ..5. 8.55", "..5. 8.5. .56. 8.5."][bar % 2], -8, -0.55)
        beat(p, conga, ht, bar, ["...6 ..7. ..6. 7..6", "6..7 ..7. .67. 7.56"][bar % 2], -5, 0.3)
        beat(p, big, ht, bar, ["9..7 ..8. ..8. ..7.", "9... ..8. 9..7 ..8."][bar % 2], 0, 0.0)
    p = shape(p, (45, -10), (80, 0), (300, -2), (2000, 0), (3500, -3), (8000, 0), (14000, -6))

    wind = level(brass, -21.5) + level(reeds, -25.5)
    out = wind + level(around(wind, "square", 0.8, 4200, 0, 0.016), -30) + level(lead, -22.5 if SONG == "stomp" else -24.5) + level(p, -27)
    if SONG:
        out = out + saxes()
    if GRIND:
        wires = shape(wires, (90, -20), (250, -2), (900, 0), (4000, -2), (9000, -10))
        wires = wires + level(around(wires, "echo", 1.4, 3200, 0, 0.32), lufs(wires) - 7)
        out = out + level(wires, -27.5)
        rust = amp(level(rust, -16), 5.0, 0.2) + 1.2 * amp(level(voice, -16), 7.0, 0.2)
        rust = shape(rust, (120, -24), (280, -3), (600, 0), (1500, 1), (2800, -4), (5000, -14), (9000, -34))
        out = out + level(rust + level(around(rust, "shed", 0.5, 2600, 0, 0.01), lufs(rust) - 9), -27)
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
    for bar in bars():
        beat(low, big, h, bar, ["9... ..7. .... ....", "9... ..7. ..6. ...."][bar % 2])
        beat(air, cab, ht, bar, "5243 5243 5243 5254", -4, 0.4)
        beat(air, brush, ht, bar, "..3. 6..3 ..3. 6.3.", 0, -0.3)
        for s, k, v in figure[bar % 4]:
            k += SONG == "stomp" and k == 65 and bar not in GRIND[:15]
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
    for bar in bars():
        beat(d, caixa, hd, bar, CAIXA[bar % 4], -5)
        beat(d, big, hd, bar, ["6... 9... 6... 9..7", "6... 9..6 ..6. 9..."][bar % 2], 1)
        # In the first bars they play the tune too, so you know it long before it comes close.
        line = TUNE[bar % 4] if bar < 4 or bar in INTRO[:4] else tune(bar)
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
    for bar in bars():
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
    for bar in bars():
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
    out = level(out + level(around(out, "awning", 0.45, 3800, 0, 0.007), -33), -23.5)
    # The pulse is in here too, because it has to run on when a song doesn't. It comes round every four bars.
    soft, over = pulse(), int(0.1 * R)
    under_, x = soft[:, :n].copy(), np.linspace(0, 1, over)
    under_[:, :over] = under_[:, :over] * x + soft[:, n:n + over] * (1 - x)
    return out + 0.5 * under_


LAYERS = [pulse, street, drums, bass, guitars, heat, flow, near, menu, stall]


def main():
    if SONG:
        print("plan =", " ".join(PLAN[b] if b is not None else HOME_CHORD for b in ROLE))
    for layer in LAYERS:
        name = "band_" + (SONG + "_" if SONG else "") + layer.__name__
        if SONG and layer not in (pulse, street, drums, bass, guitars, heat, flow, near):
            continue
        if ONLY and layer.__name__ not in ONLY:
            continue
        a = layer()
        if SONG == "chase" and layer in (bass, guitars, heat):
            # Everybody stops in the middle of the bar, as if somebody took a picture (fotografia). The drums don't: they
            # carry you over it. With them it was a hole, and João thought something was broken.
            for bar in (r for r, b in enumerate(ROLE) if b in (15, 47)):
                i, j, n = int((bar * 16 + 6) * STEP), int((bar * 16 + 11.7) * STEP), int(0.03 * R)
                a[:, i:j] *= np.concatenate([np.linspace(1, 0.02, n), np.full(j - i - 2 * n, 0.02), np.linspace(0.02, 1, n)])
        if EVEN and layer in (drums, bass, guitars, heat):
            # Every part of the song is as loud as the others. What makes one bigger is who plays, not the volume.
            x = np.zeros(len(ROLE))
            for (i, j), db in EVEN.items():
                x[i:j] = db
            w = np.hanning(int(0.12 * R))
            a = a * np.convolve(np.pad(np.repeat(10 ** (x / 20), 16 * STEP), len(w), "edge"), w / w.sum(), "same")[len(w):-len(w)]
        if LAST is not None:
            # On the last chord the far ones stop too, and it rings out into the empty bar.
            end = ROLE.index(LAST) * 16 * STEP
            soft = layer in (pulse, street, flow, near)
            a = a * np.interp(np.arange(a.shape[1]), [0, end, end + 3 * STEP, end + 10 * STEP, WHOLE - 6 * STEP, WHOLE - 1], [1, 1, 0.4 if soft else 1, 0 if soft else 1, 0 if soft else 0.5, 0])
        a = ceiling(a)
        # As numbers too, to look at and to mix the films with.
        if os.environ.get("STEMS"):
            np.save(os.path.join(os.environ["STEMS"], name), a.astype(np.float32))
        print("%-14s %.1f LUFS" % (name, lufs(a)), end="  ")
        ogg(name, a, 4, True)


if __name__ == "__main__":
    main()
