"""Makes maps: python3 tools/maps/make.py NAME... Without a name it lists them. It writes over data/maps/NAME.toml,
so once a map was changed by hand, change it there."""
import sys
from lay import Map


def three_terraces():
    m = Map("three_terraces", "The Three Terraces", "Gardens stacked down the hill, 2.8 m apart. You start at the top, and every fall is speed for the garden below.", (0, 8.4, -27.5), 180)
    g = lambda x, z: 8.4 if z < -15 else 5.6 if z < 0 else 2.8 if z < 15 else 0.0
    m.door = [(-19, 8.4, -27), (19, 8.4, -27), (-19.5, 5.6, -5), (19.5, 5.6, -5), (-19.5, 2.8, 11), (19.5, 2.8, 11), (-19, 0, 27), (19, 0, 27), (0, 0, 28.5)]
    m.wave(0, reveller=9, latecomer=3)
    m.wave(5, reveller=9, fire_eater=2)
    m.wave(6, reveller=9, latecomer=6)
    m.wave(6, reveller=8, latecomer=6, fire_eater=2)
    m.note("The hill")
    m.box(0, -2, 0, 64, 2, 82, "cobble")
    m.box(0, 0, -13, 64, 2.8, 56, "steps")
    m.box(0, 2.8, -20.5, 64, 2.8, 41, "steps")
    m.box(0, 5.6, -28, 64, 2.8, 26, "steps")
    m.note("Stairs, never above each other")
    for x, y, z, w, d in [(-12, 5.6, -11, 7, 8), (15.5, 5.6, -12, 5, 6), (11, 2.8, 4, 7, 8), (-15.5, 2.8, 3, 5, 6), (-11, 0, 19, 7, 8), (15.5, 0, 18, 5, 6)]:
        m.ramp(x, y, z, w, 2.8, d, "-z")
    m.note("Arbours. Run along the top of one and the fall is twice as deep")
    for x, y, z in [(4.5, 5.6, -8.0), (-4.5, 2.8, 7.0)]:
        m.box(x, y + 2.5, z, 4.2, 0.3, 14, "planks", weak=True)
        for dx in (-1.8, 1.8):
            for dz in (-1, 5.8):
                m.box(x + dx, y, z + dz, 0.3, 2.5, 0.3, "post")
    m.note("Awnings at the foot of the walls, to get back up")
    for x, y, z in [(-3.5, 5.6, -13.2), (4.5, 2.8, 1.8), (1.5, 0, 16.8)]:
        m.box(x, y, z, 3.4, 1.3, 1.8, "block")
        m.box(x, y + 1.3, z, 4.4, 0.3, 3.0, "awning", bounce=5.4)
    m.note("Garden walls and beds")
    m.box(-4, 5.6, -5.0, 6, 1.4, 1.6, "earth")
    m.box(13.5, 5.6, -3.2, 5, 1.4, 1.6, "earth")
    m.box(3.5, 2.8, 11.5, 6, 1.4, 1.6, "earth")
    m.box(-14.5, 2.8, 11.5, 4, 1.4, 1.6, "earth")
    m.box(6.5, 0, 24.5, 6, 1.4, 2.4, "block")
    m.box(-5.5, 0, 25.5, 4, 2.8, 3.6, "block")
    for x, y, z, w, d in [(-10, 8.4, -21, 9, 3), (10, 8.4, -21, 9, 3), (-6, 5.6, -2.4, 9, 2.4), (14, 5.6, -7.2, 7, 2.6), (12, 2.8, 12.6, 9, 2.6), (-14, 2.8, 8.4, 6, 2.6), (13, 0, 25, 5, 5)]:
        m.prop("cane", x, y, z, size=(w, 1.5, d))
    m.town(-22, 22, -31, 31, [("s", -11.5), ("s", 13)], g)
    m.note("Light")
    m.lamps((-6, 8.4, -17, 0), (7.5, 8.4, -17, 180), (-20, 5.6, -10, 0), (20, 5.6, -9, 180), (-20, 2.8, 6, 0), (19.5, 2.8, 4, 180), (-19.5, 0, 21, 0), (20, 0, 22, 180), (0, 0, 21.5, 0))
    m.strings(-22, 22, 16.5, -24)
    m.strings(-22, 22, 13.5, -8)
    m.strings(-22, 22, 11, 7)
    m.strings(-22, 22, 8.4, 23)
    m.write()


