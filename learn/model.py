"""The small world model: an encoder that makes 128 numbers of a moment, and a predictor that rolls them forward.

    moment (table row) --encoder--> z          for each of the last 16 rows
    z and hands so far --memory--> what is going on now
    what is going on + the hands to come --predictor--> z in 0.25, 1 and 2 seconds

`jepa`   it has to guess the encoder's own z of that later moment. SIGReg (LeJEPA, LeWorldModel) keeps z spread out like
         a round cloud, because the easiest z to guess is one that is always the same.
`plain`  the same net without the JEPA part: it has to guess the numbers in the later table row themselves.
`both`   the two together, from the same state.
"""

import torch
import torch.nn.functional as F
from torch import nn

from data import AHEAD, BALLS, DO, ENEMIES, GUESS, HIST, KINDS, ME

D, Z, H = 128, 128, 256


def soft(x, at):
    return torch.sign(x) * torch.log1p(x.abs() / at)


def scaled(x):
    """Table rows to numbers of about -2 to 2. Returns me, enemies, kinds, balls."""
    me = x[..., ME].clone()
    me[..., 0:3] /= 8
    me[..., 8] = soft(me[..., 8], 1)
    me[..., [15, 16]] /= 8
    me[..., [23, 24]] = soft(me[..., [23, 24]], 5)
    me[..., 26] = soft(me[..., 26], 4)
    me[..., [27, 28, 29, 31, 32]] /= 15
    me[..., 33:49] = soft(me[..., 33:49], 4)
    me[..., 49:57] = soft(me[..., 49:57], 2)
    e = x[..., ENEMIES].unflatten(-1, (12, 15))
    kind = e[..., 1].long().clamp(0, KINDS - 1)
    e = torch.cat([e[..., :1], e[..., 2:5] / 10, soft(e[..., 2:5], 1), e[..., 5:8] / 8, e[..., 8:9], soft(e[..., 9:10], 20) / 2, e[..., 10:]], -1)
    b = x[..., BALLS].unflatten(-1, (4, 7))
    b = torch.cat([b[..., :1], (b[..., 1:4] / 10).clamp(-4, 4), b[..., 4:] / 10], -1)
    return me, e, kind, b


def hands(x):
    d = x[..., DO].clone()
    d[..., 2] *= 4
    d[..., 3] *= 8
    return d


class Encoder(nn.Module):
    """One token for the player and the walls, one for each enemy, one for each ball. The player's token looks at the others."""

    def __init__(self, layers=2):
        super().__init__()
        self.kind = nn.Embedding(KINDS, 16)
        self.me = nn.Sequential(nn.Linear(57, D), nn.GELU(), nn.Linear(D, D))
        self.enemy = nn.Sequential(nn.Linear(17 + 16, D), nn.GELU(), nn.Linear(D, D))
        self.ball = nn.Sequential(nn.Linear(7, D), nn.GELU(), nn.Linear(D, D))
        self.mix = nn.ModuleList(nn.TransformerEncoderLayer(D, 4, 2 * D, 0.0, "gelu", batch_first=True, norm_first=True) for _ in range(layers))
        # LayerNorm at the end would hold z on a ball that SIGReg can't make round, so BatchNorm, as in LeWorldModel.
        self.out = nn.Sequential(nn.LayerNorm(D), nn.Linear(D, 2 * D), nn.BatchNorm1d(2 * D), nn.GELU(), nn.Linear(2 * D, Z))

    def forward(self, x):
        lead = x.shape[:-1]
        me, e, kind, b = scaled(x.flatten(0, -2))
        t = torch.cat([self.me(me)[:, None], self.enemy(torch.cat([e, self.kind(kind)], -1)), self.ball(b)], 1)
        gone = torch.cat([torch.zeros_like(me[:, :1]), 1 - e[..., 0], 1 - b[..., 0]], 1) > 0.5
        for m in self.mix:
            t = m(t, src_key_padding_mask=gone)
        return self.out(t[:, 0]).unflatten(0, lead)


