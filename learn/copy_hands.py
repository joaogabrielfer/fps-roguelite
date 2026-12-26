"""A rehearsal for step 2: how much play does it take to copy somebody's hands, and does the world model help?

There are no recordings of João yet, so the bot "human" stands in. The world models for this were trained without a single
night of that bot (`train.py --without human`), as a stranger who starts to play. Then a small head learns its hands from
10 minutes of its play, from 30, and so on, and is asked about nights it never saw.

    again     the hands do what they did a moment ago
    scratch   the same net, but it knows nothing before it sees these hands
    jepa, plain, both         the world model stays frozen, only the head learns
    jepa tuned, plain tuned   the world model may change too

With `--direct` the head also gets the table row and the last hands themselves, so a world model only has to add
something and can't lose anything. `head only` is then the same head without any world model.

This only asks "what do the hands do in the next twentieth of a second". Whether it plays alike is another question.
"""

import argparse
import copy
import json
import os
from pathlib import Path

import numpy as np
import torch
import torch.nn.functional as F
from torch import nn

from check import auc
from data import DO, HIST, Nights, stream
from guest import card, step_aside
from model import H, World, hands, scaled
from tables import WORK

SMOOTH = ["stick right", "stick ahead", "turn", "up and down"]
PRESS = {"jump": 4, "slide": 5, "attack": 6, "second": 7, "burn": 11}


def answers(w):
    d = hands(w[:, HIST - 1])
    return d[:, :4], (d[:, list(PRESS.values())] > 0.3).float()


def direct(w):
    me, e, _, b = scaled(w[:, HIST - 1])
    kinds = F.one_hot(w[:, HIST - 1, 58:237:15].long().clamp(0, 17), 18).float()
    return torch.cat([me, e.flatten(1), kinds.flatten(1), b.flatten(1), hands(w[:, HIST - 4 : HIST - 1]).flatten(1)], -1)


class Copier(nn.Module):
    def __init__(self, world, more=False, blind=False):
        super().__init__()
        self.world, self.more, self.blind = world, more, blind
        wide = H + (direct(torch.zeros(1, HIST, 280)).shape[-1] if more else 0)
        # No BatchNorm here: in 10 minutes of play some numbers never move, and then blow up on another night.
        self.norm = nn.LayerNorm(H)
        self.head = nn.Sequential(nn.Linear(wide, 256), nn.GELU(), nn.Linear(256, 4 + len(PRESS)))

    def forward(self, w, frozen):
        with torch.set_grad_enabled(self.training and not frozen):
            x = self.world.now(w)[0]
        x = self.norm(x.float()) * (not self.blind)
        y = self.head(torch.cat([x, direct(w)], -1) if self.more else x)
        return y[:, :4], y[:, 4:]


def miss(net, w, frozen):
    (s, p), (ws, wp) = net(w, frozen), answers(w)
    return F.smooth_l1_loss(s, ws) + 0.5 * F.binary_cross_entropy_with_logits(p, wp)


def scores(s, p, ws, wp):
    share = 1 - (s - ws).square().sum(0) / (ws - ws.mean(0)).square().sum(0)
    return {**dict(zip(SMOOTH, share.tolist())), **{k: auc(p[:, i], wp[:, i]) for i, k in enumerate(PRESS)}}


