"""Trains one world model. `python learn/train.py jepa`, `plain` or `both`."""

import argparse
import json
import math
import os
import time
from pathlib import Path

import torch

from data import Nights, stream
from guest import card, step_aside
from model import SIGReg, World
from tables import WORK


def main() -> None:
    a = argparse.ArgumentParser()
    a.add_argument("goal", choices=["jepa", "plain", "both"])
    a.add_argument("--data", type=Path, default=WORK / "bots")
    a.add_argument("--name")
    a.add_argument("--without", help="leave out the nights of this bot, so it can stand in for a new player")
    a.add_argument("--steps", type=int, default=6000)
    a.add_argument("--batch", type=int, default=144)
    a.add_argument("--lr", type=float, default=6e-4)
    a.add_argument("--round", type=float, default=0.09, help="how much it counts that z is spread out")
    a.add_argument("--seed", type=int, default=0)
    a = a.parse_args()
    os.nice(19)
    torch.set_num_threads(2)
    torch.manual_seed(a.seed)
    torch.set_float32_matmul_precision("high")
    dev = card()
    only = lambda n: n["skill"] != a.without
    train, val = Nights(a.data, "train", only), Nights(a.data, "val", only)
    net, sig = World(a.goal, a.round).to(dev), SIGReg().to(dev)
    size = sum(p.numel() for p in net.parameters())
    print(f"{a.goal}: {size / 1e6:.2f}M numbers to learn, {len(train.nights)} nights, {train.hours():.1f} hours", flush=True)
    opt = torch.optim.AdamW(net.parameters(), a.lr, weight_decay=1e-3, fused=True)
    warm = 500
    plan = torch.optim.lr_scheduler.LambdaLR(opt, lambda s: min((s + 1) / warm, 0.5 + 0.5 * math.cos(math.pi * min(1, s / a.steps))))
    sums, t0, log = {}, time.time(), []

    def check():
        net.eval()
        got = {}
        with torch.no_grad(), torch.autocast("cuda", torch.bfloat16):
            for w in stream(val, 40, a.batch, dev, seed=1):
                for k, v in net.loss(w, sig)[1].items():
                    got[k] = got.get(k, 0) + v.item() / 40
        net.train()
        return got

    for s, w in enumerate(stream(train, a.steps, a.batch, dev, a.seed)):
        if s % 10 == 0:
            step_aside([net, sig], [opt])
        with torch.autocast("cuda", torch.bfloat16):
            loss, parts = net.loss(w, sig)
        opt.zero_grad(set_to_none=True)
        loss.backward()
        torch.nn.utils.clip_grad_norm_(net.parameters(), 1.0)
        opt.step()
        plan.step()
        if s % 50 == 0:
            for k, v in parts.items():
                sums.setdefault(k, []).append(v.item())
        if (s + 1) % 1000 == 0 or s == 99:
            seen = {k: round(sum(v) / len(v), 3) for k, v in sums.items()}
            unseen = {k: round(v, 3) for k, v in check().items()}
            log.append({"step": s + 1, "seconds": round(time.time() - t0), "seen": seen, "unseen": unseen})
            print(log[-1], f"{torch.cuda.max_memory_allocated() / 1e6:.0f} MB", flush=True)
            sums = {}
    # BatchNorm remembers the last batches best. Let it see everything once more, evenly.
    for m in net.modules():
        if isinstance(m, torch.nn.BatchNorm1d):
            m.reset_running_stats()
            m.momentum = None
    with torch.no_grad(), torch.autocast("cuda", torch.bfloat16):
        for w in stream(train, 300, a.batch, dev, a.seed + 1000, stay=60):
            net.loss(w, sig)
    log.append({"step": a.steps, "seconds": round(time.time() - t0), "unseen": check()})
    print(log[-1], flush=True)
    out = WORK / "models"
    out.mkdir(exist_ok=True)
    name = a.name or a.goal
    torch.save({"net": net.state_dict(), "goal": a.goal, "args": {k: str(v) for k, v in vars(a).items()}, "log": log}, out / f"{name}.pt")


if __name__ == "__main__":
    main()