class World(nn.Module):
    def __init__(self, goal: str, much=0.09):
        super().__init__()
        self.goal, self.much = goal, much  # how much being round counts
        self.encoder = Encoder()
        self.memory = nn.GRU(Z + 12, H, batch_first=True)
        self.roll = nn.GRU(12, H, batch_first=True)
        guess = lambda n: nn.Sequential(nn.Linear(H, 2 * H), nn.GELU(), nn.Linear(2 * H, n))
        self.guess_z = guess(Z) if goal != "plain" else None
        self.guess_row = guess(57 + 12 * 17 + 4 * 7) if goal != "jepa" else None

    def now(self, w, z=None):
        """What is going on in the last row it may look at. The hands of that row are not known yet."""
        x = w[:, :HIST]
        z = self.encoder(x) if z is None else z
        d = hands(x)
        before = torch.cat([torch.zeros_like(d[:, :1]), d[:, :-1]], 1)
        return self.memory(torch.cat([z, before], -1))[1]

    def ahead(self, w, state, when=AHEAD):
        """The predictor's own state at each time ahead, given the hands until then."""
        d = hands(w[:, HIST - 1 : HIST - 1 + when[-1]])
        return self.roll(d, state)[0][:, [h - 1 for h in when]]

    def forward(self, w):
        return self.ahead(w, self.now(w))

    def loss(self, w, sig):
        later = [HIST - 1 + h for h in GUESS]
        total, parts = 0, {}
        if self.guess_z:
            z = self.encoder(torch.cat([w[:, :HIST], w[:, later]], 1))
            state = self.ahead(w, self.now(w, z[:, :HIST]), GUESS)
            each = (self.guess_z(state) - z[:, HIST:]).square().mean((0, 2))
            round_ = sig(z.float().transpose(0, 1))
            total = total + each.mean() + self.much * round_
            parts |= {"round": round_, "std": z.std((0, 1)).mean()} | {f"miss {h / 20:.2f}s": m for h, m in zip(GUESS, each)}
        else:
            state = self.ahead(w, self.now(w), GUESS)
        if self.guess_row:
            g = self.guess_row(state)
            me, e, _, b = scaled(w[:, later])
            ge, gb = g[..., 57:261].unflatten(-1, (12, 17)), g[..., 261:].unflatten(-1, (4, 7))
            me_miss = F.mse_loss(g[..., :57], me)
            # Whether somebody is there always counts, the rest only if they are.
            some = lambda got, want: F.mse_loss(got[..., 0], want[..., 0]) + ((got - want)[..., 1:].square() * want[..., :1]).sum() / (want[..., 0].sum() * (want.shape[-1] - 1) + 1)
            e_miss, b_miss = some(ge, e), some(gb, b)
            total = total + me_miss + e_miss + 0.3 * b_miss
            parts |= {"me": me_miss, "enemies": e_miss, "balls": b_miss}
        return total, parts


class SIGReg(nn.Module):
    """Looks at z from random sides and compares each view with a bell curve (LeWorldModel's module.py, fewer sides)."""

    def __init__(self, knots=17, sides=256):
        super().__init__()
        self.sides = sides
        t = torch.linspace(0, 3, knots)
        w = torch.full((knots,), 2 * 3 / (knots - 1))
        w[[0, -1]] /= 2
        bell = torch.exp(-t.square() / 2)
        self.register_buffer("t", t)
        self.register_buffer("bell", bell)
        self.register_buffer("w", w * bell)

    def forward(self, z):  # T x B x Z
        a = torch.randn(z.shape[-1], self.sides, device=z.device)
        x = (z @ (a / a.norm(dim=0))).unsqueeze(-1) * self.t
        off = (x.cos().mean(1) - self.bell).square() + x.sin().mean(1).square()
        return ((off @ self.w) * z.shape[1]).mean()