def cemetery_hill():
    m = Map("cemetery_hill", "Cemetery Hill", "Nobody here wants to hurt you. One long slope with graves as jumps, down to the last street.\nSomewhere in the fence stands a house with its door already open: that one is the way home.", (0, 17, 45), 0, up=-8.6)
    top, low, high = 36.0, -28.0, 17.0
    g = lambda x, z: max(0.0, min(high, (z - low) / (top - low) * high))
    m.note("The hill")
    m.box(0, -2, 0, 72, 2, 128, "earth")
    m.ramp(0, 0, (top + low) / 2, 60, high, top - low, "+z", "earth")
    m.box(0, 0, top + 13, 60, high, 26, "earth")
    m.note("Broken slabs you fly off")
    for x, z, w in [(0, 26, 4.5), (-9, 17, 4), (8, 13, 4), (0.5, 4, 5), (-7, -5, 4), (10, -6, 4), (1, -15, 5)]:
        m.ramp(x, g(0, z - 2), z, w, 2.3, 4, "-z", "tomb")
    m.note("Graves")
    for x, z, w, d, up in [(-6, 31, 2.2, 3, 0.9), (6, 30, 2.2, 3, 0.9), (13, 27, 3, 3, 2.6), (-14, 25, 2.4, 3, 0.9), (14.5, 18, 2.4, 3, 0.9), (-2.5, 13, 2.2, 3, 0.9), (3, 20.5, 2.2, 3, 0.9), (15, 7, 3.4, 3.4, 2.8),
                           (-14, -1.5, 2.4, 3, 0.9), (5.5, -1, 2.2, 3, 0.9), (-2.5, -8.5, 2.2, 3, 0.9), (15.5, -13, 2.4, 3, 0.9), (-13, -13, 3.2, 3.2, 2.7), (6.5, -20, 2.4, 3, 0.9), (-5.5, -21, 2.4, 3, 0.9)]:
        y = g(0, z - d / 2)
        tall = g(0, z + d / 2) - y + up
        if up > 2:
            m.prop("crypt", x, y, z, size=(w, tall, d), solid=True, look=m.r.choice(["white", "rose", "blue"]))
        else:
            m.box(x, y, z, w, tall, d, "tomb")
            m.prop("cross", x, y + tall, z + d / 2 - 0.35, size=(0.9, 1.3, 0.2))
    m.note("The doorstep of the house in the fence")
    m.box(-18.6, g(0, 1), 5.5, 11.4, g(0, 9.6) - g(0, 1), 8.4, "tomb")
    flat = lambda x, z: g(0, 9.6) if x < -15 and 1 <= z <= 10 else g(x, z)
    exits = [("n", 0.0), ("w", 5.5)]
    m.edge(-20, 20, -44, 49, 0.6, top=60)
    # The house at the way out breaks the wall nobody sees, so that wall goes around it.
    walls = [o for o in m.out if 'look = "invisible"' in o]
    m.out = [o for o in m.out if 'look = "invisible"' not in o]
    m.box(20.6, 0, 2.5, 1, 62, 95, "invisible")
    m.box(-24.6, 0, 2.5, 1, 62, 95, "invisible")
    m.box(0, 0, 49.6, 50, 62, 1, "invisible")
    m.box(0, 0, -48.6, 50, 62, 1, "invisible")
    m.box(0, 60, 2.5, 50, 1, 98, "invisible")
    m.note("The fence")
    for side, a, b in m.sides(-20, 20, -44, 49, exits, flat):
        if side in "we":
            x = -20.3 if side == "w" else 20.3
            m.box(x, 0, (a + b) / 2, 0.6, 60, b - a, "invisible")
            # In pieces, because the ground is not flat.
            cuts = [a] + [c for c in (low, top) if a < c < b] + [b]
            for p, q in zip(cuts, cuts[1:]):
                m.prop("fence", x, g(x, p), p, to=(x, g(x, q), q))
        else:
            z = -44.3 if side == "n" else 49.3
            m.box((a + b) / 2, 0, z, b - a, 60, 0.6, "invisible")
            m.prop("fence", a, g(0, z), z, to=(b, g(0, z), z))
    m.note("Down where it's flat")
    m.more = "stall = { at = [-9.0, -8.6, -35.0], yaw = 25.0 }\n"
    m.prop("stall", -9, 0, -35, size=(4.4, 2.9, 2.6), yaw=25, look="sign")
    m.prop("sign", -9, 4.0, -35, yaw=25, look="shop")
    m.prop("person", -9.3, 0, -36.1, size=(0, 1.8, 0), yaw=25, look="1 2", id="serve")
    m.prop("fire", 9, 0, -34)
    m.prop("person", 11.2, 0, -34.6, size=(0, 1.7, 0), yaw=280, look="0 1")
    m.prop("person", 8.0, 0, -36.2, size=(0, 1.85, 0), yaw=20, look="2 3")
    m.note("The last street, behind the fence")
    x = -30
    for i, look in enumerate(["ochre", "blue", "rose", "lime"]):
        m.prop("house", -28.4 + i * 7.2, 0, -53, size=(7, 10 + i % 2, 7.2), yaw=270, look=look)
    for i, look in enumerate(["teal", "red", "white", "ochre"]):
        m.prop("house", 6.8 + i * 7.2, 0, -53, size=(7, 11 - i % 2, 7.2), yaw=270, look=look)
    m.note("Light")
    for x, y, z in [(-6, 0, 31), (3, 0, 20.5), (-2.5, 0, 13), (5.5, 0, -1), (-14, 0, -1.5), (-2.5, 0, -8.5), (6.5, 0, -20), (-14, 0, 25), (14.5, 0, 18), (15.5, 0, -13)]:
        m.prop("candle", x + 0.5, g(0, z + 1.5) + 0.9, z - 0.6)
    m.lamps((-5, 17, 42, 0), (5, 17, 42, 180), (-14.0, g(0, 9.6), 9.0, 0), (-18, g(0, 14), 14, 0), (18, g(0, 0), 0, 180), (-17, 0, -30, 0), (17, 0, -30, 180), (-4.2, 0, -41, 0), (4.2, 0, -41, 180))
    m.write()


