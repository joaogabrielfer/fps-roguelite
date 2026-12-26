"""Windows out of the packed tables, and the plain facts that every model is asked about."""

import json
from pathlib import Path

import numpy as np
import torch

HIST = 16  # rows it looks back, 0.8 s
AHEAD = (5, 20, 40)  # rows it looks ahead: 0.25, 1 and 2 s
GUESS = (1, 2, 5, 20, 40)  # and what it practises on. In a twentieth of a second even the fast things can be guessed
WINDOW = HIST + AHEAD[-1]
ME, ENEMIES, BALLS, DO, GOT = slice(0, 57), slice(57, 237), slice(237, 265), slice(265, 277), slice(277, 280)
ROOM = 23
KINDS = 18


class Nights:
    def __init__(self, folder: Path, split: str, only=lambda night: True):
        about = json.loads((folder / "about.json").read_text())
        self.names = about["columns"]
        self.table = np.memmap(folder / f"{split}.f16", "<f2", "r").reshape(-1, len(self.names))
        self.nights = [n for n in about["nights"][split] if n["rows"] > WINDOW and only(n)]

    def hours(self) -> float:
        return sum(n["rows"] for n in self.nights) / 72000

    def load(self, pieces):
        """The rows of these pieces (first row, how many), and every row where a whole window in one room starts."""
        rows, starts, at = [], [], 0
        for first, many in pieces:
            x = np.array(self.table[first : first + many])
            # Going to another street is a jump in time and place.
            new = np.concatenate([[0], np.cumsum(x[1:, ROOM] != x[:-1, ROOM])])
            starts.append(np.flatnonzero(new[: len(x) - WINDOW] == new[WINDOW:]) + at)
            rows.append(x)
            at += len(x)
        return torch.from_numpy(np.concatenate(rows)), torch.from_numpy(np.concatenate(starts))


def windows(rows, starts, device):
    """B x WINDOW x columns, as real numbers."""
    return rows[starts[:, None] + torch.arange(WINDOW)].to(device).float()


def stream(data: Nights, steps: int, batch: int, device, seed: int, pieces: int = 240, long: int = 1200, stay: int = 250):
    """Batches from 240 minutes of play at a time, from as many nights as there are. With only a few nights the batches
    would be too alike. They stay in normal memory, because the card is shared with João's own trainings."""
    rng, g = np.random.default_rng(seed), torch.Generator().manual_seed(seed)
    many = np.array([v["rows"] for v in data.nights])
    for i in range(steps):
        if i % stay == 0:
            some = [data.nights[j] for j in rng.choice(len(many), pieces, p=many / many.sum())]
            rows, starts = data.load([(n["start"] + int(rng.integers(max(1, n["rows"] - long))), min(long, n["rows"])) for n in some])
        yield windows(rows, starts[torch.randint(len(starts), (batch,), generator=g)], device)


# What is asked about a moment. Every number is what stands in the table, only cut off where it gets silly.
FACTS = ["speed right", "speed up", "speed ahead", "height above ground", "health", "candle", "enemies alive", "wall ahead",
         "nearest enemy right", "nearest enemy up", "nearest enemy ahead"]
EVENTS = ["you hit somebody", "you kill somebody", "you get hurt"]


def facts(x):
    """... x columns to ... x 11, and which of them exist."""
    e = x[..., 57:72]
    f = torch.stack([x[..., 0], x[..., 1], x[..., 2], x[..., 8].clamp(max=10), x[..., 9], x[..., 10], x[..., 26].clamp(min=0).log1p(),
                     x[..., 33], e[..., 2], e[..., 3], e[..., 4]], -1)
    there = torch.ones_like(f, dtype=torch.bool)
    there[..., 8:] = (e[..., 0] > 0.5)[..., None]
    return f, there


def asked(w):
    """The answers for a batch of windows: facts at each time ahead, and whether each event happens on the way there."""
    now = HIST - 1
    f, there = facts(w[:, [now + h for h in AHEAD]])
    ev = torch.stack([w[:, now : now + h, GOT].sum(1) > 0 for h in AHEAD], 1).float()
    return f, there, ev


def nothing_changes(w):
    """Everything stays as it is, and what happened just now happens again."""
    now = HIST - 1
    f, _ = facts(w[:, now])
    ev = torch.stack([w[:, max(0, now - h) : now, GOT].sum(1) for h in AHEAD], 1)
    return f[:, None].expand(-1, len(AHEAD), -1), ev


def goes_on_straight(w):
    """Everybody keeps their speed, the view turns the way the hands turned it. Nobody stops at a wall."""
    now = HIST - 1
    x = w[:, now]
    f, ev = nothing_changes(w)
    f = f.clone()
    names_turn = DO.start + 2
    for k, h in enumerate(AHEAD):
        t = h / 20
        a = w[:, now : now + h, names_turn].sum(1)  # to the left, seen from above
        c, s = a.cos(), a.sin()
        turn = lambda r, u: (r * c + u * s, u * c - r * s)
        f[:, k, 0], f[:, k, 2] = turn(x[:, 0], x[:, 2])
        e = x[:, 57:72]
        right, ahead = e[:, 2] + (e[:, 5] - x[:, 0]) * t, e[:, 4] + (e[:, 7] - x[:, 2]) * t
        f[:, k, 8], f[:, k, 10] = turn(right, ahead)
    return f, ev
