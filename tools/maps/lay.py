"""Lays out maps: rows of houses around a place with gaps for the ways out, the walls nobody sees, lamps and strings.
What comes out is a normal data/maps/*.toml, which can be changed by hand afterwards. make.py uses this."""
import os, random

DATA = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../data/maps")
LOOKS = ["rose", "ochre", "blue", "lime", "teal", "white", "red"]


def n(x):
    s = f"{x:.2f}".rstrip("0")
    return s + "0" if s.endswith(".") else s


def v(*a):
    return "[" + ", ".join(n(x) for x in a) + "]"


class Map:
    def __init__(self, id, name, about, spawn, yaw=0, up=0.0):
        # Everything is moved up by this in the end. Nobody finds a way above 9 m, so tall maps start below 0.
        self.up, spawn = up, (spawn[0], spawn[1] + up, spawn[2])
        self.id, self.r, self.out = id, random.Random(id), []
        self.head = "".join(f"# {l}\n" for l in about.strip().split("\n"))
        self.head += f'\nname = "{name}"\nfloor = -20.0\n\n[spawn]\nat = {v(*spawn)}\nyaw = {n(yaw)}\n'
        self.door, self.exits, self.waves, self.more, self.boss = [], [], [], "", ""

    def note(self, text):
        self.out.append(f"\n# --- {text} ---\n")

    def box(self, x, y, z, w, h, d, look="block", **more):
        self.thing("box", at=v(x, y + self.up, z), size=v(w, h, d), look=f'"{look}"', **more)

    def ramp(self, x, y, z, w, h, d, up, look="ramp", **more):
        self.thing("ramp", at=v(x, y + self.up, z), size=v(w, h, d), up=f'"{up}"', look=f'"{look}"', **more)

    def thing(self, kind, id=None, **keys):
        s = f"[[{kind}]]\n" + (f'id = "{id}"\n' if id else "")
        for k, x in keys.items():
            s += f"{k} = {x if isinstance(x, str) else ('true' if x is True else n(x))}\n"
        self.out.append(s)

    def prop(self, model, x, y, z, size=None, yaw=None, look=None, to=None, solid=False, id=None):
        k = dict(model=f'"{model}"')
        if look:
            k["look"] = f'"{look}"'
        k["at"] = v(x, y + self.up, z)
        if to:
            k["to"] = v(to[0], to[1] + self.up, to[2])
        if size:
            k["size"] = v(*size)
        if yaw is not None:
            k["yaw"] = float(yaw)
        if solid:
            k["solid"] = True
        self.thing("prop", id, **k)

    def wave(self, when, **who):
        self.waves.append((when, who))

    def lamps(self, *at):
        for x, y, z, yaw in at:
            self.prop("lamp", x, y, z, yaw=yaw)

    def strings(self, x0, x1, y, *zs):
        """Lights over the street, from one side to the other."""
        for z in zs:
            self.prop("bunting", x0, y, z, look="lights", to=(0.0, y + 0.8, z + 1.0))
            self.prop("bunting", 0.0, y + 0.8, z + 1.0, look="lights", to=(x1, y, z))

    def sides(self, x0, x1, z0, z1, exits, base=lambda x, z: 0.0):
        """The four sides as pieces between the ways out. exits: (side, where along it), the order is that of the doors."""
        wide = 4.8
        for side, at in exits:
            x, z = {"w": (x0 - 2, at), "e": (x1 + 2, at), "n": (at, z0 - 2), "s": (at, z1 + 2)}[side]
            fx, fz = {"w": (x0, at), "e": (x1, at), "n": (at, z0), "s": (at, z1)}[side]
            size = (4.0, 5.0, wide) if side in "we" else (wide, 5.0, 4.0)
            self.exits.append(((x, base(fx, fz) + self.up, z), size))
        for side, a, b in [("w", z0, z1), ("e", z0, z1), ("n", x0, x1), ("s", x0, x1)]:
            gaps = sorted(at for s, at in exits if s == side)
            for g in gaps:
                yield side, a, g - wide / 2
                a = g + wide / 2
            yield side, a, b

    def edge(self, x0, x1, z0, z1, out, low=0.0, top=38.0):
        self.note("Nobody gets out")
        cx, cz, w, d = (x0 + x1) / 2, (z0 + z1) / 2, x1 - x0 + out * 2, z1 - z0 + out * 2
        for x in (x0 - out, x1 + out):
            self.box(x, low, cz, 1.0, top + 2 - low, d, "invisible")
        for z in (z0 - out, z1 + out):
            self.box(cx, low, z, w, top + 2 - low, 1.0, "invisible")
        self.box(cx, top, cz, w, 1.0, d, "invisible")

    def town(self, x0, x1, z0, z1, exits, base=lambda x, z: 0.0, high=(9, 12.5), top=38.0):
        self.edge(x0, x1, z0, z1, 5.5, top=top)
        self.note("Houses. The gaps are the ways out")
        last = None
        for side, a, b in self.sides(x0, x1, z0, z1, exits, base):
            many = max(1, round((b - a) / 7.0))
            wide = (b - a) / many
            for i in range(many):
                m = a + wide * (i + 0.5)
                x, z, yaw = {"w": (x0 - 3.5, m, 0), "e": (x1 + 3.5, m, 180), "n": (m, z0 - 3.5, 270), "s": (m, z1 + 3.5, 90)}[side]
                fx, fz = {"w": (x0, m), "e": (x1, m), "n": (m, z0), "s": (m, z1)}[side]
                y = min(base(fx, fz + d) if side in "we" else base(fx + d, fz) for d in (-wide / 2, 0, wide / 2))
                look = self.r.choice([l for l in LOOKS if l != last])
                last = look
                h = round(self.r.uniform(*high) * 2) / 2
                self.prop("house", x, y, z, size=(7.0, h, wide), yaw=yaw, look=look, solid=True)

    def walls(self, x0, x1, z0, z1, exits, look, high, top=38.0):
        """A hall instead of a street."""
        self.edge(x0, x1, z0, z1, 3.0, top=top)
        self.edge(x0, x1, z0, z1, 0.5, low=high, top=top)
        self.note("The walls of the hall. The gaps are the ways out")
        for side, a, b in self.sides(x0, x1, z0, z1, exits):
            m, w = (a + b) / 2, b - a
            if side in "we":
                self.box(x0 - 0.5 if side == "w" else x1 + 0.5, 0.0, m, 1.0, high, w, look)
            else:
                e = 2.0 if w > 0 else 0
                self.box(m, 0.0, z0 - 0.5 if side == "n" else z1 + 0.5, w + (e if a == x0 or b == x1 else 0) * 0, high, 1.0, look)
        for side, at in exits:
            x, z = {"w": (x0 - 0.5, at), "e": (x1 + 0.5, at), "n": (at, z0 - 0.5), "s": (at, z1 + 0.5)}[side]
            self.box(x, 7.9, z, 1.0 if side in "we" else 4.8, high - 7.9, 4.8 if side in "we" else 1.0, look)

    def write(self):
        self.note("Nobody gets behind a way out")
        for (x, y, z), (a, b, c) in self.exits:
            self.box(x, y - self.up + 7.9, z, a, 30 - y, c, "invisible")
        s = self.head + "\n[room]\n"
        s += "door = [" + ", ".join(v(*d) for d in self.door) + "]\nexit = [\n"
        s += "".join(f"    {{ at = {v(*a)}, size = {v(*b)} }},\n" for a, b in self.exits) + "]\n" + self.more
        for when, who in self.waves:
            s += f"[[room.wave]]\nwhen = {when}\nwho = {{ " + ", ".join(f"{k} = {c}" for k, c in who.items()) + " }\n"
        s += self.boss + "".join(self.out)
        with open(os.path.join(DATA, self.id + ".toml"), "w") as f:
            f.write(s)
        print(self.id)
