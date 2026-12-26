"""Asks every model the same questions on nights that nobody trained on.

    average           always says the average. This is where "share explained" is 0
    nothing changes   everything stays as it is now
    straight on       everybody keeps their speed, the view turns as the hands turned it
    raw               a small net that gets the table row and the hands to come, no learnt encoder
    untrained         the world model before any training
    plain, jepa       the trained world models. They stay frozen

The last four get the same small reader (one hidden layer), trained the same way on the training nights. All of them
know what the hands do until then, because otherwise most of the future is just where the view turns to.
"""

import argparse
import json
import os
from pathlib import Path

import numpy as np
import torch
import torch.nn.functional as F
from torch import nn

from data import AHEAD, DO, EVENTS, FACTS, HIST, Nights, asked, facts, goes_on_straight, nothing_changes, stream, windows
from guest import card, step_aside
from model import H, World, hands, scaled
from tables import WORK

NF, NE, NA = len(FACTS), len(EVENTS), len(AHEAD)


def raw(w):
    me, e, _, b = scaled(w[:, HIST - 1])
    d = hands(w[:, HIST - 1 : HIST - 1 + AHEAD[-1]])
    kinds = F.one_hot(w[:, HIST - 1, 58:237:15].long().clamp(0, 17), 18).float()
    x = torch.cat([me, e.flatten(1), kinds.flatten(1), b.flatten(1)], -1)
    out = []
    for h in AHEAD:
        # The hands in five pieces, and all of it together.
        parts = d[:, :h].unflatten(1, (5, h // 5)).mean(2).flatten(1)
        out.append(torch.cat([x, parts, d[:, :h].sum(1) / 10], -1))
    return torch.stack(out, 1)


class Reader(nn.Module):
    """From what a model gives for each time ahead to the facts and events at that time."""

    def __init__(self, wide):
        super().__init__()
        self.norm = nn.BatchNorm1d(wide)
        self.nets = nn.ModuleList(nn.Sequential(nn.Linear(wide, 256), nn.GELU(), nn.Linear(256, NF + NE)) for _ in AHEAD)

    def forward(self, x):
        x = self.norm(x.flatten(0, 1).float()).view_as(x)
        y = torch.stack([n(x[:, i]) for i, n in enumerate(self.nets)], 1)
        return y[..., :NF], y[..., NF:]


def auc(score, yes):
    """How often a moment before it happens gets a higher score than one before it doesn't. Ties count half."""
    yes = yes.bool()
    if yes.all() or not yes.any():
        return float("nan")
    _, inv, n = torch.unique(score, return_inverse=True, return_counts=True)
    rank = (n.cumsum(0) - (n - 1) / 2)[inv].double()
    p, q = yes.sum().item(), (~yes).sum().item()
    return (rank[yes].sum().item() - p * (p + 1) / 2) / (p * q)


def share(got, want, there, mean):
    """How much of what moves about it explains: 1 is perfect, 0 is no better than saying the average."""
    miss = ((got - want).square() * there).sum((0,))
    return 1 - miss / ((want - mean).square() * there).sum((0,)).clamp(min=1e-9)


def main() -> None:
    a = argparse.ArgumentParser()
    a.add_argument("models", nargs="+", help="names in ~/.cache/fps-learn/models")
    a.add_argument("--data", type=Path, default=WORK / "bots")
    a.add_argument("--split", default="test", help="`val` to choose between tries, `test` only for the end")
    a.add_argument("--steps", type=int, default=3000)
    a.add_argument("--test", type=int, default=60000, help="moments to ask about")
    a.add_argument("--out", type=Path, default=WORK / "check.json")
    a = a.parse_args()
    os.nice(19)
    torch.set_num_threads(2)
    dev = card()
    torch.manual_seed(0)
    train, test = Nights(a.data, "train"), Nights(a.data, a.split)

    feats = {"raw": raw}
    nets = {}
    for name in ["untrained", *a.models]:
        net = World("jepa").to(dev)
        if name == "untrained":
            # Its BatchNorm has to know the numbers, or it would be broken and not only untrained.
            with torch.no_grad():
                for w in stream(train, 50, 256, dev, 5):
                    net.encoder(w[:, :HIST])
        else:
            saved = torch.load(WORK / "models" / f"{name}.pt")
            net = World(saved["goal"]).to(dev)
            net.load_state_dict(saved["net"])
        nets[name] = net.eval().requires_grad_(False)
        feats[name] = net

    # What is normal, from training nights, to give every fact the same weight.
    some = torch.cat([torch.stack([f, there.float()]) for w in stream(train, 40, 512, dev, 7, stay=20) for f, there, _ in [asked(w)]], 1)
    n = some[1].sum((0, 1))
    mean = (some[0] * some[1]).sum((0, 1)) / n
    std = (((some[0] - mean).square() * some[1]).sum((0, 1)) / n).sqrt()

    readers = {k: Reader(H if k != "raw" else raw(torch.zeros(2, HIST + AHEAD[-1], 280, device=dev)).shape[-1]).to(dev) for k in feats}
    # And what z knows about its own moment, with nothing but one straight line for each fact.
    lines = {k: nn.Linear(128, NF).to(dev) for k in nets}
    opt = torch.optim.AdamW([p for r in [*readers.values(), *lines.values()] for p in r.parameters()], 1e-3, weight_decay=1e-3)
    plan = torch.optim.lr_scheduler.CosineAnnealingLR(opt, a.steps)
    for s, w in enumerate(stream(train, a.steps, 512, dev, 11, stay=200)):
        if s % 10 == 0:
            step_aside([*nets.values(), *readers.values(), *lines.values()], [opt])
        f, there, ev = asked(w)
        want = (f - mean) / std
        f0, there0 = facts(w[:, HIST - 1])
        loss = 0
        for k, feat in feats.items():
            with torch.no_grad(), torch.autocast("cuda", torch.bfloat16):
                x = feat(w).float()
            gf, ge = readers[k](x)
            loss = loss + ((gf - want).square() * there).mean() + F.binary_cross_entropy_with_logits(ge, ev)
            if k in nets:
                with torch.no_grad(), torch.autocast("cuda", torch.bfloat16):
                    z = nets[k].encoder(w[:, HIST - 1]).float()
                loss = loss + ((lines[k](z) - (f0 - mean) / std).square() * there0).mean()
        opt.zero_grad(set_to_none=True)
        loss.backward()
        opt.step()
        plan.step()
        if (s + 1) % 1000 == 0:
            print(s + 1, round(loss.item(), 3), flush=True)

    # The test nights, the same moments for everybody.
    for r in [*readers.values(), *lines.values()]:
        r.eval()
    got = {k: ([], []) for k in ["nothing changes", "straight on", *feats]}
    want, zs, now, lined, night = ([], [], []), {k: [] for k in nets}, ([], []), {k: [] for k in nets}, []
    g = torch.Generator().manual_seed(3)
    per = a.test / sum(n["rows"] for n in test.nights)
    with torch.no_grad(), torch.autocast("cuda", torch.bfloat16):
        for i, n in enumerate(test.nights):
            rows, starts = test.load([(n["start"], n["rows"])])
            pick = starts[torch.randint(len(starts), (max(8, int(per * n["rows"])),), generator=g)]
            for part in pick.split(512):
                w = windows(rows, part, dev)
                for lst, v in zip(want, asked(w)):
                    lst.append(v)
                for lst, v in zip(now, facts(w[:, HIST - 1])):
                    lst.append(v)
                for k, f in (("nothing changes", nothing_changes), ("straight on", goes_on_straight)):
                    for lst, v in zip(got[k], f(w)):
                        lst.append(v)
                for k, feat in feats.items():
                    gf, ge = readers[k](feat(w).float())
                    got[k][0].append(gf.float() * std + mean)
                    got[k][1].append(ge.float())
                    if k in nets:
                        z = nets[k].encoder(w[:, HIST - 1]).float()
                        zs[k].append(z)
                        lined[k].append(lines[k](z).float() * std + mean)
                night += [i] * len(part)
    want, now = [torch.cat(v) for v in want], [torch.cat(v) for v in now]
    night = torch.tensor(night, device=dev)
    # Averages of the test moments themselves, so nobody is helped or hurt by another mix of nights.
    level = (want[0] * want[1]).sum(0) / want[1].sum(0)
    out = {"hours": {"train": train.hours(), "test": test.hours()}, "nights": {"train": len(train.nights), "test": len(test.nights)},
           "moments": len(night), "ahead": [h / 20 for h in AHEAD], "facts": FACTS, "events": EVENTS,
           "how_often": want[2].mean(0).tolist(), "models": {}}
    rng = np.random.default_rng(0)
    draws = [np.bincount(rng.integers(len(test.nights), size=len(test.nights)), minlength=len(test.nights)) for _ in range(200)]
    for k, (f, e) in got.items():
        f, e = torch.cat(f), torch.cat(e)
        s = share(f, want[0], want[1], level)
        miss = ((f - want[0]).square() * want[1])
        # Each night's sums, to draw nights again and see how much luck is in the average.
        by = lambda v: torch.zeros(len(test.nights), *v.shape[1:], device=dev).index_add_(0, night, v)
        m, v = by(miss).cpu().numpy(), by((want[0] - level).square() * want[1]).cpu().numpy()
        again = [(1 - np.tensordot(d, m, 1) / np.tensordot(d, v, 1)).mean(-1) for d in draws]
        out["models"][k] = {"share": s.tolist(), "again": np.array(again).tolist(),
                            "auc": [[auc(e[:, h, j], want[2][:, h, j]) for j in range(NE)] for h in range(NA)]}
    out["z"] = {}
    for k in nets:
        z = torch.cat(zs[k])
        c = z - z.mean(0)
        ev = torch.linalg.eigvalsh(c.T @ c / len(z)).clamp(min=0)
        p = ev / ev.sum()
        means = torch.stack([z[night == i].mean(0) for i in range(len(test.nights)) if (night == i).any()])
        out["z"][k] = {"std_smallest": z.std(0).min().item(), "std_mean": z.std(0).mean().item(), "std_all": sorted(z.std(0).tolist()),
                       "directions": (-(p * (p + 1e-12).log()).sum()).exp().item(), "directions_strict": (1 / p.square().sum()).item(),
                       "same_all_night": (means.var(0).sum() / z.var(0).sum()).item(),
                       "now": share(torch.cat(lined[k]), now[0], now[1], (now[0] * now[1]).sum(0) / now[1].sum(0)).tolist()}
    a.out.write_text(json.dumps(out))
    print(f"\n{'share explained':18}" + "".join(f"{h:>8.2f}s" for h in out["ahead"]) + "   " + "  ".join(f"{e[4:]:>22}" for e in EVENTS))
    for k, v in out["models"].items():
        print(f"{k:18}" + "".join(f"{np.mean(s):9.3f}" for s in v["share"]) + "   " + "  ".join("/".join(f"{v['auc'][h][j]:.3f}" for h in range(NA)).rjust(22) for j in range(NE)))
    print()
    for i, f in enumerate(FACTS):
        print(f"{f:22}" + "  ".join(f"{k[:9]}:" + "/".join(f"{v['share'][h][i]:.2f}" for h in range(NA)) for k, v in out["models"].items()))
    print()
    for k, v in out["z"].items():
        print(k, {x: round(y, 3) for x, y in v.items() if isinstance(y, float)}, "now", [round(q, 2) for q in v["now"]])


if __name__ == "__main__":
    main()
