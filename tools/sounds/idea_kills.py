"""A clip for João: the same fight twice. First what a kill sounds like in the game now, then with the song in it: every
kill plays the next note of the song's own tune on a saxophone, the bell follows the chord, the brass shouts the chord of
the bar, shots push only the guitars aside, and the last kill ends the song's phrase. Nothing of this is in the game.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.argv = ["x", os.path.expanduser("~/.cache/fps-sound-work/src")]
os.environ["SONG"] = "stomp"
from base import *  # noqa: E402,F403
import music as m  # noqa: E402
import subprocess  # noqa: E402

HOME = os.path.expanduser("~/.cache/")
STEP, BAR = m.STEP, m.STEP * 16
FIRST, LONG = 8, 8                       # the machine, before its tune comes
GAME = {"Dm": [0, 3, 5, 7, 10], "Eb": [1, 3, 5, 8, 10], "Bb": [0, 3, 5, 8, 10], "A": [-1, 2, 5, 7, 9]}  # [band.chords]
CHORD = [m.PLAN[b] for b in m.ROLE[FIRST:FIRST + LONG]]
# (when in sixteenths, does it die). Somebody who shoots when they want, not on the beat.
SHOTS = [(9.3, 1), (17.6, 0), (21.4, 1), (29.7, 1), (38.2, 1), (45.8, 0), (49.5, 1), (52.6, 1), (55.7, 1), (64.4, 1), (70.3, 0), (74.5, 1), (77.4, 1), (80.6, 1), (88.3, 1), (92.5, 1), (99.6, 1), (103.4, 1), (108.7, 1), (110.6, 1)]
TUNE = [69, 72, 74, 77, 76, 74, 72, 69, 70, 74, 77, 79, 77, 74, 81, 86]


def snd(name):
    o = subprocess.run(["ffmpeg", "-v", "error", "-i", "data/sounds/" + name + ".ogg", "-ac", "2", "-ar", str(R), "-f", "f32le", "-"], capture_output=True, check=True).stdout
    return np.frombuffer(o, np.float32).reshape(-1, 2).T.astype(float)


def higher(a, half):
    k = 2 ** (half / 12)
    x = np.arange(0, a.shape[1] - 1, k)
    return np.stack([np.interp(x, np.arange(a.shape[1]), c) for c in a])


def step_up(notes, n):
    return notes[n % len(notes)] + 12 * (n // len(notes))


def bell(half):
    """Like `ting` in sound.rs: a high D and what rings above it."""
    t = np.arange(int(0.35 * R)) / R
    f = 1174.66 * 2 ** (half / 12)
    a = sum(np.sin(TAU * f * q * t) * np.exp(-t * d) * g for q, d, g in ((1, 24, 1), (2.76, 55, 0.16), (5.4, 90, 0.05))) * 0.2
    return np.stack([a, a])


def fight(idea):
    n = (LONG + 3) * BAR
    band_ = {l: np.load(HOME + "fps-songs/stems/band_stomp_%s.npy" % l).astype(float)[:, FIRST * BAR:FIRST * BAR + n] for l in "pulse street drums bass guitars heat".split()}
    out, over = np.zeros((2, n)), np.zeros((2, n))

    def add(a, at, db=0.0):
        i = int(at * STEP)
        k = min(a.shape[1], n - i)
        over[:, i:i + k] += a[:, :k] * 10 ** (db / 20)

    push = np.ones(n)
    horn = Player("bearsax/Samples", r"_vl4_rr", 12)
    row = 0
    for i, (at, dies) in enumerate(SHOTS):
        add(snd("shot_%d" % (1 + i % 4)), at)
        j = int(at * STEP)
        t = np.arange(int(0.35 * R)) / R
        push[j:j + len(t)] = np.minimum(push[j:j + len(t)], 1 - 0.55 * np.exp(-t * 11))
        if not dies:
            add(snd("hit_%d" % (1 + i % 5)), at)
            continue
        add(snd("kill_%d" % (1 + i % 6)), at, -2)
        grid = math.ceil(at)
        bar = min(grid // 16, LONG - 1)
        notes = GAME[CHORD[bar]]
        last = i == len(SHOTS) - 1
        if not idea:
            add(bell([0, 3, 5, 7, 10, 12][min(row, 5)]), at, 0)
            add(higher(snd("pop_%d" % (1 + row % 4)), step_up(notes, row if row <= 10 else 10 - [2, 1, 0][(row - 11) % 3])), grid)
        else:
            want = TUNE[min(row, len(TUNE) - 1)]
            # The nearest note that goes with this bar.
            key = min((k for k in range(want - 4, want + 5) if (k - 62) % 12 in [x % 12 for x in notes]), key=lambda k: abs(k - want))
            add(bell((key - 62) % 12), at, -1)
            for up, db in ((-12, 0), (0, -5)):
                a = horn.note(key + up, 0.34 if not last else 1.2, 0.08)
                add(say(a, -13 + db), grid)
            add(snd("pop_%d" % (1 + row % 4)), at, -7)
        row += 1
        if row % 5 == 0:
            if idea:
                tones = m.CHORDS[CHORD[bar]][1]
                for s, side in ((0, 0), (3, 1)):
                    for q, k in enumerate([k for k in range(76, 50, -1) if k % 12 in tones][:5]):
                        a = stab.note(k, 0.2, 0.05) if k >= 62 else bone.note(k, 0.2, 0.05)
                        add(say(a, -22, False), math.ceil(at / 2) * 2 + s)
            else:
                add(higher(snd("streak"), step_up(notes, row // 5 - 1)), math.ceil(at / 2) * 2)
            add(snd("fill_%d" % (1 + row // 5 % 3)), math.ceil(at / 4) * 4, -4)
    for l, a in band_.items():
        g = dict(pulse=0.7, street=0.3, drums=1, bass=1, guitars=1, heat=0.35)[l]
        x = np.arange(n) / STEP
        if idea:
            # The last one: a breath, and everybody lands on the next bar together. Then the drums are gone.
            stop = {"drums": [1, 1, 0.1, 0.1, 0, 0], "guitars": [1, 1, 0.1, 0.1, 0, 0], "bass": [1, 1, 0.15, 0.15, 0.8, 0.8]}.get(l, [1, 1, 0.5, 0.5, 1, 1])
            g = g * np.interp(x, [0, 119, 120, 127, 127.5, 176], stop) * (push if l == "guitars" else 1 - (1 - push) * 0.25)
        else:
            g = g * np.interp(x, [0, 111.5, 112, 176], {"drums": [1, 1, 0, 0], "guitars": [1, 1, 0, 0]}.get(l, [1, 1, 1, 1])) * (1 - (1 - push) * 0.3)
        out += a * g
    if idea:
        for s, k in ((120, 81), (121, 79), (122, 77), (123, 76), (124, 73), (125, 76), (126, 79)):
            a = horn.note(k - 12, 0.12, 0.05)
            add(say(a, -16), s)
        for k in (38, 50, 57, 62, 65, 69, 74):
            a = (bone if k < 62 else long_).note(max(k, 45), 1.6, 0.4)
            add(say(a, -24, False), 128)
        a = horn.note(74, 1.6, 0.5)
        add(say(a, -15), 128)
        add(snd("fill_1"), 128, -2)
    else:
        add(snd("cleared"), 112, -3)
    print("idea" if idea else "now", "music %.1f, effects %.1f" % (lufs(out), lufs(over)))
    x = out * 10 ** ((-16 - lufs(out)) / 20) + over * 10 ** (-6 / 20)
    if os.environ.get("LOOK"):
        for i, (at, dies) in enumerate(SHOTS):
            j = int(math.ceil(at) * STEP)
            print(at, dies, "%.0f" % (20 * np.log10(np.sqrt((over[:, j:j + 4 * STEP] ** 2).mean()) + 1e-9) - 6), "band %.0f" % (20 * np.log10(np.sqrt((x[:, j:j + 4 * STEP] ** 2).mean()))), end="; ")
        print()
    k = int(1.5 * R)
    x[:, -k:] *= np.linspace(1, 0, k)
    return x


def say(a, want, dirty=True):
    """This loud while it sounds, whatever the recording was."""
    a = a / np.abs(a).max()
    a = np.tanh(a * 2.2) if dirty else a
    a = a * 10 ** (want / 20) / np.sqrt((a[:int(0.12 * R)] ** 2).mean())
    return np.stack([a, a])


stab = Player("vsco/Brass/Trumpet/stac", r"_v3_", 12)
bone = Player("vsco/Brass/OldTrombone/Short", r"_v3_", 12)
long_ = Player("vsco/Brass/Trumpet/sus", r"_v3_", 12)
a, b = fight(False), fight(True)
x = np.concatenate([a, np.zeros((2, R // 2)), b], 1)
x = m.ceiling(x * 10 ** ((-15 - lufs(x)) / 20), 0.9)
print("second one starts at %.1f" % ((a.shape[1] + R // 2) / R), "long %.1f" % (x.shape[1] / R), "top %.2f" % np.abs(x).max())
subprocess.run(["ffmpeg", "-y", "-v", "error", "-f", "f32le", "-ar", str(R), "-ac", "2", "-i", "-", "-b:a", "192k", HOME + "fps-songs/examples/15_kills_play_the_song.mp3"], input=x.T.astype(np.float32).tobytes(), check=True)
