"""Mixes every single sound of the game out of free recordings, and writes them to data/sounds.

    bash tools/sounds/fetch.sh DIR          # once: downloads the recordings
    python3 -I tools/sounds/mix.py DIR      # needs numpy and ffmpeg
    python3 -I tools/sounds/mix.py DIR whip # only what starts with this

A sound with several files (hit_1, hit_2, ...) plays one of them at random. The band is made by music.py.
Where everything comes from is in data/sounds/CREDITS.txt.

Everything that rewards you is in D minor like the band, and is made of the same few things: thumb piano, bone
(a xylophone), a little bell, and the brass of the band for the big moments. Under them there's always something you
could touch: paper, wood, cloth, metal.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from base import *  # noqa: E402,F403

# ---------- what everything in tune is made of ----------

SETS = {
    "tines": ("vcsl/Idiophones/Plucked Idiophones/Mbira Mavembe (Gandanga), Zimbabwe, Low G", r".", 0),
    "bone": ("vcsl/Idiophones/Struck Idiophones/Xylophone/Hard Mallets", r".", 0),
    "wood": ("vcsl/Idiophones/Struck Idiophones/Balafon/Hard Mallet", r".", 0),
    "glass": ("vcsl/Idiophones/Struck Idiophones/Glockenspiel", r"loud", 0),
    "chime": ("vcsl/Idiophones/Struck Idiophones/Hand Chimes", r"^sus", 0),
    "bell": ("vcsl/Idiophones/Struck Idiophones/Tubular Bells 1", r"_f+_", 0),
    "stick": ("vcsl/Chordophones/Composite Chordophones/Strumstick/Finger", r"rr1", 0),
    "steel": ("shinyguitar/Samples/acoustic", r"^[a-g]b?\d_vl4_", 0),
    "trumpet": ("vsco/Brass/Trumpet/sus", r"_v3_", 12),
    "stab": ("vsco/Brass/Trumpet/stac", r"_v3_", 12),
    "bone_low": ("vsco/Brass/OldTrombone/Short", r"_v3_", 12),
    "trombone": ("vsco/Brass/OldTrombone/Sustain", r"_v4_1", 12),
    "tuba": ("tuba/Samples", r"_s_vl4_rr\d_dyn", 12),
    "bow": ("vsco/Strings/Solo Contrabass/SusNV", r"_v3_", 12),
}
PLAYERS = {}


def note(name, key, long=None, off=0.08):
    if name not in PLAYERS:
        PLAYERS[name] = Player(*SETS[name])
    return PLAYERS[name].note(key, long, off)


def of(path, start=0.0, long=None):
    """One recording from one of the big collections."""
    USED.add(path.split("/")[0])
    return rec(os.path.join(SRC, path), start, long)


def kick(v=14):
    return of("rusty/Samples/kick_24/kick/kick/k_vl%d_rr1.flac" % v, 0, 0.6)


def tom(size):
    """The big drums of the band, tuned to A, F and D."""
    return pitch(of("rusty/Samples/tom_%d/center/cl/t%d_vl%d_rr1.flac" % (size, size, {14: 6, 15: 7, 18: 8}[size]), 0, 1.2), {14: 1.104, 15: 0.95, 18: 1.163}[size])


def agogo(which, hz, v=2):
    """An agogô, bent until its loudest tone is this high."""
    a = of("virtuosity/Samples/perc/close/agogo/Agogo_%s_v%d_rr1_Close.wav" % (which, v), 0, 0.9)
    f = np.abs(np.fft.rfft(a, 1 << 18))
    top = 200 + int(f[1189:].argmax() * R / (1 << 18))
    return pitch(a, hz / top)


def brass(keys, long, hard=1.0):
    """The whole section on one chord, never quite together, pushed until it growls."""
    parts = []
    r = rng("brass%s%f" % (keys, long))
    for i, k in enumerate(keys):
        low = k < 62
        name = ("bone_low" if low else "stab") if long < 0.24 else ("trombone" if low else "trumpet")
        a = note(name, k + r.uniform(-0.07, 0.07), long, 0.06)
        t = np.linspace(0, 1, len(a))
        if long >= 0.24:
            a = a * (0.7 + 0.3 * np.exp(-t * 8) + 0.25 * t ** 2)
        parts.append((a, -2 if low else 0, 0.002 + r.uniform(0, 0.012)))
    a = band(mix(*parts), 90, 9000)
    return grit(a / np.abs(a).max(), 1.0 + 1.6 * hard)


def run_up(name, keys, gap, k=9.0, grow=0.0):
    """Notes one after another."""
    n = len(keys)
    return mix(*((fall(note(name, x, 1.4), k), -grow * (n - 1 - i) / max(n - 1, 1), i * gap) for i, x in enumerate(keys)))


def crash(long=1.8, v=4):
    return swell(of("rusty/Samples/crash_17/cr/oh/cr_vl%d_rr1.flac" % v, 0, long), 0, long * 0.7)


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
    save("shell", mix((pitch(shells[1], 1.12), -4, 0), (wood, -14, 0.02), (tone(0.10, 659, 587, 26, 8), -16, 0.0)), -17)
    # Something that burns down: a match, then hissing that rises.
    t = np.arange(int(1.0 * R)) / R
    hiss = band(noise("fuse", 1.0), 1800, 11000) * (0.25 + 0.75 * t) * (0.75 + 0.25 * np.sign(np.sin(TAU * (9 + 14 * t) * t)))
    save("fuse", mix((fall(band(rec("bfh1_hit_06.ogg"), 200), 22), -2, 0), (hiss, -9, 0.02), (band(rec("fire-1.wav", 1.0, 1.0), 900), -6, 0.0)), -20)
    # The rocket leaves.
    up = np.arange(int(0.45 * R)) / R
    whine = np.sin(TAU * np.cumsum(900 + 2600 * up / 0.45) / R) * np.exp(-up * 6)
    save("rocket", room(mix((fall(band(rec("cannon_02.ogg", 0, 0.6), 80, 5000), 12), 0, 0), (fall(band(noise("rocket", 0.45), 600, 8000), 7), -6, 0), (whine, -17, 0.01)), "rocket", 0.6, 4000, -18), -13)


# ---------- bodies ----------

def reel():
    """The Fisherman's Reel on the whip: the ratchet of a small brass reel, fast, then slower, and the line that sings a little."""
    tick = lambda k, name="metal_05.ogg": fall(band(pitch(rec(name, 0, 0.12), k), 1800, 9000), 70)
    all, at, i = [], 0.0, 0
    while at < 0.62:
        all.append((tick(2.1 + 0.22 * (i % 2) + 0.5 * at), -4 - 9 * at - 2 * (i % 2), at))
        at += 0.017 + 0.050 * (at / 0.62) ** 2.2
        i += 1
    line = swell(band(noise("line", 0.62), 2600, 5200), 0.05, 0.45)
    a = mix(*all, (line, -15, 0.0), (tone(0.5, 1500, 900, 5, 5), -28, 0.0))
    save("reel", a, -27)