def the_flood():
    m = Map("the_flood", "The Entrudo", "The end of the second act. A square that floods, and a barrel that drifts around on the water.\nThe water stops just under 1.4, 2.8 and 6.4 m, so there is always a place that is dry.", (0, 0, 9.4), 0)
    m.door = [(-9.6, 0, -17), (9.6, 0, -17), (-9.6, 0, 17), (9.6, 0, 17), (-17, 0, 8), (17, 0, -8)]
    m.wave(0, reveller=6)
    m.boss = """
[room.boss]
name = "The Entrudo"
face = "barrel"
wax = 1.8
keep = 6
every = 1.8
who = { reveller = 2 }
drop = ["cork"]
[room.boss.flood]
barrel = "barrel"
at = [0.0, 0.0, 0.0]
out = 5.5                       # it drifts around the middle, this far out,
round = 17.0                    # once in so many seconds
water = "water"
levels = [-0.4, 1.2, 2.6, 6.2]
every = 13.0                    # seconds until it rises again
rise = 0.9                      # metres a second
hurts = 5.0                     # for standing in it,
again = 0.7                     # every so many seconds
throws = 2.6                    # seconds between two balls of wax,
many = 3                        # this many at once when it knows you
fast = 13.0
damage = 11.0
burst = 2.3
back = 170.0                    # what one you send back does,
open = 4.0                      # and so long it is open,
soft = 1.7                      # and everything hurts it this many times more
"""
    m.note("The square, and the water under it")
    m.box(0, -2, 0, 62, 2, 62, "cobble")
    m.box(0, -1.5, 0, 40, 1.1, 40, "water", id="water")
    m.note("Around the edge, 6.4 m up")
    for x in (-15.5, 15.5):
        for z in (-15.5, 15.5):
            m.box(x, 0, z, 9, 6.4, 9, "tall")
    for z in (-17, 17):
        m.box(0, 0, z, 13, 6.4, 6, "church")
    for x in (-17.25, 17.25):
        m.box(x, 0, 0, 5.5, 6.4, 9, "church")
    m.note("Steps up to them")
    for s in (-1, 1):
        m.box(s * 12.5, 0, 0, 4, 2.8, 7, "steps")
        m.box(s * 9.6, 0, s * 2, 1.9, 1.4, 4, "steps")
        m.box(-s * 3.5, 0, s * 12.2, 6, 2.8, 3.6, "steps")
        m.box(s * 2.6, 0, s * 12.4, 6, 1.4, 3.2, "steps")
    m.note("Awnings that throw you onto the roofs")
    for s in (-1, 1):
        m.box(s * 12.5, 2.8, s * 2.2, 3, 0.35, 2.4, "awning", bounce=4.6)
        m.box(-s * 5.2, 2.8, s * 12.2, 2.4, 0.35, 3, "awning", bounce=4.6)
        m.box(s * 7.4, 0, -s * 6.8, 2.0, 1.3, 2.0, "block")
        m.box(s * 7.4, 1.3, -s * 6.8, 3.0, 0.3, 3.0, "awning", bounce=6.4)
    m.town(-20, 20, -20, 20, [("w", -8), ("e", 8)], high=(11, 14))
    m.note("Light")
    m.lamps((-12, 6.4, -12, 315), (12, 6.4, -12, 225), (-12, 6.4, 12, 45), (12, 6.4, 12, 135), (-6, 0, 9.6, 0), (6, 0, -9.6, 180))
    m.strings(-20, 20, 11, -13, -4, 5, 13)
    m.write()


