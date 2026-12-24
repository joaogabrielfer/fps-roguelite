"""Packs board/looks/parts/*.webp into three scripts, so parts.html can be published as four files.
python board/sketches/pics.py OUT_FOLDER. Without them the page takes the pictures from the folder."""
import base64, glob, json, os, sys
for w in ("whip", "shotgun", "revolver"):
    pics = {os.path.basename(f)[:-5]: "data:image/webp;base64," + base64.b64encode(open(f, "rb").read()).decode()
            for f in sorted(glob.glob(os.path.join(os.path.dirname(__file__), f"../looks/parts/{w}*.webp")))}
    open(os.path.join(sys.argv[1], f"pics-{w}.js"), "w").write(f"window.PICS = Object.assign(window.PICS || {{}}, {json.dumps(pics)});\n")
