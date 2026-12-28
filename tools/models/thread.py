"""What is embroidered for every stitch: a picture in thread, sewn onto linen. Only shapes are drawn here. The threads
that fill them, how they shine, and the outline around them are worked out below.

    python tools/models/thread.py [NAME...] [--look FILE]     (needs scipy)

Writes data/art/real/sewn_NAME.png.
"""
import math, os, sys
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../data/art/real")
S, K = 380, 3          # pixels in the finished picture, and how much finer it's worked out
N = S * K
TAU = math.tau
RED, GOLD, TEAL, INK, CREAM, WINE, BLUE, GREEN, ROSE, GREY = "#b3322a", "#d99a2e", "#3a8580", "#231a26", "#efe2bf", "#6d1a2c", "#36538a", "#6b7f3a", "#d07f80", "#8a8794"


def rgb(h):
    return np.array([int(h[i:i + 2], 16) for i in (1, 3, 5)]) / 255
def pt(a, r, c=(0, 0)):
    return (c[0] + math.cos(a) * r, c[1] + math.sin(a) * r)
def bez(*p, n=26):
    """A smooth line through points."""
    p = [np.array(q, float) for q in p]
    p = [2 * p[0] - p[1], *p, 2 * p[-1] - p[-2]]
    out = []
    for i in range(1, len(p) - 2):
        a, b, c, d = p[i - 1:i + 3]
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(tuple(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3)))
    return out + [tuple(p[-2])]
def oval(c, rx, ry=None, turn=0, n=60):
    ry = rx if ry is None else ry; s, k = math.sin(turn), math.cos(turn)
    return [(c[0] + math.cos(a) * rx * k - math.sin(a) * ry * s, c[1] + math.cos(a) * rx * s + math.sin(a) * ry * k) for a in np.linspace(0, TAU, n, endpoint=False)]
def star(c, r, q, n, turn=0):
    return [pt(turn + i * math.pi / n, r if i % 2 == 0 else q, c) for i in range(2 * n)]
def at(points, c=(0, 0), size=1.0, turn=0.0):
    s, k = math.sin(turn), math.cos(turn)
    return [(c[0] + (x * k - y * s) * size, c[1] + (x * s + y * k) * size) for x, y in points]
def ribbon(points, wide):
    """A line with a width, which can change."""
    p = np.array(points, float); d = np.gradient(p, axis=0); d /= np.maximum(np.linalg.norm(d, axis=1, keepdims=True), 1e-9)
    w = (np.interp(np.linspace(0, 1, len(p)), np.linspace(0, 1, len(wide)), wide) if np.ndim(wide) else np.full(len(p), wide))[:, None] / 2
    n = np.stack([-d[:, 1], d[:, 0]], 1)
    return [tuple(q) for q in np.concatenate([p + n * w, (p - n * w)[::-1]])]

# Every picture is a list of (shape, colour, angle of the threads in degrees). Everything fits in a circle of 1, y goes down.
TOOTH = [(-.62, -.55), (-.30, -.78), (0, -.62), (.30, -.78), (.62, -.55), (.66, -.10), (.46, .25), (.40, .80), (.20, .86), (.08, .25), (-.08, .25), (-.20, .86), (-.40, .80), (-.46, .25), (-.66, -.10)]
def tooth(c, size, turn=0, col=GOLD):
    return [(at(bez(*TOOTH, TOOTH[0], n=8), c, size, turn), col, 70 + math.degrees(turn))]
def shell(c, size, turn=0, col=RED):
    a = lambda p: at(p, c, size, turn); t = math.degrees(turn)
    return [(a([(-.34, -.85), (.34, -.85), (.36, .40), (-.36, .40)]), col, t), (a([(-.40, .40), (.40, .40), (.40, .72), (-.40, .72)]), GOLD, 90 + t), (a([(-.48, .72), (.48, .72), (.48, .86), (-.48, .86)]), GOLD, t), (a([(-.30, -.97), (.30, -.97), (.34, -.80), (-.34, -.80)]), WINE, 90 + t)]
def flame(c, size, cols=(RED, GOLD, CREAM)):
    p = [(0, .85), (-.52, .55), (-.55, .05), (-.25, -.25), (-.30, -.60), (.05, -1.0), (.16, -.50), (.40, -.30), (.58, .10), (.50, .58), (0, .85)]
    out = []
    for i, col in enumerate(cols):
        k = 1 - i * .32
        out.append((at(bez(*p, n=8), (c[0] + i * .02, c[1] + .85 * size * (1 - k) * .92), size * k), col, 78 + i * 14))
    return out