def kings_avenue():
    m = Map("kings_avenue", "The King's Avenue", "The end of the night. The King sits on his float and it never stops. Four carts with drums drive around it:\nwhile one of them plays, nobody dies, the King included.", (0, 0, 33), 0)
    m.door = [(-19.5, 0, -10), (19.5, 0, -10), (-19.5, 0, 10), (19.5, 0, 10), (-19.5, 0, 30), (19.5, 0, 30), (-8, 0, -33), (8, 0, -33)]
    m.wave(0, reveller=8)
    m.boss = """
[room.boss]
name = "The King"
face = "head_6"
wax = 2.6
keep = 7
every = 1.6
who = { reveller = 2 }
[room.boss.king]
king = "king"
cart = "drum_cart"
carts = 4
seat = [0.0, 4.2, -0.6]
float = "float"
model = "king_float"
way = [0.0, 0.0, 15.0]          # this far to both sides of the middle
speed = 2.6
ring = [9.2, 12.5]              # the way of the drums around him
round = 26.0
calm = 3.4                      # seconds between two things he does, while they play
angry = 2.1                     # and once it's quiet
quake = [1.0, 13.0, 15.0]       # the staff: warning, how wide, what it does
fire = [0.95, 2.0, 15.0, 13.0, 2.4]     # warning, balls, how fast, what each does, how wide
hand = [0.7, 4.6, 17.0]         # warning, how far, what it does
"""
    m.note("The avenue")
    m.box(0, -2, 0, 66, 2, 92, "cobble")
    m.note("The float: steps you can climb, and his chair")
    m.box(0, 0, 0, 8, 1.4, 14, "float", id="float_1")
    m.box(0, 1.4, -0.4, 6.2, 1.4, 9.6, "float", id="float_2")
    m.box(0, 2.8, -0.8, 4.6, 1.4, 5.4, "float", id="float_3")
    m.box(0, 4.2, -2.9, 3.0, 2.6, 0.7, "float", id="float_4")
    m.note("Steps for those who watch")
    for s in (-1, 1):
        for z, d in [(-21, 12), (0, 12), (21, 10)]:
            m.box(s * 16.4, 0, z, 3, 1.4, d, "planks")
            m.box(s * 19.9, 0, z, 4.2, 2.8, d - 4, "planks")
    m.note("Awnings that throw you over the drums")
    for s in (-1, 1):
        for z in (-11, 11):
            m.box(s * 15, 0, z, 3, 1.3, 2, "block")
            m.box(s * 15, 1.3, z, 4, 0.3, 3.2, "awning", bounce=6.4)
    m.note("A street that ends")
    m.box(-9, 0, 31, 5, 1.4, 3, "block")
    m.box(9, 0, 31, 5, 1.4, 3, "block")
    m.town(-22, 22, -37, 37, [("w", -31), ("n", 0)], high=(11, 14.5))
    m.note("Light")
    m.lamps(*[(s * 13.6, 0, z, 0 if s < 0 else 180) for s in (-1, 1) for z in (-28, -14.6, 0, 14.6, 28)])
    m.strings(-22, 22, 10.5, -32, -24, -16, -8, 0, 8, 16, 24, 32)
    m.write()