def bodies():
    thuds = ["bfh1_hit_06.ogg", "hit_03.ogg", "slam_06.ogg", "bfh1_hit_08.ogg", "slam_04.ogg"]
    wet = ["squish_01_0.mp3", "squish_02.mp3", "squish_04.mp3", "squish_06.mp3", "squishpop.mp3"]
    for i in range(5):
        a = mix((fall(rec(thuds[i]), 16), 0, 0), (tone(0.16, 190 - i * 9, 75, 30, 24), -2, 0), (fall(pitch(rec(wet[i]), 0.9 + i * 0.04), 13), -5, 0.004), (fall(band(rec("squishsplat_impact.mp3"), 1500), 40), -8, 0))
        save("hit_%d" % (i + 1), grit(a, 1.6), -15.5)
    # The same with the strong part of a weapon: a crack in it, and something bright.
    for i in range(3):
        a = mix((fall(rec(thuds[(i * 2) % 5]), 13), 0, 0), (tone(0.26, 240, 58, 26, 15), 0, 0), (fall(pitch(rec(wet[(i + 2) % 5]), 0.82), 10), -4, 0.005),
                (fall(band(rec(["M_21P.wav", "E_18P.wav", "T_17P.wav"][i], 0, 0.3), 1300), 48), -5, 0), (tone(0.3, [1174.7, 1396.9, 1760.0][i], None, 1, 15, [(2.0, 0.2, 24)]), -21, 0.004))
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
    # On top of every death: a knuckle that cracks, and a note. The game plays it higher with every one in a row.
    for i in range(4):
        snap = fall(rec(bones[i][0], bones[i][1] + 0.02, 0.12), 34)
        knock = fall(rec(["wood_02.ogg", "bfh1_wood_hit_02.ogg", "wood_03.ogg", "bfh1_wood_hit_03.ogg"][i]), 32)
        a = mix((band(snap, 300, 7000), -3, 0), (knock, -2, 0), (tone(0.10, 210, 95, 40, 36), 0, 0), (fall(note("wood", 62, 0.4), 13), -1, 0.004), (fall(note("tines", 74, 0.5), 9), -6, 0.004), (fall(note("glass", 74, 0.4), 14), -17, 0.004))
        save("pop_%d" % (i + 1), grit(a, 1.5), -16.5)
    # Every fifth in a row: the band shouts.
    a = mix((brass((50, 57, 62, 69, 74), 0.15), 0, 0.0), (fall(kick(), 6), -1, 0), (fall(tom(18), 5), -6, 0), (fall(crash(0.9), 5), -16, 0), (fall(note("bone", 86, 0.4), 9), -14, 0.0), (fall(note("glass", 86, 0.8), 6), -18, 0.0))
    save("streak", room(a, "streak", 0.6, 4200, -16), -13.5)
    # A critical hit: something breaks that was made of glass and steel. Its ring is A and D, high up.
    for i in range(3):
        crack = fall(band(rec(["M_21P.wav", "U_14P.wav", "W_24P.wav"][i], 0, 0.25), 5200), 46)
        slap = fall(band(rec(["E_18P.wav", "T_17P.wav", "R_30P.wav"][i], 0, 0.2), 500, 2100), 40)
        steel = fall(band(of("vcsl/Idiophones/Struck Idiophones/Anvil/Anvil_Hit%d_v2_rr1_Mid.wav" % (1 + i % 2), 0, 0.5), 900, 2300), 14)
        a = mix((crack, 1, 0), (slap, 0, 0), (steel, -9, 0), (tone(0.24, 210, 52, 26, 14), 1, 0), (fall(rec(thuds[(i * 2) % 5]), 16), -3, 0),
                (fall(note("glass", [81, 86, 81][i], 0.7), 8), -8, 0.003), (fall(note("glass", [86, 93, 93][i], 0.7), 10), -11, 0.028))
        save("crit_%d" % (i + 1), grit(a, 1.7), -11.5)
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
        a = mix((fall(rec(["impactwood07.mp3.flac", "impactwood14.mp3.flac"][i], 0, 0.9), 6), -3, 0), (rec("stomp_01.ogg"), 0, 0), (tone(0.7, 92, 32, 9, 6), 2, 0), (fall(rec(["bfh1_rock_falling_02.ogg", "bfh1_rock_falling_05.ogg"][i], 0, 0.8), 5), -9, 0.03), (kick(), -1, 0))
        save("slam_%d" % (i + 1), room(grit(a, 1.7), "slam%d" % i, 0.6, 1800, -17), -11)
    # Something to bounce on: a drum skin that gives way.
    for i in range(3):
        a = mix((fall(tom([18, 15, 14][i]), 3)[:int(0.6 * R)], 0, 0), (tone(0.3, 95, 260, 11, 10), -3, 0.01), (fall(rec("squish_0%d.mp3" % (i + 2)), 14), -12, 0))
        save("bounce_%d" % (i + 1), a, -16)
    # The right moment has two halves. This one is there at once, and has no note: a skin, a clap of wood, and air.
    a = mix((tone(0.16, 260, 90, 34, 22), 0, 0), (fall(tom(14), 16), -4, 0), (fall(rec("wood_02.ogg"), 34), -5, 0), (fall(band(rec("swosh-22.flac"), 500, 6000), 9), -13, 0.0))
    save("perfect", grit(a, 1.4), -19)
    # And this one is played by the band, on its next sixteenth and in its chord. D here.
    a = mix((fall(agogo("High", 1174.7), 9), -5, 0), (fall(note("wood", 74, 0.5), 7), 0, 0), (fall(note("stick", 74, 0.7), 5), -4, 0.002), (fall(note("tines", 62, 0.7), 5), -6, 0))
    save("landed", room(a, "agogo", 0.6, 5000, -17), -18)
    save("late", fall(band(rec("bfh1_wood_hit_01.ogg"), 100, 900), 25), -24)
    a = mix((fall(agogo("High", 1174.7), 5), 0, 0), (fall(of("vcsl/Idiophones/Struck Idiophones/Tambourine 1/Tamb1_Hit_v2_rr1_Mid.wav", 0, 0.5), 9), -8, 0))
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
    # What the band says when something went well: B flat, C, and home to D without a third, in threes. The level-up
    # says it quickly, an empty street says it loudly, and the end of the night takes its time.
    six = 60 / 140 / 4
    flat, up, home = (46, 53, 58, 62, 65, 70), (48, 55, 60, 64, 67, 72), (50, 57, 62, 69, 74, 76)
    roll = [(of("frankensnare/Samples/14p_basic/top/sn_vl%d_rr%d.flac" % (3 + i, 1 + i % 4), 0, 0.25), -16 + i * 1.3, i * six / 2) for i in range(6)]
    t0 = 0.0
    climb = run_up("tines", (62, 65, 67, 69, 72, 74), six / 2, 7, 8)
    bones_up = run_up("bone", (74, 77, 79, 81, 84, 86), six / 2, 12, 8)
    glitter = run_up("glass", (86, 93, 98, 91, 96, 89, 93, 86, 98), six / 2, 5, -6)
    first = [(climb, -7, t0), (bones_up, -15, t0)] + [(a, db - 2, at) for a, db, at in roll]
    on = six * 3
    a = mix(*first, (brass(flat, 0.13), -3, on - six), (kick(), -4, on - six), (brass(up, 0.13), -2, on + six), (brass(home, 0.75), 0, on + 3 * six), (kick(), 0, on + 3 * six), (tom(18), -5, on + 3 * six), (crash(1.6), -13, on + 3 * six),
            (glitter, -17, on + 4 * six), (fall(note("chime", 74, 1.6), 2.5), -11, on + 3 * six), (fall(note("chime", 81, 1.6), 2.5), -13, on + 3 * six))
    save("level", room(a, "level", 0.9, 4200, -15), -13.5)
    # This one falls on the beat by itself, see `ON_BEAT` in sound.rs, and the band stops fighting on the same beat.
    strum = mix(*((note("steel", k, 2.2, 0.5), -i * 0.6, i * 0.014) for i, k in enumerate((50, 57, 62, 69, 74))))
    a = mix((brass(flat, 0.24), -1, 0), (kick(), 0, 0), (crash(1.2), -14, 0), (brass(up, 0.24), 0, 3 * six), (kick(), -1, 3 * six), (tom(15), -4, 3 * six), (brass(home, 0.9), 1, 6 * six), (kick(), 1, 6 * six), (tom(18), -2, 6 * six), (crash(2.6), -9, 6 * six),
            (strum, -8, 6 * six), (fall(note("bell", 62, 3.0, 0.5), 1.1), -9, 6 * six), (glitter, -21, 8 * six), *((tom(z), -5 - (i % 2) * 2, at * six) for i, (z, at) in enumerate(((14, 1), (14, 2), (15, 4), (18, 5)))))
    save("cleared", room(a, "square", 1.3, 3600, -13), -13)
    # What the drums say when you do well: one beat, and home on the next.
    six_ = [((14, 0), (14, 1), (15, 2), (18, 3)), ((14, 0), (15, 1), (14, 1.5), (15, 2), (18, 3)), ((15, 0), (14, 0.5), (14, 1), (15, 2), (18, 2.5), (18, 3))]
    for i, hits in enumerate(six_):
        a = mix(*((fall(tom(z), 7), -1 - (n % 2) * 2, at * six) for n, (z, at) in enumerate(hits)), *((fall(of("frankensnare/Samples/14p_basic/top/sn_vl%d_rr%d.flac" % (6 + n, 1 + n), 0, 0.2), 14), -7, n * six) for n in range(4)),
                (kick(), 1, 4 * six), (fall(crash(1.6, 3 + i % 2), 2), -9, 4 * six))
        save("fill_%d" % (i + 1), room(a, "fill%d" % i, 0.4, 4000, -18), -14)
    # More of them come: low brass calls once, and the biggest drum answers.
    a = mix((brass((38, 45, 50), 0.62, 1.2), 0, 0), (fall(tom(18), 4), -3, 0), (kick(), -4, 0), (fall(tom(18), 4), -2, 6 * six), (fall(tom(15), 5), -5, 7 * six), (brass((39, 46, 51), 0.2, 1.2), -4, 6 * six))
    save("wave", room(band(a, 40, 2600), "wave", 1.1, 1800, -13), -15)
    # The band was silent, and now everybody comes down on the same beat.
    a = mix((kick(), 1, 0), (tom(18), 0, 0), (tom(15), -4, 0), (tone(1.3, 73.42, 36.7, 3.5, 2.6), 0, 0), (crash(3.0), -5, 0), (crash(2.6, 3), -8, 0.012), (fall(rec("cannon_02.ogg", 0, 0.8), 6), -7, 0))
    save("drop", room(grit(a, 1.5), "drop", 1.0, 3000, -15), -11.5)
    # The end of the night: the tune of the band once more, all of it in the open.
    tune = [(0, 69, 1), (1, 74, 3), (4, 77, 3), (7, 76, 1), (8, 74, 2), (10, 76, 2), (12, 77, 2), (14, 79, 2), (16, 81, 5)]
    parts = []
    for s, k, l in tune:
        parts += [(brass((k - 24, k - 12, k - 5 if k in (74, 81) else k - 4 if k in (77, 72, 79) else k - 7, k), l * six * 0.95, 0.7), -3, s * six)]
        parts += [(fall(note("bone", k + 12, 0.4), 9), -17, s * six)]
    for s, z in ((0, 18), (3, 18), (6, 15), (10, 18), (12, 15), (14, 14), (15, 14), (16, 18), (22, 18), (24, 15), (26, 14), (27, 14)):
        parts += [(tom(z), -5, s * six)] + ([(kick(), -3, s * six)] if z == 18 else [])
    parts += [(brass(flat, 0.3), -1, 22 * six), (brass(up, 0.3), 0, 25 * six), (brass(home, 2.6), 1, 28 * six), (kick(), 1, 28 * six), (tom(18), -2, 28 * six), (crash(4.0), -8, 28 * six), (crash(2.0), -13, 16 * six), (strum, -6, 28 * six),
              (note("bell", 62, 4.5, 1.0), -8, 28 * six), (note("bell", 50, 4.5, 1.0), -8, 28 * six), (glitter, -20, 30 * six)]
    save("won", room(mix(*parts), "won", 1.6, 3600, -13), -13)
    # Gold teeth, picked up: a click of bone, and a note that the game plays higher each time.
    for i, n in enumerate(["chips-stack-1.ogg", "chips-stack-3.ogg", "chips-stack-5.ogg"]):
        a = mix((fall(pitch(rec(n), 1.2), 34), -5, 0), (fall(note("bone", 74, 0.35), 15), 0, 0.002), (fall(note("tines", 74, 0.5), 10), -7, 0.002), (fall(note("glass", 86, 0.5), 11), -13, 0.004))
        save("tooth_%d" % (i + 1), a, -23)
    # Paid for: coins on wood, and two notes that agree.
    save("paid", mix((fall(rec("item_coins_02.ogg"), 6), 0, 0), (fall(rec("wood_02.ogg"), 26), -3, 0.02), (fall(note("tines", 69, 0.9), 5), -5, 0.05), (fall(note("tines", 74, 1.2), 4), -4, 0.05 + six), (fall(note("glass", 86, 0.8), 6), -16, 0.05 + six)), -18)
    # Not enough: two knocks on an empty box, half a tone down.
    save("poor", mix((fall(pitch(rec("wood_02.ogg"), 0.6), 18), 0, 0), (fall(pitch(rec("wood_02.ogg"), 0.52), 18), -1, 0.13), (fall(note("tines", 51, 0.3), 14), -3, 0), (fall(note("tines", 50, 0.4), 11), -2, 0.13)), -19)
    # The doors of the houses are thrown open: the upper halves hit the wall, then the lower ones. The drum is the band's, on D.
    a = mix((fall(band(rec("door_open.ogg"), 120, 5000), 9), -6, 0), (fall(rec("bfh1_wood_hit_02.ogg"), 16), -2, 0.27), (fall(rec("bfh1_wood_hit_03.ogg"), 13), 0, 0.53), (fall(note("wood", 50, 0.4), 12), -7, 0.27), (fall(note("wood", 45, 0.5), 10), -6, 0.53), (fall(tom(18), 5), -7, 0.53))
    save("open", room(band(a, 50, 6000), "square", 0.9, 3000, -14), -20)
    # Through a door into the next street.
    save("door", room(mix((fall(rec("door_open.ogg"), 5), 0, 0), (swell(band(noise("street", 0.6), 200, 2600), 0.12, 0.4), -10, 0.05), (tone(0.35, 90, 48, 10, 11), -3, 0.02)), "door", 0.6, 3000, -14), -18)
    # A mask grows: wood that stretches, and four notes that go up.
    save("grew", room(mix((swell(pitch(rec("wooden_01.ogg"), 0.7), 0.1, 0.2), -2, 0), (run_up("tines", (62, 65, 69, 74), 0.09, 4), -1, 0.1), (fall(note("chime", 74, 1.2), 3), -9, 0.37), (fall(rec("rustle15.flac"), 7), -14, 0.0)), "grew", 0.7, 4500, -15), -18)
    # Something else took the hit: old wood, iron, and a low D.
    a = mix((fall(rec("bfh1_wood_hit_01.ogg"), 16), 0, 0), (fall(band(of("vcsl/Idiophones/Struck Idiophones/Anvil/Anvil_Hit2_v1_rr1_Mid.wav", 0, 0.8), 300, 2400), 7), -7, 0), (fall(tom(18), 6), -1, 0), (fall(note("chime", 62, 0.9), 5), -7, 0.004))
    save("blocked", room(a, "blocked", 0.5, 4000, -17), -15)
    # A church bell, right in front of you.
    big = mix((note("bell", 50, 3.6, 0.8), 0, 0), (note("bell", 38, 3.6, 0.8), -1, 0), (note("bell", 62, 2.5, 0.8), -9, 0))
    save("bell", room(mix((fall(big / np.abs(big).max(), 0.9), 0, 0), (fall(rec("bfh1_metal_hit_03.ogg"), 12), -8, 0), (fall(kick(), 6), -6, 0)), "tower", 1.4, 3600, -13), -12)
    # What you agreed to: the same bell with a note beside it that doesn't belong, and somebody breathing in.
    low = mix((note("bell", 50, 3.0, 0.8), 0, 0), (note("bell", 51, 3.0, 0.8), -3, 0.02), (swell(note("bow", 38, 2.2, 0.4), 0.3, 0.8), -5, 0), (swell(note("bow", 39, 2.2, 0.4), 0.7, 0.8), -6, 0.1))
    save("curse", room(mix((low, 0, 0.05), (swell(rec("qubodup-GhostMoan02.wav", 0, 1.8), 0.6, 0.9), -9, 0.1), (tone(1.2, 73.4, 38, 3, 3), -4, 0.05)), "curse", 1.2, 2400, -14), -16)
    # Faster than sound.
    save("bang", room(mix((fall(band(noise("boom", 0.5), 60, 5200), 14), 0, 0), (tone(0.5, 120, 34, 14, 8), 1, 0)), "bang", 0.9, 3600, -11), -11)
    # The candle is out and somebody knows you: a cracked bell, and a voice that is hardly there.
    b = mix((note("bell", 50, 3.3, 0.8), 0, 0), (note("bell", 51, 3.3, 0.8), -4, 0), (note("bell", 38, 3.3, 0.8), -1, 0.08))
    b = b / np.abs(b).max()
    ghost = rec("qubodup-GhostMoan03.wav", 0, 3.0)
    save("known", room(mix((fall(b, 0.8), 0, 0), (swell(ghost, 0.8, 1.6), -7, 0.3), (fall(band(noise("blown", 0.5), 200, 2200), 9), -9, 0), (tone(1.6, 62, 38, 2, 2), -3, 0)), "known", 1.2, 2200, -15), -14)
    a = mix((swell(pitch(b, 1.5)[::-1][-int(1.4 * R):], 0.9, 0.05), -4, 0), (fall(pitch(b, 2.0), 2.5), -6, 1.4))
    save("gone", room(a, "gone", 1.0, 3000, -15), -20)
    # They pulled at it: cloth tears, wood knocks.
    tear = pitch(rec("rustle07.flac", 0.9, 0.7), 0.9)
    save("pulled", mix((tear, 0, 0), (fall(rec("wooden_01.ogg"), 9), -1, 0.03), (tone(0.7, 88, 36, 6, 5), 2, 0.03), (fall(b, 2.2)[:int(1.4 * R)], -5, 0.03), (fall(rec("wooded_box_open.ogg"), 10), -5, 0.16)), -12)
    # Low brass walks down four steps and sits down.
    parts = []
    for i, (k, l) in enumerate(((62, 0.6), (60, 0.6), (58, 0.6), (57, 0.7), (50, 2.6))):
        at = i * 0.64 + (0.12 if i == 4 else 0)
        parts += [(brass((k - 12, k - 5, k) if i < 4 else (38, 45, 50, 53), l, 0.4), -i * 0.5, at), (tom(18), -5, at), (note("tuba", k - 24 if k > 57 else 33 if k == 57 else 38, min(l, 1.0)), -4, at)]
    parts += [(kick(), 0, 2.68), (note("bell", 38, 3.2, 1.0), -7, 2.68), (swell(rec("qubodup-GhostMoan03.wav", 0, 2.4), 0.8, 1.2), -16, 2.7)]
    save("lost", room(band(mix(*parts), 40, 3800), "lost", 1.5, 2400, -13), -15.5)