def heart(c, size, col=RED):
    p = [(0, .85), (-.55, .38), (-.88, -.10), (-.80, -.55), (-.42, -.72), (0, -.38), (.42, -.72), (.80, -.55), (.88, -.10), (.55, .38), (0, .85)]
    return [(at(bez(*p[:6], n=8) + bez(*p[5:], n=8), c, size), col, 35)]
def drop(c, size, turn=0, col=TEAL):
    return [(at(bez((0, -.9), (.30, -.10), (.50, .35), (.25, .78), (-.25, .78), (-.50, .35), (-.30, -.10), (0, -.9), n=8), c, size, turn), col, 100)]
def lines(ps, wide, col):
    return [(ribbon(bez(*p), wide), col, None) for p in ps]
def feather(c, size, turn, col=CREAM, rib=GOLD):
    a = lambda p: at(p, c, size, turn)
    left, right = bez((0, .75), (-.34, .35), (-.34, -.35), (0, -1), n=14), bez((0, -1), (.34, -.35), (.34, .35), (0, .75), n=14)
    t = math.degrees(turn)
    out = [(a(left + [(0, .75)]), col, t + 38), (a(right + [(0, -1)]), col, t - 38)]
    for y in (-.25, .28):
        out.append((a([(-.40, y + .16), (0, y + .02), (.40, y + .16), (.40, y + .02), (0, y - .10), (-.40, y + .02)]), RED, t))
    return out + [(a(ribbon(bez((0, 1.0), (.02, 0), (0, -.95)), [.09, .05, .02])), rib, None)]

