"""The sounds that make what you do a part of the song. Each one can be turned on and off in the menu, under Sound.

    python3 -I tools/sounds/keys.py DIR         # DIR comes from fetch.sh
    python3 -I tools/sounds/keys.py DIR call    # only what starts with this

    lead_SONG   short notes on the instrument that leads a song. Kills play its tune with them
    held_SONG   the same, but long: the last note of a fight
    brass       one player of the brass, short, and `chord` the same but long. The game builds the chord of the bar with them
    call_KIND   how this kind of enemy warns you, on top of the sound of the attack. It never waits for the beat
    …_more_N    more takes of sounds you hear all the time

lead, held, brass and chord are files with a note every three keys, from `low` on (see [keys] in data/sound.toml).
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from base import *  # noqa: E402,F403


def of(path, start=0.0, long=None):
    USED.add(path.split("/")[0])
    return rec(os.path.join(SRC, path), start, long)


def dirty(a, k=2.2):
    return np.tanh(a / np.abs(a).max() * k)


sax = Player("bearsax/Samples", r"_vl4_rr", 12)
stab = Player("vsco/Brass/Trumpet/stac", r"_v3_", 12)
sus = Player("vsco/Brass/Trumpet/sus", r"_v3_", 12)
bone = Player("vsco/Brass/OldTrombone/Short", r"_v3_", 12)
slide = Player("vsco/Brass/OldTrombone/Sustain", r"_v4_1", 12)
fallen = Player("vsco/Brass/OldTrombone/Fall", r".", 12)
tuba = Player("tuba/Samples", r"_s_vl4_rr\d_dyn", 12)
bow = Player("vsco/Strings/Solo Contrabass/SusNV", r"_v3_", 12)
shake = Player("vsco/Strings/Cello Section/trem", r"_v2_", 12)
steel = Player("shinyguitar/Samples/acoustic", r"^[a-g]b?\d_vl4_", 0)
chimes = Player("vcsl/Idiophones/Struck Idiophones/Tubular Bells 1", r"_f+_", 0)


def notes():
    # Keys above D (62). The saxophone plays an octave lower, with its own octave quietly on top.
    for i in range(12):
        k = 62 - 7 + 3 * i
        a = mix((dirty(sax.note(k - 12, 0.30, 0.08)), 0, 0), (dirty(sax.note(k, 0.24, 0.08)), -6, 0.003))
        save("lead_stomp_%d" % (i + 1), a, -16.5)
        a = mix((stab.note(k, 0.24, 0.08), 0, 0), (bone.note(k - 12, 0.2, 0.06), -9, 0.004))
        save("lead_chase_%d" % (i + 1), grit(a / np.abs(a).max(), 1.5), -16.5)
    for i in range(4):
        k = 62 + 6 + 3 * i
        a = sax.note(k, 1.7, 0.5)
        t = np.arange(len(a)) / R
        half = -0.9 * np.exp(-t * 28) + 0.3 * np.sin(TAU * 5.4 * t) * np.clip((t - 0.35) * 3, 0, 1)
        a = np.interp(np.cumsum(2 ** (half / 12)), np.arange(len(a)), a)
        save("held_stomp_%d" % (i + 1), room(dirty(a, 1.8), "held", 1.0, 3600, -18), -16.5)
        a = mix((sus.note(k, 1.6, 0.5), 0, 0), (sus.note(k - 12.05, 1.6, 0.5), -5, 0.01))
        save("held_chase_%d" % (i + 1), room(grit(a / np.abs(a).max(), 1.4), "held", 1.0, 3600, -18), -16.5)
    for i in range(10):
        k = 62 - 12 + 3 * i
        save("brass_%d" % (i + 1), grit((bone if k < 62 else stab).note(k, 0.2, 0.06), 1.6), -16.5)
        save("chord_%d" % (i + 1), room(grit((slide if k < 62 else sus).note(k, 1.5, 0.5), 1.3), "chord", 1.0, 3200, -18), -16.5)


def calls():
    """Two things at most, short, and each one a different shape: up, down, a roll, a knock."""
    perc = "virtuosity/Samples/perc/close/"
    hit = lambda p, k=9.0, s=1.0, start=0.0, long=0.6: fall(pitch(of(perc + p, start, long), s), k)
    wood = lambda s, n: hit("claves/Claves1_Hit_v3_rr%d_Close.wav" % n, 22, s)
    guiro = pitch(of(perc + "guiro/Guiro_Fast_rr1_Close.wav", 0, 0.5), 0.8)
    done = {
        # The many ones stay small.
        "reveller": mix((stab.note(65, 0.10, 0.04), 0, 0), (stab.note(66, 0.16, 0.08), 0, 0.12)),
        "latecomer": mix((guiro, 0, 0), (tuba.note(38, 0.22, 0.08), -4, 0.10)),
        "fire_eater": swell(shake.note(56, 0.5, 0.15), 0.3, 0.1),
        "barrel": mix((hit("cowbell/" + sorted(os.listdir(os.path.join(SRC, perc, "cowbell")))[0], 16, 0.7), 0, 0), (hit("cowbell/" + sorted(os.listdir(os.path.join(SRC, perc, "cowbell")))[0], 16, 0.7), -1, 0.14)),
        "huddle": mix(*((wood(0.55 + 0.03 * j, 1 + j % 4), -6 + j, j * 0.055) for j in range(7))),
        "triplets": mix(*((wood(0.95, 1 + j), 0, j * 0.10) for j in range(3))),
        "big_head": fallen.note(57, 0.6, 0.12),
        "big_mouth": mix((dirty(sax.note(41, 0.4, 0.12), 3.5), 0, 0), (dirty(sax.note(42, 0.4, 0.12), 3.5), -5, 0.01)),
        "gentleman": mix((steel.note(50, 0.5, 0.2), 0, 0), (steel.note(56, 0.6, 0.2), 0, 0.15)),
        "godmother": mix((chimes.note(62, 0.9, 0.3), 0, 0), (bow.note(38, 0.6, 0.2), -4, 0)),
        "judge": mix((wood(0.6, 5), 0, 0), (tuba.note(33, 0.18, 0.06), -3, 0), (wood(0.6, 6), 0, 0.26), (tuba.note(33, 0.18, 0.06), -3, 0.26)),
        "king": mix((slide.note(50, 0.55, 0.15), 0, 0), (slide.note(51, 0.55, 0.15), -2, 0.01), (tuba.note(38, 0.5, 0.15), 0, 0)),
    }
    for kind, a in done.items():
        a = a / np.abs(a).max()
        save("call_" + kind, room(a, "call", 0.5, 4200, -20), -18)


def takes():
    click = lambda k=1.0, name="metal_05.ogg": fall(band(pitch(rec(name, 0, 0.3), k), 900, 11000), 45)
    tock = lambda name, k=1.0: fall(band(pitch(rec(name, 0, 0.4), k), 180, 4200), 28)
    shells = [fall(rec("First Shell.mp3", 0.0, 0.42), 5), fall(rec("Subsequent Shells.mp3", 0.35, 0.40), 5), fall(rec("Shell in Chamber.mp3", 0.6, 0.4), 5)]
    rack = rec("Rack.mp3")
    woods = [fall(rec(n), 20) for n in ("wood_02.ogg", "bfh1_wood_hit_02.ogg", "bfh1_wood_hit_03.ogg")]
    # The same three shells in another order, by hands that are never twice the same. It ends when the old one ends.
    for i, (order, k) in enumerate((((1, 0, 2), 0.95), ((2, 1, 0), 1.06), ((0, 2, 1), 0.90))):
        r = rng("reload%d" % i)
        parts = []
        for j, (n, at) in enumerate(zip(order, (0.02, 0.27, 0.50))):
            at += float(r.uniform(-0.018, 0.018)) + 0.018
            parts += [(pitch(shells[n], k * float(r.uniform(0.96, 1.04))), -5.5 + float(r.uniform(-1.5, 1)), at), (woods[(i + j) % 3], -17, at + 0.015)]
        save("reload_more_%d" % (i + 1), mix(*parts, (pitch(rack, 0.97 + 0.03 * i), 0, 0.72), (click(0.8 + 0.1 * i, "metal_08.ogg"), -12, 0.98), (tone(0.12, 190, 90, 30, 28), -8, 1.0)), -19)
    for i in range(2):
        save("shell_more_%d" % (i + 1), mix((pitch(shells[i * 2], 1.05 + 0.1 * i), -4, 0), (woods[i], -15, 0.02), (tone(0.10, 659, 587, 26, 8), -16, 0.0)), -17)
        save("chamber_more_%d" % (i + 1), mix((tock(("Subsequent Shells.mp3", "Shell in Chamber.mp3")[i], 1.25), -2, 0), (click(1.0 + 0.3 * i, "metal_08.ogg"), -5, 0.03), (tone(0.10, 587, 523, 26, 9), -17, 0.03)), -20)
        save("cock_more_%d" % (i + 1), mix((click(0.82 + 0.2 * i, "metal_08.ogg"), -3, 0), (tock("switch_02.ogg", 0.85), -5, 0.004), (click(1.15 + 0.2 * i), 0, 0.055), (tock("switch_01.ogg", 0.65), -3, 0.058)), -25)
    for i, (gun, k) in enumerate((("E_18P.wav", 0.88), ("T_17P.wav", 0.92), ("S_14P.wav", 0.80))):
        real = pitch(rec(gun, 0, 1.5), k)
        iron = fall(band(pitch(rec("metal_0%d.ogg" % (3 + i), 0, 0.5), 0.9), 500, 5200), 16)
        a = mix((fall(band(real, 1500), 30), 2, 0), (fall(grit(band(real, 70, 6000), 3.6), 7.5, 0.03), 0, 0.001), (tone(0.50, 170, 44, 30, 8.5), 1, 0), (fall(band(noise("more%d" % i, 0.16), 120, 900), 30), -3, 0), (iron, -13, 0.012))
        save("heavy_more_%d" % (i + 1), room(grit(a, 1.7), gun, 1.25, 2900, -14, 0.02), -7.5)


if __name__ == "__main__":
    notes()
    calls()
    takes()