def float_shed():
    m = Map("float_shed", "The Float Shed", "Where the floats are built. Two of them stand on rails, half done: hit one or run into it and it rolls,\nover everybody in its way.", (0, 0, 27.5), 0)
    m.door = [(-16.5, 0, -27), (16.5, 0, -27), (-16.5, 0, 0), (16.5, 0, 0), (-16.5, 0, 26), (16.5, 0, 26), (0, 0, -20)]
    m.wave(0, reveller=8, latecomer=2)
    m.wave(6, reveller=8, fire_eater=2)
    m.wave(6, reveller=7, latecomer=4, fire_eater=1)
    m.wave(6, reveller=7, latecomer=4, fire_eater=1)
    for i, (x, z) in enumerate([(-6.5, 5), (6.5, -5)]):
        a = "ab"[i]
        m.more += f'[[room.rail]]\nfloat = "float_{a}"\nmodel = "shed_float_{a}"\nmid = [{x}, 0.0, 0.0]\nsize = [4.4, 2.0, 7.0]\nway = [0.0, 0.0, 19.0]\nlight = 0.95                    # how much of your speed it takes on\nhit = 9.0                       # what a hit gives it, in m/s\nmost = 22.0\ndrag = 2.6                      # and what it loses every second\nfrom = 3.5                      # faster than this it runs people over\ndamage = 6.0                    # for every m/s\n'
        m.box(x, 0, 0, 4.4, 1.4, 7, "float", id=f"float_{a}_1")
        m.box(x, 1.4, -1.2 if i else 1.2, 3.2, 1.4, 3.6, "float", id=f"float_{a}_2")
    m.note("The floor, and the rails in it")
    m.box(0, -2, 0, 56, 2, 78, "planks_floor")
    for x in (-6.5, 6.5):
        for d in (-1.4, 1.4):
            m.box(x + d, 0, 0, 0.16, 0.05, 46, "rail")
        for z in (-23.3, 23.3):
            m.box(x, 0, z, 3.4, 0.9, 0.7, "post")
    m.note("Galleries along both walls")
    for s in (-1, 1):
        m.box(s * 15.5, 2.5, s * 4, 5, 0.3, 30, "planks", weak=True)
        for z in (-10, 0, 10):
            m.box(s * 13.3, 0, s * 4 + z, 0.4, 2.5, 0.4, "post")
        m.ramp(s * 15.5, 0, s * -15, 4, 2.8, 8, "+z" if s > 0 else "-z", "planks")
    m.note("The loft, and beams you can run on")
    m.box(0, 6.1, -26.5, 38, 0.3, 7, "planks", weak=True)
    for x in (-12, -4, 4, 12):
        m.box(x, 0, -23.4, 0.45, 6.1, 0.45, "post")
    for z in (-12, 4, 18):
        m.box(0, 6.0, z, 38, 0.4, 1.1, "planks")
    # With a gap to jump over.
    m.box(0, 6.0, -14.5, 1.1, 0.4, 17, "planks")
    m.box(0, 6.0, 9, 1.1, 0.4, 20, "planks")
    m.note("Work that nobody finished")
    m.box(0, 0, 10, 3.4, 1.4, 4, "block")
    m.box(0, 0, -11, 3.4, 1.4, 4, "block")
    for x, z in [(-13, 20.5), (13, -19)]:
        m.box(x, 0, z, 3, 1.3, 2, "block")
        m.box(x, 1.3, z, 4, 0.3, 3.2, "awning", bounce=6.4)
    m.walls(-18, 18, -30, 30, [("n", -10), ("n", 10)], "shed", 8.6)
    m.note("What it looks like")
    for x, y, z, look in [(-15.5, 2.8, 8, "0"), (15.5, 2.8, -8, "1"), (-9.5, 6.4, -27, "2"), (9.5, 6.4, -27, "0"), (0, 1.4, 10, "1")]:
        m.prop("big_mask", x, y, z, yaw=(90 if x < -12 else 270 if x > 12 else 0), size=(2.2, 2.6, 1), look=look)
    for x, z in [(-16.6, 24.5), (16.6, 14), (-16.6, -20)]:
        m.prop("barrel", x, 0, z, size=(1, 1, 1))
    m.note("Light")
    m.lamps((-11, 0, 14, 0), (11, 0, 14, 180), (-11, 0, -14, 0), (11, 0, -14, 180), (-2.6, 0, 0, 0), (2.6, 0, 22, 180))
    m.strings(-18, 18, 8.2, -18, -6, 11, 24)
    m.write()