# ---------- cards and menu ----------

def paper():
    r"""The cards. Paper first, and the note only colours it. The better the card, the more there is."""
    for i, n in enumerate(["card-place-2.ogg", "card-place-3.ogg", "card-place-4.ogg", "card-shove-4.ogg"]):
        a = mix((fall(rec(n), 9), 0, 0), (tone(0.09, 170, 90, 30, 34), -5, 0.01), (fall(note("tines", 50, 0.4), 13), -9, 0.01))
        save("deal_%d" % (i + 1), a, -25)
    turn = [mix((fall(rec(n), 10), 0, 0), (fall(band(rec("paper_01.ogg"), 800), 14), -9, 0)) for n in ["card-slide-7.ogg", "card-slide-8.ogg", "card-slide-4.ogg", "card-slide-6.ogg"]]
    for i, p in enumerate(turn):
        save("flip_%d" % (i + 1), p, -23)
    # Worn: paper and a dry knock.
    save("flip_worn", mix((turn[0], 0, 0), (fall(note("wood", 62, 0.3), 16), -5, 0.03)), -24)
    # Fine: it rings, two notes.
    a = mix((turn[1], -1, 0), (fall(note("wood", 62, 0.3), 14), -5, 0.03), (fall(note("chime", 69, 1.0), 4.5), -5, 0.03), (fall(note("chime", 74, 1.2), 4), -4, 0.03 + 0.054), (fall(note("glass", 86, 0.7), 7), -15, 0.03 + 0.054))
    save("flip_fine", room(a, "fine", 0.6, 5000, -19), -20.5)
    # Royal: the table shakes, it runs up two octaves, and the band breathes in.
    shine = run_up("glass", (74, 77, 81, 86, 89, 93, 98), 0.036, 5, 5)
    air = swell(np.concatenate([crash(1.0, 3)[::-1][-int(0.26 * R):], np.zeros(200)]), 0.05)
    a = mix((turn[2], 0, 0), (fall(kick(), 5), 0, 0.02), (fall(tom(18), 3), -3, 0.02), (air, -13, 0), (run_up("tines", (62, 65, 69, 74, 77), 0.045, 4, 5), -3, 0.03), (shine, -11, 0.03),
            (swell(brass((50, 57, 62, 69, 74), 0.95, 0.3), 0.16, 0.5), -4, 0.16), (fall(note("bell", 62, 2.0, 0.6), 1.6), -7, 0.26), (fall(note("chime", 81, 1.8), 2.2), -9, 0.28), (crash(1.8, 3), -15, 0.26))
    save("flip_royal", room(a, "royal", 1.2, 4600, -14), -15)
    save("hover", mix((fall(band(rec("contact1.wav"), 300), 30), 0, 0), (fall(note("tines", 62, 0.2), 20), -4, 0)), -32)
    # The note at a door: a sheet unfolds, and the band plucks two notes of its chord for it. D here.
    save("note", mix((fall(rec("card-slide-6.ogg"), 13), 0, 0), (fall(band(rec("paper_01.ogg"), 600), 16), -7, 0.02)), -28)
    save("read", mix((fall(note("tines", 62, 0.6), 7), 0, 0), (fall(note("stick", 62, 0.5), 8), -9, 0.002), (fall(note("wood", 62, 0.2), 20), -12, 0)), -25)
    save("leave", mix((fall(rec("card-shove-2.ogg"), 6), 0, 0), (fall(note("tines", 57, 0.4), 9), -7, 0.02), (fall(note("tines", 50, 0.5), 8), -7, 0.12)), -23)

    # Taking one: snatched off the string, and a hand on the table.
    grab = mix((fall(rec("card-shove-2.ogg"), 7), 0, 0), (tone(0.25, 110, 55, 16, 14), -1, 0), (fall(rec("bfh1_wood_hit_02.ogg"), 24), -7, 0.004), (swell(band(noise("fly", 0.4), 700, 3000), 0.2, 0.18), -15, 0.08))
    save("take_worn", room(mix((grab, 0, 0), (fall(note("tines", 62, 0.7), 6), -4, 0.01), (fall(note("wood", 69, 0.4), 11), -8, 0.01)), "worn", 0.4, 4500, -19), -18.5)
    save("take_fine", room(mix((grab, 0, 0), (run_up("tines", (62, 69, 74), 0.054, 5), -3, 0.01), (fall(note("chime", 74, 1.2), 3.5), -7, 0.118), (fall(note("glass", 93, 0.8), 6), -18, 0.118)), "take", 0.6, 5000, -18), -16.5)
    a = mix((grab, 0, 0), (kick(), 0, 0), (brass((50, 57, 62, 69, 74), 0.14), 0, 0.0), (brass((50, 57, 62, 69, 74, 81), 0.55, 0.8), 0, 0.161), (tom(18), -3, 0.161), (run_up("glass", (86, 89, 93, 98, 101), 0.054, 5), -14, 0.161), (fall(note("bell", 62, 2.0, 0.6), 1.8), -8, 0.161), (crash(1.6), -14, 0.161))
    save("take_royal", room(a, "crown", 1.0, 4600, -15), -13.5)
    # A mask: hollow wood against a face, a cord pulled tight, and a breath from inside.
    a = mix((fall(pitch(rec("wooden_01.ogg"), 0.85), 14), 0, 0), (fall(pitch(rec("wooded_box_open.ogg"), 0.9), 12), -3, 0.11), (fall(rec("rustle09.flac"), 6), -8, 0.16), (swell(pitch(rec("breath_02.ogg"), 0.7), 0.1, 0.2), -12, 0.25), (fall(note("tines", 50, 1.4), 3), -3, 0.11), (fall(note("tines", 57, 1.4), 3), -5, 0.165), (fall(note("tines", 65, 1.6), 3), -4, 0.22), (tone(0.4, 73.4, None, 1, 8), -2, 0.11))
    save("take_mask", room(a, "face", 0.7, 3200, -14), -16.5)
    # A stitch: the needle goes in, the thread runs through, and a string is plucked.
    a = mix((fall(rec("contact1.wav"), 40), -4, 0), (swell(pitch(rec("rustle07.flac", 0.9, 0.35), 1.5), 0.08, 0.1), -3, 0.03), (fall(rec("contact1.wav"), 40), -7, 0.21), (fall(note("stick", 69, 0.8), 5), -2, 0.10), (fall(note("stick", 74, 1.2), 4), 0, 0.21), (fall(note("glass", 86, 0.6), 8), -17, 0.21))
    save("take_stitch", room(a, "thread", 0.5, 4500, -18), -18)
    # A part: it slides in, locks, and the metal answers.
    lock = rec("Rack.mp3")
    a = mix((fall(band(lock, 200, 7000), 5), 0, 0), (fall(rec("bfh1_metal_hit_03.ogg"), 16), -5, 0.16), (fall(band(of("vcsl/Idiophones/Struck Idiophones/Anvil/Anvil_Hit1_v1_rr1_Mid.wav", 0, 0.8), 400, 2400), 6), -10, 0.16), (tone(0.25, 146.8, 73.4, 20, 14), -1, 0.16), (fall(note("chime", 62, 1.2), 4), -7, 0.16), (fall(note("chime", 69, 1.2), 4), -9, 0.16))
    save("take_part", room(a, "bench", 0.4, 4200, -18), -17)
    # Into the sack: it slides down the cloth, lands on what's already in there, and the cord is pulled.
    a = mix((swell(rec("rustle15.flac", 0, 0.32), 0.05, 0.18), -4, 0), (fall(pitch(rec("bfh1_metal_hit_03.ogg"), 0.72), 20), -10, 0.20), (fall(pitch(rec("wooden_01.ogg"), 0.6), 16), -5, 0.20), (tone(0.28, 105, 48, 18, 13), 0, 0.20), (fall(rec("rustle09.flac"), 9), -7, 0.24), (swell(pitch(rec("rustle07.flac", 0.9, 0.3), 1.3), 0.06, 0.12), -9, 0.42), (fall(note("tines", 50, 0.8), 6), -9, 0.20))
    save("sack", room(a, "sack", 0.35, 3000, -20), -18)
    # A hook: hammered into the wall, three strokes, each a little higher.
    a = mix(*((mix((fall(rec("bfh1_metal_hit_03.ogg"), 26), -4, 0), (fall(rec("wood_03.ogg"), 24), -2, 0), (fall(note("chime", k, 0.9), 6), -4, 0)), i * 1.2, i * 0.107) for i, k in enumerate((62, 69, 74))))
    save("take_hook", room(a, "wall", 0.5, 4200, -17), -17)
    # A drink: the cork, three gulps, and warmth.
    gulps = [(swell(tone(0.085, 190 + i * 25, 420 + i * 40, 26, 9), 0.012, 0.03), -2 - i, 0.13 + i * 0.125) for i in range(3)]
    a = mix((tone(0.05, 380, 900, 60, 45), 0, 0), (fall(band(noise("cork", 0.05), 600, 3000), 80), -8, 0), *gulps, (swell(band(noise("ah", 0.5), 400, 1600), 0.1, 0.35), -17, 0.5), (run_up("tines", (57, 62, 65, 69), 0.05, 4), -7, 0.48))
    save("take_drink", room(a, "glass", 0.4, 3800, -19), -18)
    save("tick", mix((fall(rec("wood_02.ogg"), 45), 0, 0), (tone(0.05, 880, None, 1, 70), -8, 0)), -27)