def main() -> None:
    a = argparse.ArgumentParser()
    a.add_argument("--data", type=Path, default=WORK / "bots")
    a.add_argument("--minutes", type=int, nargs="+", default=[10, 30, 120, 600])
    a.add_argument("--tries", type=int, default=2)
    a.add_argument("--steps", type=int, default=1200)
    a.add_argument("--direct", action="store_true")
    a.add_argument("--worlds", nargs="+", default=["jepa", "plain", "both"])
    a.add_argument("--out", type=Path, default=WORK / "copy.json")
    a = a.parse_args()
    os.nice(19)
    torch.set_num_threads(2)
    dev = card()
    who = lambda n: n["skill"] == "human"
    val, test = Nights(a.data, "val", who), Nights(a.data, "test", who)
    # Only what is before the hands, in 16-bit numbers, so it stays small.
    keep = lambda nights, n, seed, stay: [w[:, :HIST].half() for w in stream(nights, n, 512, "cpu", seed, stay=stay)]
    held = {"val": keep(val, 16, 21, 16), "test": keep(test, 60, 22, 20)}
    truth = [torch.cat(v) for v in zip(*(answers(w.float()) for w in held["test"]))]
    before = torch.cat([hands(w[:, HIST - 2].float()) for w in held["test"]])
    out = {"again": scores(before[:, :4], before[:, list(PRESS.values())], *truth), "runs": []}
    print("again", {k: round(v, 3) for k, v in out["again"].items()}, flush=True)

    def score(net, frozen):
        net.eval()
        with torch.no_grad(), torch.autocast("cuda", torch.bfloat16):
            got = [net(w.to(dev).float(), frozen) for w in held["test"]]
        return scores(*(torch.cat(v).float().cpu() for v in zip(*got)), *truth)

    ways = ["scratch", *(["head only"] if a.direct else []), *a.worlds, *(f"{w} tuned" for w in a.worlds)]
    for t in range(a.tries):
        everything = Nights(a.data, "train", who)
        order = np.random.default_rng(t).permutation(len(everything.nights))
        for minutes in a.minutes:
            few, got = copy.copy(everything), 0
            few.nights = []
            for i in order:
                # The last night is cut, so 10 minutes are 10 minutes.
                n = dict(everything.nights[i])
                n["rows"] = min(n["rows"], minutes * 1200 - got)
                if n["rows"] > 200:
                    few.nights.append(n)
                got += n["rows"]
                if got >= minutes * 1200:
                    break
            for way in ways:
                torch.manual_seed(t)
                world = World("jepa")
                if way not in ("scratch", "head only"):
                    saved = torch.load(WORK / "models" / f"{way.split()[0]}-stranger.pt", map_location="cpu")
                    world = World(saved["goal"])
                    world.load_state_dict(saved["net"])
                frozen = way != "scratch" and "tuned" not in way
                net = Copier(world, a.direct, way == "head only").to(dev)
                net.world.requires_grad_(not frozen)
                groups = [{"params": [*net.head.parameters(), *net.norm.parameters()], "lr": 1e-3}]
                if not frozen:
                    groups.append({"params": [p for m in (net.world.encoder, net.world.memory) for p in m.parameters()], "lr": 6e-4 if way == "scratch" else 1e-4})
                opt = torch.optim.AdamW(groups, weight_decay=1e-2)
                plan = torch.optim.lr_scheduler.CosineAnnealingLR(opt, a.steps)
                best = (float("inf"), None, 0)
                for s, w in enumerate(stream(few, a.steps, 128 if not frozen else 256, dev, t, pieces=60, stay=250)):
                    if s % 10 == 0:
                        step_aside([net], [opt])
                    net.train()
                    if frozen:
                        net.world.eval()
                    with torch.autocast("cuda", torch.bfloat16):
                        loss = miss(net, w, frozen)
                    opt.zero_grad(set_to_none=True)
                    loss.backward()
                    torch.nn.utils.clip_grad_norm_(net.parameters(), 1.0)
                    opt.step()
                    plan.step()
                    if (s + 1) % 150 == 0:
                        net.eval()
                        with torch.no_grad(), torch.autocast("cuda", torch.bfloat16):
                            v = sum(miss(net, w.to(dev).float(), frozen).item() for w in held["val"]) / len(held["val"])
                        if v < best[0]:
                            best = (v, {k: p.detach().cpu().clone() for k, p in net.state_dict().items()}, s + 1)
                net.load_state_dict(best[1])
                r = score(net, frozen)
                out["runs"].append({"try": t, "minutes": minutes, "way": way, "nights": len(few.nights), "val": best[0], "best_step": best[2], "test": r})
                a.out.write_text(json.dumps(out))
                print(t, f"{minutes:4} min {way:12} val {best[0]:.4f} at {best[2]:4}", {k: round(v, 3) for k, v in r.items()}, flush=True)


if __name__ == "__main__":
    main()