def the_stands():
    m = Map("the_stands", "The Stands", "Where everybody sits to see the parade. Both sides go up like half a pipe: run up one, turn, and slide down across the street.", (0, 0, 31), 0)
    m.door = [(-24.6, 6.4, -22), (24.6, 6.4, -22), (-24.6, 6.4, 18), (24.6, 6.4, 18), (-7, 0, -30), (7, 0, -30), (0, 0, -31), (-7, 0, 31), (7, 0, 31)]
    m.wave(0, reveller=9, latecomer=2)
    m.wave(6, reveller=7, latecomer=4)
    m.wave(6, reveller=7, fire_eater=2)
    m.wave(6, reveller=7, latecomer=5, fire_eater=1)
    m.note("The street")
    m.box(0, -2, 0, 76, 2, 88, "cobble")
    m.note("The stands")
    for s in (-1, 1):
        up = "+x" if s > 0 else "-x"
        m.ramp(s * 13, 0, 0, 7, 2.4, 68, up, "stand")
        m.box(s * 22.5, 0, 0, 12, 2.4, 68, "stand")
        m.ramp(s * 19.25, 2.4, 0, 5.5, 4, 68, up, "stand")
        m.box(s * 26, 2.4, 0, 8, 4, 68, "planks")
        for z in (-17, 0, 17):
            m.box(s * 13.5, 0, z, 8, 2.9, 1.2, "steps")
    m.note("What stands in the street")
    m.box(0, 0, -17, 5, 1.4, 6, "block")
    m.box(0, 0, 15, 5, 2.8, 5, "tall")
    m.box(0, 0, 19, 4, 1.4, 3, "block")
    for x, z in [(-4, -3), (4, 3)]:
        m.box(x, 0, z, 3, 1.3, 2, "block")
        m.box(x, 1.3, z, 4, 0.3, 3.2, "awning", bounce=6.4)
    m.town(-28, 28, -34, 34, [("n", -5), ("n", 5)], high=(12.5, 15))
    m.note("Light")
    m.lamps(*[(s * 8.6, 0, z, 0 if s < 0 else 180) for s in (-1, 1) for z in (-25, -8.5, 8.5, 25)], *[(s * 26.8, 6.4, z, 0 if s < 0 else 180) for s in (-1, 1) for z in (-28, -8, 8, 28)])
    m.strings(-28, 28, 12, -26, -13, 0, 13, 26)
    m.write()