# ---------- things you carry ----------

def bent(a, hz):
    """A note whose height goes through these, one after another."""
    k = np.interp(np.linspace(0, 1, len(a)), np.linspace(0, 1, len(hz)), hz)
    at = np.cumsum(k)
    return np.interp(at[at < len(a) - 1], np.arange(len(a)), a)


def carried():
    six = 60 / 140 / 4
    keys = [(fall(pitch(rec("bfh1_metal_hit_03.ogg"), 1.7 + i * 0.23), 26), -12 - i * 1.5, 0.03 + t) for i, t in enumerate((0, 0.045, 0.075, 0.13, 0.19))]
    # An item: off the string, its chain rattles, and wood knocks on wood.
    a = mix((fall(rec("card-shove-2.ogg"), 7), -2, 0), *keys, (fall(rec("bfh1_wood_hit_02.ogg"), 24), -5, 0.02), (fall(note("wood", 62, 0.4), 11), -3, 0.02), (fall(note("wood", 69, 0.5), 9), -4, 0.02 + six), (fall(note("tines", 74, 1.0), 5), -4, 0.02 + six), (tone(0.2, 120, 60, 18, 16), -3, 0.02))
    save("take_item", room(a, "take", 0.5, 4500, -18), -17.5)
    # A relic: a sheet of tin that bends, a bell a street away, and somebody holds one low note.
    tin = mix((fall(pitch(rec("bfh1_metal_hit_03.ogg"), 0.55), 7), 0, 0), (fall(band(of("vcsl/Idiophones/Struck Idiophones/Anvil/Anvil_Hit1_v1_rr1_Mid.wav", 0, 0.8), 300, 3000), 6), -7, 0.004))
    wob = bent(tin, (1.0, 1.35, 0.85, 1.2, 0.95, 1.05, 1.0))
    a = mix((wob, 0, 0), (fall(note("bell", 50, 2.8, 0.7), 1.4), -4, 0.10), (fall(note("bell", 57, 2.4, 0.7), 1.8), -9, 0.10), (swell(note("bow", 38, 1.8, 0.4), 0.25, 0.9), -7, 0.08), (run_up("tines", (62, 65, 69, 74), six / 2, 4), -4, 0.10), (fall(tom(18), 4), -4, 0.10))
    save("take_relic", room(a, "relic", 1.3, 3400, -13), -15)
    # One of a kind: the chain falls into your hand, everything stops, and then the band stands up.
    links = [(fall(pitch(rec("bfh1_metal_hit_03.ogg"), 1.25 + (i % 3) * 0.2), 22), -9 + i * 0.5, i * 0.036) for i in range(9)]
    on = 4 * six
    a = mix(*links, (swell(crash(1.2, 3)[::-1][-int(0.40 * R):], 0.3), -9, 0.03), (kick(), 2, on), (tom(18), 0, on), (tom(15), -4, on), (brass((38, 50, 57, 62, 69, 74, 77), 1.5, 1.0), 0, on), (crash(3.0), -8, on), (fall(note("bell", 62, 3.4, 0.8), 1.0), -5, on),
            (fall(note("bell", 38, 3.4, 0.8), 1.0), -4, on), (run_up("glass", (74, 77, 81, 86, 89, 93, 98, 101), six / 2, 4), -11, on + six))
    save("take_single", room(a, "crown", 1.6, 4200, -13), -12.5)
    # A hit in time: the rim of the drum. The fourth is all of it.
    for i in range(3):
        a = mix((fall(of("frankensnare/Samples/14p_basic/top/sn_vl%d_rr%d.flac" % (7 + i, 1 + i), 0, 0.2), 20), -6, 0), (fall(tom(14), 13), 0, 0), (fall(note("wood", 62, 0.3), 16), -5, 0))
        save("drum_%d" % (i + 1), a, -19)
    a = mix((kick(), 1, 0), (tom(18), 0, 0), (fall(tom(15), 4), -2, 0.012), (tone(0.9, 73.42, 36.7, 5, 4), -1, 0), (fall(of("frankensnare/Samples/14p_basic/top/sn_vl10_rr1.flac", 0, 0.25), 12), -4, 0), (swell(band(noise("skin", 0.5), 120, 1400), 0.02, 0.4), -9, 0))
    save("drum_all", room(a, "square", 0.8, 3000, -15), -12.5)
    # A rooster made of tin, with a reed in it: co-co-ri-coo.
    t = lambda long: band(note("trumpet", 69, long, 0.05), 500, 4200)
    parts, at = [], 0.0
    for long, hz, db in ((0.16, (0.8, 1.05, 0.95), -4), (0.15, (0.95, 1.2, 1.1), -3), (0.26, (1.2, 1.62, 1.55, 1.4), 0), (0.75, (1.3, 1.7, 1.62, 1.5, 1.35, 1.05, 0.72), -1)):
        n = bent(t(long * 1.7), hz)[:int(long * R)]
        n = n / np.abs(n).max()
        wah = band(n, 900, 1900) * 1.6 + n * 0.5
        parts.append((swell(grit(wah, 3.2), 0.012, 0.06 if long < 0.5 else 0.25), db, at))
        at += long + 0.035
    save("crow", room(mix(*parts, (swell(band(noise("reed", at), 1800, 5000), 0.02, 0.3), -24, 0)), "roofs", 1.1, 3800, -13), -16)
    # Ready again at once: a spring jumps back, and two quick notes.
    a = mix((bent(fall(note("stick", 50, 0.7), 5), (0.7, 1.9, 1.2, 1.6, 1.4)), -5, 0), (fall(rec("contact1.wav"), 40), -3, 0), (fall(note("tines", 69, 0.6), 8), -2, 0), (fall(note("tines", 81, 0.8), 6), -1, six / 2), (fall(note("chime", 81, 0.9), 5), -8, six / 2))
    save("again", a, -19)
    # A wound that goes over: two rings knock against each other.
    save("shared", mix((fall(note("glass", 81, 0.7), 8), 0, 0), (fall(note("glass", 82, 0.7), 7), -2, 0.03), (fall(pitch(rec("bfh1_metal_hit_03.ogg"), 2.4), 30), -8, 0)), -25)
    # Everybody on their knees: a bell, cloth, and a floor of wood.
    knees = [(fall(rec("bfh1_wood_hit_0%d.ogg" % (1 + i % 3)), 15), -7 - (i * 5) % 4, 0.05 + i * 0.031) for i in range(7)]
    a = mix((fall(note("bell", 50, 3.0, 0.8), 1.1), 0, 0), (fall(note("bell", 57, 2.6, 0.8), 1.4), -6, 0), *knees, (fall(rec("rustle09.flac"), 5), -9, 0.04), (swell(rec("qubodup-GhostMoan02.wav", 0, 1.6), 0.4, 0.8), -15, 0.1))
    save("kneel", room(a, "tower", 1.5, 3000, -12), -14.5)
    # The candle was out, and then it wasn't.
    a = mix((fall(band(noise("blown", 0.4), 200, 2200), 9), -6, 0), (swell(pitch(rec("spell_fire_03.ogg"), 0.9), 0.05), 0, 0.14), (run_up("tines", (62, 69, 74), six / 2, 5), -4, 0.16), (fall(note("chime", 74, 1.4), 3), -8, 0.24))
    save("stub", room(a, "flare", 0.7, 4000, -16), -16)
    # Paper that was folded for a long time.
    a = mix((fall(rec("card-slide-6.ogg"), 8), 0, 0), (fall(band(rec("paper_01.ogg"), 400), 9), -2, 0.09), (run_up("tines", (57, 62, 65, 72, 69), 0.12, 3), -3, 0.12), (swell(note("bow", 50, 1.6, 0.4), 0.3, 0.8), -12, 0.15))
    save("letter", room(a, "letter", 1.0, 3600, -14), -17)
    # Up into the air behind somebody: a rope runs out and pulls.
    a = mix((swell(band(noise("rope", 0.45), 500, 3200), 0.12, 0.25), -5, 0), (swell(pitch(rec("rustle07.flac", 0.9, 0.35), 1.2), 0.05, 0.15), -3, 0), (tone(0.35, 70, 190, 7, 7), -1, 0.03), (fall(note("stick", 50, 0.6), 8), -5, 0.05))
    save("along", a, -18)