PICTURES = {
    # The Buzzard
    "held_breath": lines([[(0, .02), (.05, .14), (-.03, .26), (0, .36)]], .035, INK) + [(oval((0, -.38), .40, .45), RED, 60), (oval((-.15, -.55), .08, .13, .4), CREAM, 40), ([(-.06, .02), (.06, .02), (0, .10)], WINE, 0), ([(-.24, .40), (.24, .40), (.24, .47), (-.24, .47)], GOLD, 90), ([(-.09, .47), (.09, .47), (.09, .78), (0, .98), (-.09, .78)], GREY, 90), ([(-.05, .34), (.05, .34), (.05, .40), (-.05, .40)], WINE, 0)],
    "updraft": lines([[(-.80, .60), (-.55, .32), (-.75, .12), (-.86, .30)], [(-.55, .88), (-.20, .55), (-.42, .20), (-.62, .34)], [(.80, .60), (.55, .32), (.75, .12), (.86, .30)], [(.55, .88), (.20, .55), (.42, .20), (.62, .34)]], [.03, .085, .03], TEAL) + feather((0, -.14), .74, .18),
    "high_flame": [(at(bez((.12, .28), (.50, -.10), (.98, -.40), (.92, .02), (.70, .26), (.40, .40), (.12, .45), n=8), (0, 0), 1), CREAM, 150), (at([(-x, y) for x, y in bez((.12, .28), (.50, -.10), (.98, -.40), (.92, .02), (.70, .26), (.40, .40), (.12, .45), n=8)]), CREAM, 30)] + lines([[(.22, .32), (.55, .08), (.86, -.22)], [(-.22, .32), (-.55, .08), (-.86, -.22)]], .035, GOLD) + flame((0, .02), .82),
    # A plumb line that falls out of a cloud.
    "long_drop": lines([[(0, -.60), (.01, -.20), (0, .10)]], .05, GOLD) + [(bez((-.78, -.52), (-.72, -.80), (-.42, -.78), (-.22, -.98), (.12, -.94), (.30, -.78), (.62, -.86), (.80, -.60), (.66, -.44), (0, -.40), (-.62, -.42), (-.78, -.52), n=8), BLUE, 0), (star((0, .74), .52, .20, 9, .2), GOLD, 45), ([(-.13, .00), (.13, .00), (.13, .14), (-.13, .14)], GOLD, 90), (bez((-.24, .12), (.24, .12), (.27, .36), (.02, .84), (-.02, .84), (-.27, .36), (-.24, .12), n=7), RED, 90)] + lines([[(-.55, -.24), (-.55, .16)], [(.55, -.24), (.55, .16)], [(-.32, -.26), (-.32, -.02)], [(.32, -.26), (.32, -.02)]], .05, TEAL),
    # The Lantern
    "wildfire": [(oval((0, .42), .96, .40), WINE, 0), (oval((0, .42), .60, .22), INK, 0)] + sum([flame((x, y), k) for x, y, k in ((-.02, -.12, .34), (-.46, -.02, .38), (.46, -.02, .38), (-.80, .20, .40), (.80, .20, .40), (-.40, .42, .46), (.42, .42, .46))], []),
    "kindling": [(ribbon([(-.82, .80), (.70, .34)], .24), "#7a4a2c", None), (ribbon([(.82, .80), (-.70, .34)], .24), "#8c5a34", None), (oval((-.82, .80), .13), CREAM, 40), (oval((.82, .80), .13), CREAM, 40), (oval((-.82, .80), .05), WINE, 0), (oval((.82, .80), .05), WINE, 0)] + flame((0, -.22), .78) + [(star((x, y), .09, .03, 4, .3), GOLD, 45) for x, y in ((-.66, -.40), (.70, -.52), (-.78, .06), (.74, .02))],
    "hot_hand": flame((0, -.28), .74, (RED, GOLD)) + [(ribbon(bez((-.22, .42), (-.52, .20), (-.70, -.06)), [.24, .22, .15]), CREAM, None)] + [(ribbon(bez((x * .7, .34), (x, .02), (x * 1.22, y)), [.21, .20, .15]), CREAM, None) for x, y in ((-.27, -.34), (-.08, -.48), (.13, -.44), (.33, -.26))] + [(bez((-.34, .26), (0, .16), (.36, .26), (.36, .62), (.20, .84), (-.20, .84), (-.38, .58), (-.34, .26), n=7), CREAM, 80), ([(-.30, .78), (.30, .78), (.34, 1.0), (-.34, 1.0)], TEAL, 0)] + heart((0, .50), .17),
    # The Strongman
    "long_arm": [(ribbon(bez((-.96, .84), (-.58, .72), (-.30, .34), (-.02, .06), (.26, -.18)), [.42, .40, .34, .28, .24]), RED, None)] + lines([[(-.80, .54), (-.62, .98)], [(-.52, .30), (-.24, .66)], [(-.24, .02), (.02, .32)]], .07, CREAM) + [(ribbon([(.16, -.24), (.36, .02)], .13), GOLD, None), (bez((.20, -.30), (.42, -.58), (.72, -.50), (.80, -.22), (.58, -.02), (.36, -.02), (.20, -.30), n=7), CREAM, 45)] + lines([[(.46, -.50), (.60, -.34)], [(.58, -.52), (.72, -.36)], [(.36, -.42), (.50, -.24)]], .035, INK) + [(star((.66, -.80), .16, .06, 5, .3), GOLD, 45)] + lines([[(.92, -.56), (.99, -.72)], [(.92, -.30), (1.0, -.26)], [(-.60, -.40), (-.10, -.66)], [(-.84, -.12), (-.42, -.36)]], .055, TEAL),
    "iron_grip": [(star((0, .74), .60, .30, 11, .1), GOLD, 45), (ribbon(bez((-.30, -.02), (-.44, -.42), (-.30, -.70), (.30, -.70), (.44, -.42), (.30, -.02)), .19), GREY, None), (oval((0, .30), .60, .54), INK, 60), (oval((0, .30), .34, .30), GREY, 20)] + [(ribbon([(x, -.90), (x + .01, -.52)], .20), CREAM, None) for x in (-.27, -.09, .09, .27)] + [(ribbon(bez((-.40, -.60), (-.30, -.42), (.02, -.44)), [.18, .18, .13]), CREAM, None)] + [(star((0, .30), .24, .10, 5, -TAU / 4), RED, 45)],
    "strong_feast": [(oval((0, .52), .94, .34), CREAM, 0), (oval((0, .50), .70, .22), BLUE, 0), (ribbon([(.26, -.10), (.72, -.62)], .15), CREAM, None), (oval((.70, -.72), .13), CREAM, 45), (oval((.83, -.60), .13), CREAM, 45), (bez((.36, -.24), (.40, .20), (.08, .54), (-.42, .54), (-.62, .22), (-.46, -.14), (-.10, -.38), (.20, -.36), (.36, -.24), n=8), "#a5562a", 45), (bez((-.40, .06), (-.24, -.12), (.02, -.20), (-.06, -.06), (-.26, .08), (-.40, .06), n=6), GOLD, 45)] + lines([[(-.50, -.42), (-.62, -.62), (-.48, -.76), (-.58, -.96)], [(-.14, -.56), (-.24, -.72), (-.10, -.84), (-.18, -.99)]], .06, RED),
    # The Eel
    "shed_skin": lines([[(-.62, -.62), (-.10, -.80), (.40, -.55), (.10, -.18), (-.45, .02), (-.30, .45), (.25, .42), (.66, .62)]], [.10, .20, .22, .20, .10], CREAM) + lines([[(-.50, -.36), (.02, -.50), (.52, -.28), (.22, .10), (-.32, .28), (-.10, .74), (.42, .70), (.80, .34)]], [.19, .22, .24, .22, .05], GREEN) + [(oval((-.56, -.34), .20, .15, .2), GREEN, 20), (oval((-.62, -.38), .045), GOLD, 0)] + lines([[(-.74, -.30), (-.90, -.26), (-.98, -.34)], [(-.90, -.26), (-.98, -.18)]], .03, RED),
    "slime": [(at(bez((-.92, .55), (-.60, .36), (-.20, .42), (.15, .30), (.55, .40), (.92, .52), (.70, .80), (.20, .78), (-.20, .88), (-.65, .78), (-.92, .55), n=10)), GREEN, 0)] + [(oval((-.40, .56), .16, .05), CREAM, 0)] + drop((-.42, -.05), .34, .3, GREEN) + drop((.08, -.42), .46, .15, GREEN) + drop((.56, -.02), .28, -.25, GREEN) + lines([[(-.95, -.40), (-.45, -.55)], [(-.80, -.72), (-.30, -.86)]], .055, GOLD),
    "long_belly": lines([[(-.96, .10), (-.74, -.24), (-.46, .02), (-.10, .40), (.22, .10), (.50, -.30), (.80, -.20)]], [.03, .20, .30, .32, .28, .22, .18], TEAL) + lines([[(-.50, .06), (-.10, .48), (.26, .16), (.52, -.22)]], [.03, .09, .10, .09, .03], CREAM) + [(oval((.80, -.20), .19, .14, .4), TEAL, 40), (oval((.84, -.24), .045), GOLD, 0)] + [(star((x, y), .10, .035, 4, .4), RED, 45) for x, y in ((-.60, .56), (.02, -.38), (.62, .48))],
    # The Fallen
    "shells_from_above": lines([[(-.42, -.95), (-.42, -.62)], [(-.22, -.90), (-.22, -.70)], [(.34, -.72), (.34, -.40)], [(.56, -.66), (.56, -.46)]], .05, GOLD) + shell((-.32, .02), .56, .16) + shell((.44, .28), .56, -.12, BLUE),
    "aftershock": [(ribbon(oval((0, .34), .92, .40) + [oval((0, .34), .92, .40)[0]], .07), BLUE, None), (ribbon(oval((0, .34), .62, .27) + [oval((0, .34), .62, .27)[0]], .07), TEAL, None), (star((0, .30), .36, .15, 8, .2), GOLD, 45), ([(-.13, -.92), (.13, -.92), (.13, -.25), (.30, -.25), (0, .28), (-.30, -.25), (-.13, -.25)], RED, 0)],
    "heavy_air": [(bez((-.90, -.30), (-.40, -.36), (-.42, -.42), (.62, -.42), (.62, -.10), (.28, .02), (.20, .28), n=5) + [(.46, .50), (.46, .66), (-.42, .66), (-.42, .50), (-.16, .28), (-.22, .02), (-.52, -.08), (-.90, -.30)], INK, 80), ([(-.38, -.50), (.60, -.50), (.60, -.38), (-.38, -.38)], GREY, 0)] + lines([[(-.55, -.92), (-.55, -.62)], [(0, -.96), (0, -.66)], [(.52, -.92), (.52, -.62)]], .055, GOLD) + lines([[(-.70, .84), (-.10, .80), (.70, .86)]], .05, RED),
    # The Toothless
    "gold_plate": [(bez((0, -.90), (.40, -.72), (.76, -.70), (.72, .10), (.40, .62), (0, .92), (-.40, .62), (-.72, .10), (-.76, -.70), (-.40, -.72), (0, -.90), n=8), BLUE, 90), (at(bez((0, -.90), (.40, -.72), (.76, -.70), (.72, .10), (.40, .62), (0, .92), (-.40, .62), (-.72, .10), (-.76, -.70), (-.40, -.72), (0, -.90), n=8), (0, 0), .80), RED, 0)] + tooth((0, -.04), .56),
    "interest": tooth((-.18, -.12), .70) + tooth((.58, .30), .36, .3) + tooth((.70, -.42), .22, -.2) + tooth((.20, .72), .24, .1) + [([(-.86, .52), (-.66, .52), (-.66, .32), (-.54, .32), (-.54, .52), (-.34, .52), (-.34, .64), (-.54, .64), (-.54, .84), (-.66, .84), (-.66, .64), (-.86, .64)], GREEN, 45)],
    "gold_fever": [(star((0, 0), 1.0, .72, 14), GOLD, 45)] + heart((0, .02), .70) + tooth((0, -.04), .36, 0, CREAM),
    # The Cheat
    "first_impression": [(bez((-.92, .04), (-.45, -.40), (.05, -.52), (.55, -.36), (.92, .04), n=10) + bez((.92, .04), (.50, .40), (0, .50), (-.50, .40), (-.92, .04), n=10), CREAM, 0), (oval((0, -.02), .38), TEAL, 90), (star((0, -.02), .33, .10, 4), GOLD, 45), (oval((0, -.02), .09), INK, 0)] + lines([[(-.62, -.42), (-.76, -.66)], [(-.24, -.58), (-.30, -.86)], [(.24, -.60), (.28, -.88)], [(.62, -.44), (.76, -.68)]], [.07, .03], INK),
    "double_or_nothing": [(at([(-.5, -.5), (.5, -.5), (.5, .5), (-.5, .5)], (-.34, .22), .84, -.30), RED, 60), (at([(-.5, -.5), (.5, -.5), (.5, .5), (-.5, .5)], (.42, -.28), .80, .35), CREAM, 20)] + [(at(oval((x, y), .10), (-.34, .22), .84, -.30), CREAM, 0) for x, y in ((-.27, -.27), (.27, .27), (0, 0), (.27, -.27), (-.27, .27))] + [(at(oval((x, y), .10), (.42, -.28), .80, .35), INK, 0) for x, y in ((-.27, -.27), (.27, .27), (0, 0), (.27, -.27), (-.27, .27))],
    "marked_cards": sum([[(at([(-.34, -1.42), (.34, -1.42), (.34, -.30), (-.34, -.30)], (0, .92), 1.0, t * .8), CREAM, 90 + math.degrees(t)), (at([(0, -1.28), (.20, -.98), (0, -.68), (-.20, -.98)] if i != 1 else heart((0, -.98), .25)[0][0], (0, .92), 1.0, t * .8), [INK, RED, RED][i], 45)] for i, t in ((0, -.60), (2, .60), (1, 0))], []) + lines([[(-.98, .30), (-.84, .50), (-.56, .10)]], .08, GREEN),
    # The Porcelain Bride
    "veil": [(bez((0, -.80), (.44, -.62), (.58, -.10), (.80, .84), n=10) + bez((.80, .84), (.40, .74), (0, .86), (-.40, .74), (-.80, .84), n=8) + bez((-.80, .84), (-.58, -.10), (-.44, -.62), (0, -.80), n=10), CREAM, 90)] + lines([[(-.22, -.60), (-.34, .10), (-.46, .76)], [(.22, -.60), (.34, .10), (.46, .76)], [(0, -.40), (0, .20), (0, .80)]], .025, GREY) + sum([[(oval(pt(a, .13, (x, y)), .09), c, 30 + math.degrees(a)) for a in np.arange(5) / 5 * TAU] + [(oval((x, y), .06), GOLD, 0)] for x, y, c in ((-.42, -.60, ROSE), (0, -.78, RED), (.42, -.60, ROSE))], []),
    "shatter": sum([[([pt(a - .20, .20), pt(a - .13, r), pt(a + .16, r * .80), pt(a + .20, .24)], c, math.degrees(a) + 20)] for a, r, c in zip(np.arange(9) / 9 * TAU + .2, (.95, .70, .98, .74, .90, .66, .96, .72, .88), (CREAM, BLUE, CREAM, ROSE, CREAM, BLUE, CREAM, ROSE, BLUE))], []) + [(star((0, 0), .27, .12, 7), RED, 45)],
    "till_death": [(ribbon(oval((-.30, .14), .46) + [oval((-.30, .14), .46)[0]], .15), GOLD, None), (ribbon(oval((.30, .14), .46) + [oval((.30, .14), .46)[0]], .15), GOLD, None), (ribbon([pt(a, .46, (-.30, .14)) for a in np.linspace(-.9, .1, 20)], .15), GOLD, None)] + [([(-.42, -.36), (-.18, -.36), (-.06, -.56), (-.30, -.84), (-.54, -.56)], CREAM, 60)] + drop((.62, .76), .26, 0, RED) + drop((.34, .90), .14, 0, RED),
    # The Butcher
    "overfull": [(ribbon(bez((.50, -.10), (.86, -.12), (.84, .36), (.44, .40)), .11), GOLD, None), ([(-.56, -.30), (.56, -.30), (.44, .78), (-.44, .78)], GOLD, 90), (bez((-.62, -.30), (-.40, -.62), (0, -.50), (.40, -.66), (.62, -.30), n=8) + bez((.62, -.30), (.60, .10), (.46, .16), (.40, -.10), (.18, -.08), (.12, .30), (-.02, .30), (-.06, -.06), (-.32, -.06), (-.36, .44), (-.52, .42), (-.62, -.30), n=6), RED, 90)] + heart((0, -.78), .20, RED),
    "clean_cut": [(at([(-.52, -.46), (.56, -.40), (.60, .22), (.50, .30), (-.52, .26)], (-.10, -.06), 1.05, -.42), GREY, 60), (at([(-.52, .14), (.58, .20), (.50, .30), (-.52, .26)], (-.10, -.06), 1.05, -.42), CREAM, 60), (at(oval((-.36, -.28), .08), (-.10, -.06), 1.05, -.42), INK, 0), (at([(.56, -.36), (1.10, -.32), (1.12, -.12), (.58, -.14)], (-.10, -.06), 1.05, -.42), WINE, 65)] + drop((-.44, .62), .22, 0, RED) + drop((-.16, .80), .16, 0, RED) + lines([[(-.90, .20), (-.70, .60)], [(-.98, .50), (-.86, .72)]], .05, GOLD),
    "meat_hook": lines([[(.10, -.62), (.12, -.10), (.34, .22), (.20, .66), (-.24, .72), (-.48, .34), (-.36, .14)]], [.17, .17, .16, .14, .11, .02], GREY) + [(ribbon(oval((.10, -.76), .16) + [oval((.10, -.76), .16)[0]], .08), GOLD, None)] + lines([[(-.90, -.42), (-.55, -.30)], [(-.96, -.10), (-.62, -.05)]], .06, RED) + [([(-.62, -.44), (-.34, -.24), (-.66, -.14)], RED, 0), ([(-.66, -.16), (-.40, .02), (-.70, .06)], RED, 0)] + drop((-.42, .84), .13, 0, RED),
    # The Beggar
    "full_pockets": shell((-.30, -.34), .50, -.18) + shell((.10, -.42), .50, .06, BLUE) + shell((.44, -.28), .46, .30) + [(bez((-.74, -.16), (0, -.02), (.74, -.16), (.70, .50), (.36, .86), (0, .92), (-.36, .86), (-.70, .50), (-.74, -.16), n=8), GREEN, 90), (bez((-.80, -.24), (0, -.10), (.80, -.24), (.78, .02), (0, .16), (-.78, .02), (-.80, -.24), n=6), GOLD, 0)] + lines([[(-.14, .38), (.14, .66)], [(.14, .38), (-.14, .66)]], .06, RED),
    "hang_time": lines([[(0, -1.0), (0, -.55)]], .06, INK) + [(ribbon(oval((0, -.50), .12) + [oval((0, -.50), .12)[0]], .06), GOLD, None), (oval((0, .16), .60), GOLD, 45), (oval((0, .16), .47), CREAM, 0)] + [(oval(pt(a, .38, (0, .16)), .035), INK, 0) for a in np.arange(12) / 12 * TAU] + lines([[(0, .16), (0, -.14)], [(0, .16), (.20, .28)]], .06, RED) + lines([[(-.88, .40), (-.80, .70)], [(.88, .40), (.80, .70)]], .05, TEAL),
    "last_shell": [(star((0, -.30), .70, .34, 11, .1), GOLD, 45), (star((0, -.30), .44, .20, 11, .3), RED, 45)] + shell((0, .34), .62, 0),
    # The Runaway
    "no_brakes": [(ribbon(bez((-.42, .72), (-.62, .20), (-.52, -.42), (0, -.74), (.52, -.42), (.62, .20), (.42, .72)), [.20, .24, .26, .28, .26, .24, .20]), GREY, None)] + [(oval(p, .045), INK, 0) for p in ((-.50, .42), (-.57, .08), (-.46, -.32), (.50, .42), (.57, .08), (.46, -.32))] + [(star((0, .18), .34, .13, 6, .2), RED, 45)] + lines([[(-.98, -.60), (-.70, -.74)], [(-.98, -.20), (-.80, -.26)], [(.98, -.60), (.70, -.74)], [(.98, -.20), (.80, -.26)]], .05, GOLD),
    "blur": [(at([(-.5, -.16), (.05, -.16), (.05, -.42), (.62, 0), (.05, .42), (.05, .16), (-.5, .16)], c, s), col, t) for c, s, col, t in (((-.42, -.36), .72, CREAM, 0), ((-.18, .30), .90, TEAL, 0), ((.26, -.12), 1.05, RED, 0))] + lines([[(-.98, .62), (-.55, .62)], [(-.90, .82), (-.30, .82)], [(-.98, -.04), (-.72, -.04)]], .055, GOLD),
    "wake": lines([[(-.96, .50), (-.40, .30), (.10, .42), (.70, .10)], [(-.92, .84), (-.30, .66), (.24, .74), (.86, .40)], [(-.96, .14), (-.50, -.06), (-.10, .04), (.46, -.26)]], [.02, .10, .03], BLUE) + tooth((.52, -.42), .42, .5) + tooth((-.10, -.26), .30, .35) + tooth((-.56, -.46), .22, .2) + tooth((-.88, -.22), .14, .1),

    # The Penitent
    "heavy_tread": [(bez((-.40, -.92), (.22, -.92), (.20, -.20), (.40, .06), (.84, .20), (.88, .46), (-.44, .46), (-.44, -.20), (-.40, -.92), n=8), WINE, 90), ([(-.46, -.94), (.28, -.94), (.28, -.70), (-.46, -.70)], CREAM, 0), ([(-.50, .42), (.92, .42), (.92, .60), (-.50, .60)], INK, 0)] + lines([[(.04, -.14), (.26, -.24)], [(.10, .02), (.34, -.08)], [(.22, .16), (.44, .04)]], .06, GOLD) + lines([[(-.10, .68), (-.22, .80), (-.12, .88), (-.26, .98)], [(.30, .68), (.42, .78), (.34, .86), (.46, .94)], [(-.50, .70), (-.74, .84)], [(.80, .70), (.92, .80)]], .055, RED),
    "procession": [p for x, y, s, col in ((-.60, .10, .72, WINE), (.60, .10, .72, WINE), (0, 0, 1.0, TEAL)) for p in [(at(bez((0, -.72), (.22, -.62), (.27, -.36), (.25, -.16), (.40, .20), (.46, .86), (-.46, .86), (-.40, .20), (-.25, -.16), (-.27, -.36), (-.22, -.62), (0, -.72), n=8), (x, y + .14), s), col, 90), (at(oval((0, -.38), .155, .20), (x, y + .14), s), INK, 0), (at([(-.06, .14), (.06, .14), (.06, .60), (-.06, .60)], (x, y + .14), s), CREAM, 90), (at(bez((-.24, .52), (0, .44), (.24, .52), (.20, .68), (0, .72), (-.20, .68), (-.24, .52), n=6), (x, y + .14), s), ROSE, 0)] + flame((x, y + .14 + .02 * s), .17 * s, (RED, GOLD))] + lines([[(-.98, .99), (.98, .99)]], .06, GOLD),
    "vigil": [(oval((0, -.38), .56), GOLD, 45), (oval((0, -.38), .42), CREAM, 0)] + flame((0, -.44), .40) + [([(-.17, -.02), (.17, -.02), (.17, .46), (-.17, .46)], CREAM, 90), (bez((-.17, -.02), (-.17, .20), (-.10, .24), (-.06, .04), (.02, .10), (.08, .02), (.17, -.02), n=6), GOLD, 90), (bez((-.62, .40), (0, .54), (.62, .40), (.50, .72), (0, .82), (-.50, .72), (-.62, .40), n=8), BLUE, 0), (ribbon(oval((.70, .54), .15) + [oval((.70, .54), .15)[0]], .07), BLUE, None)] + lines([[(-.30, .92), (.30, .92)]], .06, BLUE),
}


