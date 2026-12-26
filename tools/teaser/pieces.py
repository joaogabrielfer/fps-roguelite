"""The fine models with their paint, before the game's light is baked into them, for films in Blender:
    blender -b --python tools/teaser/pieces.py -- OUTDIR NAME..."""
import os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
args = sys.argv[sys.argv.index("--") + 1:]
out, names = args[0], args[1:]
sys.argv = sys.argv[:1] + ["--", names[0], "cpu"]
import numpy as np
src = open(os.path.join(HERE, "../models/fine.py")).read()
src = src[:src.index("\nnames = only or")]
g = {"__file__": os.path.abspath(os.path.join(HERE, "../models/fine.py")), "__name__": "fine"}
exec(compile(src, "fine.py", "exec"), g)
g["bake"] = lambda name, pos, tri, way, base, around=None: base
def save(name, pos, way, base, gloss, metal, pieces):
    d = dict(pos=pos.astype("f4"), way=way.astype("f4"), base=base.astype("f4"), gloss=gloss.astype("f4"), metal=metal.astype("f4"), names=np.array([n for n, _ in pieces]))
    for i, (_, t) in enumerate(pieces):
        d[f"tri{i}"] = t.astype("i4")
    np.savez(os.path.join(out, name), **d)
g["save"] = save
for n in names:
    try:
        g["make"](n)
    except BaseException as e:
        print("FAILED", n, repr(e))