def burning():
    """Your candle, when you burn it on purpose. Fire is real, and the notes are the band's."""
    six = 60 / 140 / 4
    fire = lambda name, k=1.0, *a: pitch(rec(name, *a), k)
    # It catches: a breath of air, then the flame stands up, with a low push under it.
    a = mix((swell(band(noise("draw", 0.22), 300, 2600), 0.16, 0.04), -8, 0), (swell(fire("spell_fire_03.ogg", 0.75), 0.02, 0.5), 0, 0.10), (tone(0.5, 60, 150, 6, 6), -1, 0.09), (fall(tom(15), 9), -5, 0.10), (run_up("tines", (50, 57, 62, 69), six / 2, 6), -10, 0.12))
    save("ignite", room(a, "ignite", 0.5, 4200, -17), -15)
    # Another press while it burns: a bellows, a tongue of flame and one struck note. The game plays it a step higher each time.
    a = mix((swell(band(noise("bellows", 0.16), 500, 4200), 0.05, 0.05), -5, 0), (swell(fire("spell_fire_03.ogg", 1.25), 0.004, 0.22), 0, 0.03), (tone(0.22, 110, 230, 12, 9), -4, 0.03), (fall(note("tines", 62, 0.8), 6), -7, 0.03), (fall(tom(18), 14), -9, 0.03))
    save("feed", room(a, "ignite", 0.35, 4200, -19), -11)
    # Let go: wax runs over the wick.
    a = mix((fall(band(noise("wet", 0.8), 2400, 9000), 5.5), 0, 0), (fall(band(noise("wet2", 0.5), 700, 2400), 10), -5, 0), (tone(0.18, 170, 70, 20, 18), -4, 0))
    save("hiss", a, -23)
    # Not enough of it: two sparks and nothing.
    a = mix((fall(band(noise("no1", 0.12), 1800, 7000), 40), 0, 0), (fall(band(noise("no2", 0.2), 1500, 6000), 26), -3, 0.09), (fall(note("wood", 50, 0.3), 14), -4, 0.09))
    save("fizzle", a, -22)
    # Somebody stands in it.
    for i in range(3):
        a = mix((fall(band(noise("fry%d" % i, 0.32), 1200, 7500), 11 + 2 * i), 0, 0), (fall(band(noise("cloth%d" % i, 0.2), 200, 900), 16), -3, 0.01))
        save("singe_%d" % (i + 1), a, -25)
    # A ring of fire that jumps out.
    a = mix((kick(), 0, 0), (swell(fire("spell_fire_03.ogg", 0.62), 0.004, 0.5), 0, 0), (fall(band(noise("whirl", 0.7), 160, 1600), 6), -3, 0.02), (tone(0.6, 120, 40, 6, 5), -2, 0), (fall(note("bell", 50, 1.4, 0.6), 3), -13, 0))
    save("ring", room(a, "square", 0.8, 3200, -14), -14)
    # Put out between two fingers. The street holds its breath.
    a = mix((fall(rec("contact1.wav"), 30), -5, 0), (fall(band(noise("fingers", 0.5), 1800, 7000), 9), -3, 0.03), (swell(band(noise("held", 1.2), 90, 420), 0.10, 0.8), -7, 0.06), (fall(note("bow", 38, 1.2, 0.3), 2.0), -10, 0.05))
    save("snuffed", room(a, "dark", 1.4, 1800, -13), -18)
    # Letting go throws you: all of the fire at once, and the horns see you off.
    a = mix((kick(), 2, 0), (swell(fire("spell_fire_03.ogg", 0.9), 0.003, 0.4), 0, 0), (swell(band(noise("gone", 0.9), 400, 3600), 0.05, 0.6), -3, 0.02), (tone(0.7, 70, 240, 5, 4), -2, 0.01), (brass((50, 57, 62, 69), 0.6, 0.9), -6, 0.02))
    save("comet", room(a, "roofs", 0.9, 3800, -14), -13.5)
    # One quick step: cloth and air.
    a = mix((swell(pitch(rec("rustle07.flac", 0.9, 0.3), 1.5), 0.02, 0.12), 0, 0), (swell(band(noise("step", 0.28), 600, 4200), 0.05, 0.16), -2, 0), (tone(0.2, 90, 160, 14, 12), -3, 0))
    save("dash", a, -19)
    # Teeth on a clay plate, and a small bell for whoever left them.
    keys = [(fall(note("glass", k, 0.4), 16), -6 - i, i * 0.045) for i, k in enumerate((86, 81, 89, 84, 93))]
    a = mix(*keys, (fall(note("wood", 57, 0.3), 14), -3, 0), (fall(note("bell", 74, 1.8, 0.6), 2.4), -5, 0.16), (fall(note("chime", 81, 1.4), 3), -8, 0.16 + six))
    save("offering", room(a, "chapel", 1.2, 3600, -14), -17.5)
    # A taller candle: poured wax, and an organ that goes up a step.
    a = mix((swell(band(noise("pour", 0.8), 250, 1500), 0.2, 0.4), -6, 0), (run_up("tines", (50, 57, 62, 65, 69, 74), six, 3), -2, 0.10), (swell(note("bow", 50, 2.0, 0.4), 0.3, 1.0), -8, 0.1), (swell(note("bow", 57, 2.0, 0.4), 0.4, 1.0), -9, 0.1 + 2 * six), (fall(note("bell", 74, 2.0, 0.6), 2), -8, 0.10 + 5 * six))
    save("wax", room(a, "chapel", 1.3, 3400, -13), -17)


