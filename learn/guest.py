"""The card belongs to João's own trainings. This one takes little of it, and leaves while they need it."""

import time

import torch

MOST = 1300  # MB
SPARE = 400  # MB that always stay free for others


def free() -> int:
    return torch.cuda.mem_get_info()[0] >> 20


def card():
    while free() < MOST + SPARE:
        print(f"only {free()} MB free on the card, waiting", flush=True)
        time.sleep(30)
    torch.cuda.set_per_process_memory_fraction(MOST * 2**20 / torch.cuda.mem_get_info()[1])
    return torch.device("cuda")


def step_aside(nets, opts=()):
    """Call it often. If somebody else fills the card, everything moves to normal memory until there is room again."""
    if free() >= SPARE:
        return
    torch.cuda.empty_cache()
    if free() >= SPARE:
        return
    print(f"only {free()} MB free on the card, stepping aside", flush=True)

    def move(to):
        for n in nets:
            n.to(to)
            for p in n.parameters():
                p.grad = None
        for o in opts:
            for s in o.state.values():
                for k, v in s.items():
                    if torch.is_tensor(v):
                        s[k] = v.to(to)
        torch.cuda.empty_cache()

    move("cpu")
    while free() < MOST + SPARE:
        time.sleep(30)
    move("cuda")
    print("back on the card", flush=True)