def draw(pic):
    yy, xx = np.mgrid[0:N, 0:N].astype(float)
    r = np.random.default_rng(3)
    mid, unit = N / 2, N * 0.415
    out, solid, high = np.zeros((N, N, 3)), np.zeros((N, N)), np.zeros((N, N))
    soft = ndimage.gaussian_filter(r.standard_normal((N, N)), 14); soft /= soft.std()
    for shape, col, angle in pic:
        p = [(mid + x * unit, mid + y * unit) for x, y in shape]
        im = Image.new("L", (N, N), 0); ImageDraw.Draw(im).polygon(p, fill=255)
        # Nobody sews a perfectly straight edge.
        m = np.asarray(im) > 0
        if not m.any(): continue
        deep = ndimage.distance_transform_edt(m)
        if angle is None:
            # Across a line, wherever it goes: the way to its nearest edge.
            g = ndimage.gaussian_filter(deep, 7); gy, gx = np.gradient(g)
            n = np.maximum(np.hypot(gx, gy), 1e-6)
            q = np.array(shape); half = len(q) // 2
            line = (q[:half] + q[::-1][:half]) / 2 * unit + mid
            from scipy.spatial import cKDTree
            near = cKDTree(line).query(np.stack([xx[m], yy[m]], 1))[1]
            long = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))])
            d = np.gradient(line, axis=0); d /= np.maximum(np.linalg.norm(d, axis=1, keepdims=True), 1e-9)
            u = np.zeros((N, N)); w = np.zeros((N, N))
            u[m] = long[near] + ((np.stack([xx[m], yy[m]], 1) - line[near]) * d[near]).sum(1)
            w[m] = ((np.stack([xx[m], yy[m]], 1) - line[near]) * np.stack([-d[near][:, 1], d[near][:, 0]], 1)).sum(1)
            u = u + w * 0.35
        else:
            a = math.radians(angle); u = -xx * math.sin(a) + yy * math.cos(a); w = xx * math.cos(a) + yy * math.sin(a)
        u = u + soft * 1.2
        # One thread after another, each its own shade. Long ones are held down in the middle.
        wide = 3.1 * K; k = np.floor(u / wide).astype(int); f = u / wide - k
        own = r.random(4096)[k % 4096]; other = r.random(4096)[(k * 7 + 11) % 4096]
        round_ = np.sqrt(np.clip(1 - (2 * f - 1) ** 2, 0, 1))
        long = 30.0 * K; along = (w / long + own) % 1.0
        dip = np.clip(np.minimum(along, 1 - along) * long / (2.0 * K), 0, 1)
        big = float(deep.max())
        puff = np.clip(deep / min(big, 7.0 * K), 0, 1); puff = np.sqrt(1 - (1 - puff) ** 2)
        h = puff * 7 * K + round_ * 1.1 * K + np.where(big > 16 * K, dip, 1) * 0.6 * K
        gy, gx = np.gradient(ndimage.gaussian_filter(h, 0.8))
        gy, gx = gy * 0.42, gx * 0.42
        n = 1 / np.sqrt(1 + gx * gx + gy * gy)
        lit = np.clip((gx * 0.50 + gy * 0.62 + 0.62) * n, 0, 1.4)
        # Silk shines across its threads.
        shine = np.clip(1 - np.abs(np.sin((w / unit) * 1.5 + own * 0.8 + soft * 0.12)) * 1.5, 0, 1) * round_
        c = rgb(col) ** 2.2
        body = c[None, None] * (0.24 + 1.15 * lit + 0.22 * (other - 0.5))[..., None] * (0.55 + 0.45 * round_)[..., None] + (0.35 * c + 0.10)[None, None] * shine[..., None] * 0.75
        # A shadow on what is under it.
        dark = ndimage.gaussian_filter(np.roll(m, (2 * K, int(1.4 * K)), (0, 1)).astype(float), 1.6 * K)
        out *= (1 - 0.62 * dark * ~m)[..., None]
        out[m] = body[m]; solid = np.maximum(solid, m)
        # The outline: one dark stitch after the other.
        if big > 5 * K:
            q = np.array(p + [p[0]]); step = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))])
            count = max(3, round(step[-1] / (9.5 * K)))
            rim = Image.new("L", (N, N), 0); dr = ImageDraw.Draw(rim)
            place = lambda t: (np.interp(t % step[-1], step, q[:, 0]), np.interp(t % step[-1], step, q[:, 1]))
            for i in range(count):
                a, b = place((i + 0.06) * step[-1] / count), place((i + 0.88) * step[-1] / count); w_ = 2.3 * K
                dr.line([a, b], fill=255, width=int(w_))
                for e in (a, b): dr.ellipse([e[0] - w_ / 2, e[1] - w_ / 2, e[0] + w_ / 2, e[1] + w_ / 2], fill=255)
            o = np.asarray(rim) > 0; od = ndimage.distance_transform_edt(o) / (1.15 * K)
            tone = (rgb(INK) if col != INK else rgb(GREY)) ** 2.2
            gy, gx = np.gradient(ndimage.gaussian_filter(np.clip(od, 0, 1) * 2 * K, 0.8))
            v = (tone[None, None] * 0.8 + 0.012) * (0.7 + 1.6 * np.clip(gx + gy, -0.3, 1))[..., None]
            out[o] = v[o]; solid = np.maximum(solid, o)
    # What it all throws onto the linen.
    under = ndimage.gaussian_filter(np.roll(solid, (3 * K, 2 * K), (0, 1)), 2.2 * K) * 0.5
    a = np.maximum(solid, under * (1 - solid))
    c = np.clip(out, 0, 1) ** (1 / 2.2)
    im = np.concatenate([c * solid[..., None], a[..., None]], 2)
    im = im.reshape(S, K, S, K, 4).mean((1, 3))
    im[..., :3] /= np.maximum(im[..., 3:], 1e-4)
    return Image.fromarray((np.clip(im, 0, 1) * 255).round().astype("u1"), "RGBA")


if __name__ == "__main__":
    args = sys.argv[1:]
    look = args.pop(args.index("--look") + 1) if "--look" in args else None
    names = [a for a in args if a != "--look"] or list(PICTURES)
    os.makedirs(OUT, exist_ok=True)
    from multiprocessing import Pool
    with Pool(8) as p:
        done = p.map(draw, [PICTURES[n] for n in names])
    for n, im in zip(names, done):
        im.save(os.path.join(OUT, f"sewn_{n}.png"), optimize=True)
    if look:
        w = min(7, len(names)); s = Image.new("RGB", (w * 230, -(-len(names) // w) * 230), "#cdbf9e")
        for i, im in enumerate(done):
            im = im.resize((226, 226), Image.LANCZOS); s.paste(im, (i % w * 230, i // w * 230), im)
        s.save(look)