def revolver():
    """Six heavy shots, and everything in between that clicks. All of it is one piece of iron with a spring in it."""
    six = 60 / 140 / 4
    click = lambda k=1.0, name="metal_05.ogg": fall(band(pitch(rec(name, 0, 0.3), k), 900, 11000), 45)
    tock = lambda name, k=1.0: fall(band(pitch(rec(name, 0, 0.4), k), 180, 4200), 28)
    # One round instead of a cloud of them: harder at the front, more iron in it, and it hangs in the street for longer.
    for i, (gun, k) in enumerate([("M_21P.wav", 0.90), ("U_14P.wav", 0.86), ("W_24P.wav", 0.94)]):
        real = pitch(rec(gun, 0, 1.5), k)
        snap = fall(band(real, 1500), 30)
        body = fall(grit(band(real, 70, 6000), 3.6), 7.5, 0.03)
        iron = fall(band(pitch(rec("metal_0%d.ogg" % (3 + i), 0, 0.5), 0.8), 500, 5200), 16)
        a = mix((snap, 2, 0), (body, 0, 0.001), (tone(0.50, 170, 44, 30, 8.5), 1, 0), (fall(band(noise("six%d" % i, 0.16), 120, 900), 30), -3, 0), (iron, -13, 0.012))
        save("heavy_%d" % (i + 1), room(grit(a, 1.7), gun, 1.25, 2900, -14, 0.02), -7.5)
    # The hammer goes back in two steps, and the cylinder goes on by one.
    for i in range(2):
        a = mix((click(0.9 + 0.08 * i), -3, 0), (tock("switch_01.ogg", 0.8), -5, 0.004), (click(1.25 + 0.1 * i), 0, 0.055), (tock("switch_02.ogg", 0.7), -3, 0.058))
        save("cock_%d" % (i + 1), a, -25)
    # Pulled back slowly for half a second: the spring gets tighter, three teeth go by, and then it's all the way there.
    n = int(0.5 * R)
    t = np.arange(n) / R
    creak = band(pitch(rec("bfh1_wood_breaking_02.ogg", 0, 0.6), 1.9), 700, 5200)[:n]
    creak = creak * (0.25 + 0.75 * t[: len(creak)] / 0.5)
    tight = np.sin(TAU * np.cumsum(150 + 190 * (t / 0.5) ** 2) / R) * (t / 0.5) ** 2 * (0.7 + 0.3 * np.sin(TAU * 31 * t))
    teeth = [(click(0.75 + 0.14 * j), -9 + 1.5 * j, at) for j, at in enumerate((0.03, 0.19, 0.32))]
    a = mix((creak, -7, 0), (tight, -15, 0), *teeth, (click(1.35), 1, 0.455), (tock("switch_02.ogg", 0.62), 0, 0.458))
    save("pull", a, -21)
    # It falls open, and what was shot falls out.
    a = mix((click(0.7, "metal_08.ogg"), 0, 0), (tock("switch_01.ogg", 0.6), -2, 0.01), *[(fall(band(pitch(rec("metal_1%d.ogg" % (j % 3), 0, 0.4), 1.5 + 0.13 * j), 1800), 17), -15 - j, 0.12 + 0.05 * j + 0.015 * (j % 2)) for j in range(4)])
    save("opened", a, -21)
    # One shell goes in: brass on iron, and the first note of the band under it.
    for i in range(2):
        a = mix((tock("First Shell.mp3", 1.35), -2, 0), (click(1.1 + 0.12 * i), -4, 0.035), (tone(0.10, 587, 523, 26, 9), -17, 0.03))
        save("chamber_%d" % (i + 1), a, -20)
    # Shut with one turn of the wrist.
    a = mix((fall(rec("swosh-14.flac"), 14), -13, 0), (click(0.62, "metal_08.ogg"), 0, 0.05), (tock("switch_02.ogg", 0.5), 1, 0.052), (tone(0.12, 160, 80, 28, 24), -7, 0.05), *[(click(1.5), -15 - 2 * j, 0.09 + 0.022 * j) for j in range(4)])
    save("shut", a, -19)
    # It hits a wall and goes on to somebody else.
    for i in range(2):
        t = np.arange(int(0.55 * R)) / R
        f = (2650 - 300 * i) * np.exp(-t * 1.9) + 380
        whine = np.sin(TAU * np.cumsum(f * (1 + 0.012 * np.sin(TAU * 38 * t))) / R) * np.exp(-t * 6.5) * np.minimum(t / 0.004, 1)
        a = mix((click(0.9, "metal_03.ogg"), 0, 0), (fall(band(noise("chip%d" % i, 0.1), 900, 7000), 40), -3, 0), (whine, -5, 0.004))
        save("bounced_%d" % (i + 1), room(a, "roofs", 0.7, 4200, -14), -16)
    # The same shot again, from where you were, as if through a wall.
    real = pitch(rec("M_21P.wav", 0, 1.2), 0.82)
    a = mix((fall(band(real, 90, 1500), 8), 0, 0), (tone(0.4, 120, 48, 20, 9), -2, 0), (swell(band(noise("ghost", 0.5), 300, 1400), 0.12, 0.3), -14, 0))
    save("echoed", room(a, "dark", 1.8, 1600, -7, 0.03), -14)
    # Somebody is next. One note higher for each.
    save("marked", mix((click(1.2), -4, 0), (fall(note("bone", 62, 0.6), 9), 0, 0.002), (fall(note("glass", 74, 0.9), 6), -9, 0.002)), -17)
    # Air in, and everything else steps back. Air out, and it's all there again.
    a = mix((swell(band(noise("in", 0.62), 500, 3800), 0.40, 0.14), 0, 0), (swell(band(noise("in2", 0.62), 180, 700), 0.36, 0.2), -6, 0), (fall(tom(18), 7), -3, 0.44), (fall(tom(18), 9), -9, 0.62))
    save("inhale", a, -21)
    a = mix((swell(band(noise("out", 0.55), 350, 2400), 0.05, 0.42), 0, 0), (swell(band(noise("out2", 0.5), 150, 600), 0.04, 0.4), -5, 0))
    save("exhale", a, -23)
    # Once around your finger.
    a = mix((swell(band(noise("spin", 0.17), 500, 4200), 0.06, 0.10), 0, 0), (click(1.6), -9, 0.05))
    save("twirl", a, -25)
    # A shot that can't get any harder: cold, high and very small.
    save("ready", mix((click(1.3), 0, 0), (tock("switch_02.ogg", 0.6), -2, 0.002), (fall(note("glass", 81, 1.0), 6), -6, 0.01), (fall(note("chime", 74, 1.0), 5), -10, 0.01)), -19)
    # Five without a miss, and the hand goes down on the table.
    a = mix((tock("wood_03.ogg", 0.9), 0, 0), (brass((50, 57, 62, 65), 0.20, 0.8), -5, 0.0), (run_up("bone", (74, 77, 81, 86), six / 2, 7), -6, six / 2), (fall(note("bell", 74, 1.6, 0.6), 3), -9, 2 * six))
    save("aces", room(a, "chapel", 0.8, 3800, -15), -14)


