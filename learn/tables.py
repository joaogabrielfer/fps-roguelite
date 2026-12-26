"""Recordings to one packed table for each split.

It asks the kept version of the game for tables, a few nights at a time, packs them into 16-bit numbers and
throws the big tables away. Recordings are only read. A night belongs to a split by its seed, so the streets
of a test night were never seen in training, also not with another weapon or another bot.
"""

import argparse
import json
import re
import shutil
import subprocess
from pathlib import Path

import numpy as np

SAVE = Path("/home/joaogabriel/personal/programming/projects/fps-roguelite/save/recordings")
WORK = Path.home() / ".cache/fps-learn"


def split_of(seed: int) -> str:
    return {0: "test", 5: "val"}.get(seed % 10, "train")


def pick(folder: Path, most: dict[str, int]) -> list[Path]:
    """Nights of bots whose seed is below 10000 + most[skill]."""
    out = []
    for p in folder.glob("*.run"):
        m = re.fullmatch(r"\w+-(\w+)-(\d+)", p.stem)
        if m and 10000 <= int(m[2]) < 10000 + most.get(m[1], 0):
            # Spread evenly, so it can be stopped at any time and still has some of everything.
            out.append(((int(m[2]) - 10000 + 0.5) / most[m[1]], p))
    return [p for _, p in sorted(out)]


def main() -> None:
    a = argparse.ArgumentParser()
    a.add_argument("--version", default="ce7da23e6b", help="the kept version that these recordings were made with")
    a.add_argument("--out", type=Path, default=WORK / "bots")
    a.add_argument("--cores", default="0-3", help="which cores it may use, so the computer stays usable")
    a.add_argument("--at-once", type=int, default=12)
    for skill, n in dict(human=80, good=40, new=40, perfect=20).items():
        a.add_argument(f"--{skill}", type=int, default=n, help="how many seeds, each with three weapons")
    a = a.parse_args()
    root = SAVE / "versions" / a.version
    nights = pick(SAVE / "bots", {k: getattr(a, k) for k in ("human", "good", "new", "perfect")})
    a.out.mkdir(parents=True, exist_ok=True)
    big = a.out / "big"
    files = {s: open(a.out / f"{s}.f16", "wb") for s in ("train", "val", "test")}
    rows = dict.fromkeys(files, 0)
    index: dict[str, list] = {s: [] for s in files}
    for i in range(0, len(nights), a.at_once):
        some = nights[i : i + a.at_once]
        shutil.rmtree(big, ignore_errors=True)
        cmd = ["nice", "-n", "19", "taskset", "-c", a.cores, root / "headless", "--root", root, "rows", *some, "--out", big]
        done = subprocess.run(list(map(str, cmd)), capture_output=True, text=True)
        said = json.loads(done.stdout)
        if said["left_out"]:
            print("left out:", said["why"], flush=True)
        for p in some:
            t = big / f"{p.stem}.npy"
            if not t.exists():
                continue
            x = np.load(t)
            assert np.isfinite(x).all(), p
            weapon, skill, seed = p.stem.split("-")
            s = split_of(int(seed))
            files[s].write(np.clip(x, -65000, 65000).astype("<f2").tobytes())
            index[s].append({"night": p.stem, "weapon": weapon, "skill": skill, "seed": int(seed), "start": rows[s], "rows": len(x)})
            rows[s] += len(x)
        about = json.loads((big / "columns.json").read_text())
        for f in files.values():
            f.flush()
        (a.out / "about.json").write_text(json.dumps({**about, "version": a.version, "rows": rows, "nights": index}))
        print(f"{min(i + a.at_once, len(nights))}/{len(nights)} nights, hours {({k: round(v / 72000, 1) for k, v in rows.items()})}", flush=True)
    shutil.rmtree(big)


if __name__ == "__main__":
    main()