def the_club():
    m = Map("the_club", "The Club", "The ballroom of those who could pay. It burned down on a Tuesday, long ago. The floor is still polished:\nyour feet hardly hold on it, and nothing slows a slide.", (0, 0, 18.5), 0)
    m.door = [(-15, 0, -18.5), (15, 0, -18.5), (-15, 0, 18.5), (15, 0, 18.5), (-15, 0, 0), (15, 0, 0), (-15, 6.4, 8), (15, 6.4, -8)]
    m.wave(0, reveller=9, latecomer=2)
    m.wave(6, reveller=8, fire_eater=2)
    m.wave(6, reveller=7, latecomer=4)
    m.wave(6, reveller=7, latecomer=5, fire_eater=1)
    m.note("The floor. slick is how little your feet hold")
    m.box(0, -2, 0, 52, 2, 60, "parquet", slick=0.8)
    m.note("The balcony, all the way around")
    for s in (-1, 1):
        m.box(s * 15, 6.1, 0, 5, 0.3, 42, "balcony", weak=True)
        m.box(0, 6.1, s * 18.5, 25, 0.3, 5, "balcony", weak=True)
        for z in (-15.5, -5, 5, 15.5):
            m.box(s * 12.8, 0, z, 0.7, 6.1, 0.7, "church")
    m.note("Two staircases, with a landing")
    for s in (-1, 1):
        m.ramp(s * 10.6, 0, s * -1.5, 3.4, 2.8, 7, "+z" if s > 0 else "-z", "steps")
        m.box(s * 10.6, 0, s * 4, 3.4, 2.8, 4, "steps")
        m.ramp(s * 10.6, 2.8, s * 10.5, 3.4, 3.6, 9, "+z" if s > 0 else "-z", "steps")
        m.box(s * 10.6, 0, s * 10.5, 3.4, 2.8, 9, "steps")
    m.note("The chandelier. It still hangs")
    m.box(0, 6.1, 0, 4.6, 0.3, 4.6, "invisible", id="chandelier")
    m.prop("chandelier", 0, 6.4, 0, size=(4.6, 4, 4.6))
    m.note("What the fire left of the roof")
    for z in (-14, 0, 14):
        m.box(0, 10.4, z, 36, 0.5, 0.6, "burnt")
    for x, z, d in [(-9, 3, 23), (0, -1, 30), (9, -6, 17)]:
        m.box(x, 10.9, z, 0.5, 0.4, d, "burnt")
    m.note("The stage, the bar, and what the curtain became")
    m.box(0, 0, -17.5, 12, 1.4, 6, "planks")
    m.box(-4.5, 0, 9.5, 5, 1.4, 1.6, "tall")
    m.box(4.5, 0, -8, 5, 1.4, 1.6, "tall")
    for x, z in [(-5, -6), (5, 7)]:
        m.box(x, 0, z, 2.6, 1.3, 2.6, "block")
        m.box(x, 1.3, z, 3.6, 0.3, 3.6, "awning", bounce=6.4)
    m.walls(-17.5, 17.5, -21, 21, [("w", -11), ("e", 11)], "ballroom", 10.4)
    m.note("Tables")
    for x, z, yaw in [(-7, 15.5, 20), (7.5, -13.5, 100)]:
        m.prop("table", x, 0, z, size=(2.6, 1, 1), yaw=yaw)
    m.note("Light")
    m.lamps((-12.0, 0, -15.5, 0), (12.0, 0, 15.5, 180), (-16.6, 6.4, 14, 0), (16.6, 6.4, -14, 180), (-16.6, 6.4, -14, 0), (16.6, 6.4, 14, 180))
    m.write()


ALL = {f.__name__: f for f in [three_terraces, cemetery_hill, the_flood, kings_avenue, float_shed, the_stands, the_club]}
if __name__ == "__main__":
    for name in sys.argv[1:] or [print(" ".join(ALL))][:0]:
        ALL[name]()