def worn():
    """What parts add to a shot or a hit, and the two iron fists."""
    anvil = lambda i, k=1.0, lo=300, hi=6000: band(pitch(of("vcsl/Idiophones/Struck Idiophones/Anvil/Anvil_Hit%d_v2_rr1_Mid.wav" % (1 + i % 2), 0, 0.9), k), lo, hi)
    click = lambda k=1.0, name="metal_05.ogg": fall(band(pitch(rec(name, 0, 0.3), k), 900, 11000), 45)
    # Both Barrels: two slugs, and you hear that they are two.
    for i, (one, two) in enumerate((("N_26P.wav", "M_21P.wav"), ("K_17P.wav", "W_24P.wav"))):
        slug = lambda gun, k: mix((fall(grit(band(pitch(rec(gun, 0, 1.4), k), 55, 5200), 3.4), 9.0, 0.02), 0, 0), (fall(band(pitch(rec(gun, 0, 0.3), k), 1500), 34), 3, 0), (tone(0.55, 118, 36, 24, 7), 2, 0))
        a = mix((slug(one, 0.80), 0, 0), (slug(two, 0.90), 1, 0.055), (anvil(i, 0.6, 200, 1800) * 0.5, -14, 0.03))
        save("slugs_%d" % (i + 1), room(grit(a, 1.6), one, 1.1, 2300, -15), -7.5)
    # A fist goes past your ear: cloth, air, and the plates that rattle.
    for i, s in enumerate(["swosh-22.flac", "swosh-26.flac", "swosh-20.flac"]):
        a = mix((pitch(rec(s), 0.92 + 0.05 * i), 0, 0), (swell(band(noise("fist%d" % i, 0.13), 350, 2600), 0.045, 0.085), -8, 0), (fall(band(pitch(rec("metal_1%d.ogg" % i, 0, 0.25), 0.9), 700, 5000), 26), -17, 0.015), (fall(rec("rustle1%d.flac" % (4 + i)), 14), -13, 0))
        save("fist_%d" % (i + 1), a, -21)
    # And lands: iron, bone, and a drum behind it.
    thuds = ["bfh1_hit_06.ogg", "slam_06.ogg", "bfh1_hit_08.ogg"]
    for i in range(3):
        a = mix((fall(rec(thuds[i]), 13), 1, 0), (tone(0.30, 185 - 9 * i, 46, 26, 11), 2, 0), (fall(anvil(i, 0.72 + 0.05 * i, 260, 3400), 17), -7, 0.0), (fall(tom([18, 15, 18][i]), 9), -5, 0.003),
                (fall(band(rec(["R_30P.wav", "E_18P.wav", "T_17P.wav"][i], 0, 0.2), 1400), 60), -7, 0), (fall(pitch(rec("squish_0%d.mp3" % (2 + 2 * i)), 0.8), 14), -8, 0.006))
        save("punch_%d" % (i + 1), room(grit(a, 1.9), "punch%d" % i, 0.35, 2400, -19), -11)
    # Both hands on somebody's head: two irons a moment apart, the ground under them, and what falls down again.
    for i in range(2):
        deep = pitch(rec(["slam_04.ogg", "slam_06.ogg"][i]), 0.78)
        a = mix((fall(deep, 7), 2, 0), (tone(0.62, 128 - 8 * i, 31, 15, 6), 4, 0), (fall(anvil(i, 0.52, 180, 3000), 9), -4, 0), (fall(anvil(i + 1, 0.60, 200, 3200), 11), -7, 0.018),
                (fall(tom(15), 5), -3, 0.004), (fall(band(rec(["R_30P.wav", "K_17P.wav"][i], 0, 0.3), 900), 40), -5, 0), (fall(band(noise("rubble%d" % i, 0.7), 300, 2600), 7) , -21, 0.05))
        save("smash_%d" % (i + 1), room(grit(a, 1.9), "smash%d" % i, 0.7, 2300, -16), -7.5)
    # Lift: from below, and it goes up.
    t = np.arange(int(0.34 * R)) / R
    rise = np.sin(TAU * np.cumsum(70 + 240 * (t / 0.34) ** 1.6) / R) * np.sin(np.pi * np.minimum(t / 0.34, 1)) ** 0.8
    w = rec("swosh-38.flac")
    w = w[max(0, np.abs(w).argmax() - int(0.13 * R)):][:int(0.45 * R)]
    save("lift", mix((pitch(w, 0.86), 0, 0), (rise, -8, 0.0), (fall(band(rec("metal_11.ogg", 0, 0.3), 700, 5000), 18), -16, 0.02)), -18)
    for i in range(2):
        up = np.sin(TAU * np.cumsum(95 + 330 * np.minimum(t / 0.30, 1) ** 0.7) / R) * np.exp(-t * 7)
        a = mix((fall(rec(["slam_04.ogg", "slam_06.ogg"][i]), 12), 0, 0), (up, 1, 0), (fall(anvil(i, 0.85, 300, 4200), 13), -7, 0), (fall(tom(15), 7), -4, 0), (pitch(rec("swosh-1%d.flac" % (i + 2)), 0.9), -8, 0.03))
        save("lifted_%d" % (i + 1), room(grit(a, 1.7), "lifted%d" % i, 0.4, 2800, -18), -11.5)
    # Spur: a wheel that somebody kicked. The teeth come slower and slower.
    a, at, gap = [], 0.0, 0.021
    for j in range(26):
        a.append((click(1.55 - 0.012 * j, "metal_08.ogg"), -3 - 0.55 * j, at))
        a.append((fall(note("glass", 98, 0.2), 40), -24 - 0.5 * j, at))
        at, gap = at + gap, gap * 1.075
    save("spur_spin", mix(*a), -20)
    # The last shell of nine: the hammer, and something far away that has been waiting for it.
    a = mix((click(0.62), -2, 0), (click(0.95, "metal_08.ogg"), -3, 0.07), (swell(note("bow", 38, 1.1, 0.5), 0.5, 0.5), -8, 0.0), (fall(note("chime", 62, 1.2), 4), -11, 0.07))
    save("ninth_ready", room(a, "chapel", 0.9, 3000, -14), -21)
    a = mix((fall(note("bell", 50, 2.2, 0.6), 1.9), 0, 0), (fall(note("bell", 62, 1.6, 0.6), 3), -5, 0.004), (brass((38, 50, 57), 0.22, 1.3), -3, 0.0), (tone(0.9, 74, 34, 6, 4.5), 1, 0), (fall(crash(1.2), 4), -15, 0))
    save("ninth_shot", room(grit(a, 1.4), "chapel", 1.4, 3200, -12), -12)
    # Long Nose: the rim of a glass, for somebody far away.
    save("nose_ring", room(mix((fall(note("glass", 81, 1.4), 3.2), 0, 0), (swell(note("chime", 81, 1.2), 0.02, 1.0), -7, 0.0), (fall(note("glass", 88, 0.9), 5), -15, 0.03)), "far", 1.2, 5200, -9, 0.04), -20)
    # Bell Cord: one little bell, in tune, and the dull one when you miss.
    save("bell_row", room(mix((fall(agogo("High", 1174.7), 8), -4, 0), (fall(note("chime", 74, 0.9), 5), 0, 0.0), (fall(note("glass", 86, 0.7), 8), -11, 0.002)), "gate", 0.6, 5200, -17), -18)
    a = mix((fall(anvil(0, 0.42, 120, 900), 18), 0, 0), (fall(band(pitch(rec("wood_03.ogg", 0, 0.3), 0.7), 90, 1100), 22), -2, 0.005), (tone(0.30, 208, 185, 8, 14), -8, 0))
    save("bell_lost", a, -21)
    # Brass Horn: whoever is in there plays one short, rude note with every shot.
    for i, keys in enumerate(((38, 45, 50), (38, 44, 50), (36, 45, 50))):
        n = brass(keys, 0.20, 1.5)
        a = mix((fall(n, 5), 0, 0), (fall(note("tuba", 26 + 12, 0.30, 0.05), 6), -2, 0), (tone(0.35, 92, 62, 9, 9), -4, 0), (fall(band(noise("spit%d" % i, 0.09), 700, 5200), 30), -12, 0))
        save("horn_shot_%d" % (i + 1), room(grit(a, 2.0), "horn%d" % i, 0.7, 3400, -16), -12)


# ---------- without an end ----------

def nights():
    """What bosses do, and the floats and the ash."""
    # Three judges put down their paddles, and the band is not amused.
    a = mix(*((fall(rec("bfh1_wood_hit_0%d.ogg" % (i + 1)), 20), -1, at) for i, at in enumerate((0.0, 0.10, 0.21))), (brass((41, 47), 0.26, 1.2), -3, 0.10), (brass((40, 46), 0.5, 1.2), -2, 0.38), (fall(tom(18), 6), -5, 0.38))
    save("nought", room(band(a, 60, 3600), "nought", 0.9, 2600, -14), -14)
    # Wood that carries more than it can.
    a = mix((swell(pitch(rec("wooden_01.ogg"), 0.42), 0.15, 0.3), 0, 0), (swell(pitch(rec("wooden_01.ogg"), 0.55), 0.1, 0.2), -3, 0.42), (fall(rec("bfh1_wood_hit_03.ogg"), 18), -6, 0.55), (fall(rec("bfh1_wood_hit_01.ogg"), 18), -4, 0.80))
    save("creak", room(grit(a, 1.4), "creak", 0.7, 2600, -15), -14)
    parts = [(fall(rec(n), k), db, at) for n, k, db, at in (("bfh1_wood_hit_01.ogg", 12, 0, 0.0), ("bfh1_wood_hit_02.ogg", 12, -2, 0.07), ("bfh1_wood_hit_03.ogg", 12, -1, 0.16), ("wooded_box_open.ogg", 7, -5, 0.12), ("bfh1_wood_hit_02.ogg", 14, -6, 0.34), ("bfh1_wood_hit_01.ogg", 14, -9, 0.52))]
    a = mix(*parts, (rec("stomp_01.ogg"), 1, 0.02), (tone(1.2, 84, 28, 6, 4), 2, 0.0), (fall(rec("bfh1_rock_falling_02.ogg", 0, 1.4), 3), -6, 0.08), (fall(rec("bfh1_rock_falling_05.ogg", 0, 1.2), 3), -8, 0.4), (fall(rec("NenadSimic - Muffled Distant Explosion.wav", 0, 1.6), 3), -4, 0))
    save("collapse", room(grit(a, 1.6), "collapse", 1.3, 2400, -14), -10.5)
    # Water: it comes up through the drains, and runs off again.
    def wash(name, n, up):
        t = np.arange(int(n * R)) / R
        k = t / n if up else 1 - t / n
        low, high = band(noise(name, n), 120, 700), band(noise(name + "b", n), 900, 5200)
        bubbles = 0.6 + 0.4 * np.sin(TAU * np.cumsum(7 + 9 * k + 3 * np.sin(t * 5)) / R)
        return low * (0.35 + 0.65 * k) * bubbles + high * k ** 2 * 0.5
    save("rising", room(mix((swell(wash("rise", 2.0, True), 0.3, 0.5), 0, 0), (swell(tone(1.8, 48, 96, 0.6, 1), 0.4, 0.5), -6, 0.1), (fall(note("bell", 38, 2.0, 0.6), 1.6), -9, 0.0)), "rising", 0.9, 3000, -15), -14)
    save("drains", room(mix((swell(wash("drain", 1.5, False), 0.05, 0.6), 0, 0), (swell(tone(1.2, 110, 45, 1, 1), 0.1, 0.5), -8, 0)), "drains", 0.8, 3000, -16), -17)
    for i in range(3):
        a = mix((fall(band(noise("splash%d" % i, 0.5), 250, 5200), 10 + i * 2), 0, 0), (fall(rec("squish_0%d.mp3" % (i + 2)), 12), -4, 0), (tone(0.22, 210 - i * 25, 90, 16, 14), -5, 0.01))
        save("splash_%d" % (i + 1), room(a, "splash%d" % i, 0.4, 3600, -18), -20)
    # The big ball of wax goes back where it came from, and the lid flies off.
    a = mix((fall(rec("bfh1_wood_hit_02.ogg"), 12), 0, 0), (fall(tom(18), 5), 0, 0), (fall(band(noise("lid", 0.7), 300, 6000), 6), -5, 0.02), (run_up("bone", (62, 69, 74, 81), 0.05, 9), -6, 0.03), (fall(note("chime", 74, 1.2), 3), -10, 0.18), (fall(rec("squish_03.mp3"), 9), -5, 0.02))
    save("back", room(grit(a, 1.3), "back", 0.8, 4200, -15), -13)
    # The last drum breaks: a skin tears, somebody gasps, and then you hear how large the street is.
    a = mix((fall(tom(18), 2.2), 1, 0), (kick(), 0, 0), (pitch(rec("rustle07.flac", 0.9, 0.7), 0.55), -3, 0.02), (fall(rec("bfh1_wood_hit_01.ogg"), 10), -4, 0.03), (tone(2.4, 58, 29, 1.6, 1.4), 0, 0), (swell(rec("qubodup-GhostMoan02.wav", 0, 1.8), 0.5, 1.0), -15, 0.5))
    save("silence", room(a, "silence", 3.2, 2000, -8), -11.5)
    # His staff on the boards.
    a = mix((fall(rec("bfh1_wood_hit_03.ogg"), 9), 0, 0), (rec("stomp_01.ogg"), 1, 0), (fall(tom(18), 3), 0, 0), (tone(1.0, 98, 26, 7, 4), 3, 0), (fall(rec("bfh1_rock_falling_05.ogg", 0, 1.0), 4), -7, 0.05), (fall(rec("bfh1_metal_hit_03.ogg"), 9), -9, 0))
    save("quake", room(grit(a, 1.7), "quake", 1.0, 2200, -14), -10.5)
    # A cork, and everything that was behind it.
    a = mix((fall(tone(0.12, 340, 900, 14, 20), 16), 1, 0), (fall(rec("wood_02.ogg"), 26), -2, 0), (swell(wash("cork", 0.9, True), 0.05, 0.4), -5, 0.06), (run_up("tines", (62, 65, 69, 74, 77), 0.07, 5), -2, 0.12), (fall(note("chime", 74, 1.4), 2.5), -9, 0.45))
    save("cork", room(a, "cork", 0.8, 4200, -15), -15)
    # A float gets going, and stops where the rails do.
    a = mix((swell(pitch(rec("wooden_01.ogg"), 0.6), 0.03, 0.3), 0, 0), (fall(rec("bfh1_wood_hit_01.ogg"), 14), -2, 0), (swell(band(noise("wheels", 1.1), 60, 420), 0.15, 0.7), -2, 0.05))
    save("shoved", room(a, "shoved", 0.6, 2600, -17), -17)
    a = mix((fall(rec("bfh1_wood_hit_02.ogg"), 9), 0, 0), (fall(rec("slam_04.ogg"), 9), -1, 0), (tone(0.5, 88, 34, 9, 7), 1, 0), (fall(rec("bfh1_metal_hit_03.ogg"), 9), -8, 0.01))
    save("buffer", room(grit(a, 1.4), "buffer", 0.7, 2400, -16), -14)
    # Not dead yet.
    v = pitch(rec("monster_17.ogg"), 0.5)
    a = mix((swell(grit(v, 2.0), 0.25, 0.3), 0, 0), (brass((38, 44, 50), 0.9, 1.3), -3, 0.35), (fall(tom(18), 3), -1, 0.35), (kick(), 0, 0.35), (tone(1.2, 40, 80, 2, 2), -4, 0))
    save("got_up", room(a, "got up", 1.2, 2400, -14), -13)
    # Somebody big is in here: three steps, and a tuba that has seen them.
    a = mix(*((rec("stomp_01.ogg"), db, at) for db, at in ((-7, 0.0), (-3, 0.42), (1, 0.84))), *((tone(0.4, 80, 34, 10, 8), db, at) for db, at in ((-6, 0.0), (-3, 0.42), (0, 0.84))), (brass((38, 45), 0.5, 1.2), -4, 0.86), (brass((37, 44, 49), 0.9, 1.4), -4, 1.30), (fall(tom(18), 4), -5, 0.84))
    save("small", room(a, "small", 1.1, 2400, -14), -13)
    # And somebody big who only takes a walk, with a tune of his own.
    beat = 0.36
    a = mix(*((brass((n,), 0.16, 0.7), -2, i * beat) for i, n in enumerate((38, 45, 38, 45, 36, 43, 38))), *((fall(note("tines", n, 0.8), 5), -7, i * beat) for i, n in ((0, 62), (1, 65), (1.5, 64), (2, 62), (3, 69), (4, 67), (5, 64), (6, 62))), *((fall(rec("wood_02.ogg"), 26), -10, (i + 0.5) * beat) for i in range(6)))
    save("stroll", room(band(a, 70, 3000), "stroll", 1.5, 2400, -11), -18)
    # The same tune, large, for the moment everything stands still for him: your head turns, two bars of a waltz with a
    # low bell on each picture, your head turns back and the band falls in again. The times are the ones in passing.rs.
    b = 0.4
    turn_ = lambda at: (swell(pitch(rec("swosh-38.flac"), 0.8), 0.16, 0.12), -4, at)
    oom = lambda n, at: (brass((n, n + 12), 0.30, 1.3), 1, at)
    pah = lambda keys, at: (brass(keys, 0.13, 0.7), -5, at)
    hit = lambda at: [(kick(), 0, at), (fall(tom(18), 4), -2, at)]
    lead = [(1, 74), (2, 72), (2.5, 70), (3, 69), (4, 73), (5, 76), (6, 69)]
    a = mix(turn_(0.0), *hit(b), oom(38, b), pah((62, 65, 69), 2 * b), pah((62, 65, 69), 3 * b), (fall(note("bell", 62, 2.0), 1.6), -5, b),
            *hit(4 * b), oom(33, 4 * b), pah((61, 64, 69), 5 * b), pah((61, 64, 67), 6 * b), (fall(note("bell", 57, 2.0), 1.6), -4, 4 * b),
            *((fall(note("tines", n, 0.9), 4), -4, i * b) for i, n in lead), *((fall(note("bone", n + 12, 0.7), 6), -10, i * b) for i, n in lead),
            turn_(6.9 * b), (run_up("bone", (69, 73, 76, 81), 0.05, 8), -9, 7.4 * b), *hit(8 * b))
    save("passing", room(band(grit(a, 1.2), 45, 5200), "passing", 1.4, 2800, -13), -13)
    # Papier-mache on cobblestones, and everything it had on it.
    a = mix((rec("stomp_01.ogg"), 1, 0), (tone(1.1, 90, 28, 6, 4), 2, 0), (pitch(rec("rustle07.flac", 0.9, 0.7), 0.6), -1, 0.0), (fall(rec("bfh1_wood_hit_02.ogg"), 10), -2, 0.04), (fall(rec("bfh1_wood_hit_01.ogg"), 12), -4, 0.22), (brass((50, 57, 62, 66), 0.35, 1.3), -4, 0.30), (run_up("bone", (74, 78, 81, 86), 0.08, 6), -7, 0.34), (fall(note("chime", 74, 1.4), 2.5), -10, 0.62))
    save("small_down", room(grit(a, 1.3), "small down", 1.2, 3400, -14), -12)
    # An iron ball on a chain: it leaves the ground, it meets somebody, and a floor that didn't hold.
    links = [(fall(pitch(rec("bfh1_metal_hit_03.ogg"), 1.3 + (i % 3) * 0.22), 26), -13 + i * 0.4, i * 0.040) for i in range(8)]
    a = mix((swell(band(noise("heave", 0.55), 70, 700), 0.24, 0.22), 1, 0), (tone(0.5, 60, 96, 5, 3), -5, 0.02), *links)
    save("heave", room(band(a, 45, 4200), "heave", 0.6, 2600, -17), -15)
    a = mix((fall(pitch(rec("bfh1_metal_hit_03.ogg"), 0.5), 9), 0, 0), (rec("stomp_01.ogg"), 0, 0), (tone(0.4, 110, 40, 12, 9), 1, 0), (fall(band(of("vcsl/Idiophones/Struck Idiophones/Anvil/Anvil_Hit1_v1_rr1_Mid.wav", 0, 0.8), 250, 2600), 7), -9, 0.003))
    save("clang", room(grit(a, 1.4), "clang", 0.6, 2800, -16), -13)
    a = mix((fall(rec("bfh1_wood_hit_02.ogg"), 9), 1, 0), (fall(rec("bfh1_wood_hit_01.ogg"), 9), 0, 0.03), (fall(rec("wooded_box_open.ogg"), 7), -3, 0.05), (rec("stomp_01.ogg"), 1, 0), (tone(0.8, 90, 30, 8, 5), 1, 0), (fall(rec("bfh1_wood_hit_03.ogg"), 12), -5, 0.22), (fall(rec("bfh1_wood_hit_01.ogg"), 14), -8, 0.36), (fall(rec("bfh1_rock_falling_05.ogg", 0, 1.0), 4), -9, 0.10))
    save("through", room(grit(a, 1.5), "through", 0.9, 2600, -15), -11.5)
    # Somebody else puts your mask on.
    b = note("bell", 51, 2.0, 0.6)
    a = mix((swell(pitch(rec("rustle07.flac", 0.9, 0.7), 1.1)[::-1], 0.3, 0.05), -2, 0), (fall(rec("wooden_01.ogg"), 8), -3, 0.35), (fall(b, 1.8), -5, 0.38), (swell(rec("qubodup-GhostMoan03.wav", 0, 1.8), 0.5, 0.8), -9, 0.3))
    save("borrowed", room(a, "borrowed", 1.1, 2400, -14), -16)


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

    # And the night around you.
    c = rec("crickets_1.mp3", 0, None, False)
    c = np.concatenate([c[:R // 2] * np.linspace(0, 1, R // 2) + c[len(c) - R // 2:] * np.linspace(1, 0, R // 2), c[R // 2:len(c) - R // 2]])
    m = len(c)
    air = [band(noise("night%d" % s, m / R + 1.1), 60, 420)[:m + R] for s in range(2)]
    fade = np.linspace(0, 1, R)
    air = [np.concatenate([x[:R] * fade + x[m:m + R] * (1 - fade), x[R:m]]) for x in air]
    level("night", np.stack([c * 0.25 + x * 0.5 for x in air]), -30)


def level(name, a, db):
    """Exactly as long as it should be, with nothing faded at the ends."""
    if wanted(name):
        ogg(name, a * 10 ** ((db - loud(a)) / 20), 3, True)


if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    for part in (weapons, reel, bodies, crashes, moving, others, run, paper, carried, burning, revolver, worn, nights, loops):
        part()
    print("from:", *sorted(USED))
