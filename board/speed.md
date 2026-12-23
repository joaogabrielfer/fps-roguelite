# How fast it runs

The goal: **150 fps in every scene, also with 250 people,** on the laptop below. New results go on top.

## 2026-12-23, laptop, after the speed work

As João told it, without the full table: **94 fps with 250 people** (34 before), over 150 everywhere else. So only the 250 people are still under the goal.

## The game was slow on the laptop and the benchmark wasn't

About 10 fps in the game, smooth in the benchmark. Four times a second the game looked at every file in `data/` and `mods/` (over 500) to see if one was edited, and the picture waited for that. The benchmark doesn't look. With files made slower here on purpose:

| each file takes | before | after |
|---|---|---|
| nothing extra | 821 fps | 857 |
| 0.2 ms | 381, and stops for 0.15 s all the time | 870 |
| 0.5 ms | 3 | |
| 1 ms | | 844 |

Slow like that is normal in Windows for a folder inside WSL, or with an antivirus. Now it looks on the side, and nothing waits for it.
Also, the fps in the corner could never say less than 10. Now it can.
**Confirmed by João on the laptop (2026-12-22): fine now.** To see it again: "Copy report" in the menu, after playing. It now has a line "while playing" that says where the time goes. `game --really 20` prints the same.

Still there: going into a street before it's ready stops the picture for a moment (0.26 s here, 1.4 s on two cores). Only when you're faster than the preparation.

## 2026-12-23, `2446c33`, laptop (before any work on speed)

Intel UHD Graphics, Core i3-1315U, window 1536x864, drawn 540 high, Windows.

| Scene | fps | slowest 1% | worst picture | the game itself | of that, rules |
|---|---|---|---|---|---|
| An empty street | 126 | 33 | 33.61 ms | 7.52 ms | 0.02 ms |
| A normal fight, 25 people | 100 | 56 | 32.06 ms | 9.54 ms | 0.07 ms |
| A crowd, 80 people | 59 | 43 | 23.58 ms | 16.56 ms | 0.30 ms |
| Stress test, 250 people | 34 | 25 | 39.33 ms | 28.61 ms | 2.07 ms |
| Under water, in hard rain | 80 | 62 | 16.69 ms | 12.01 ms | 0.09 ms |
| Choosing a mask | 80 | 65 | 16.32 ms | 12.36 ms | 0.00 ms |

Water and reflections 1.77 ms, rain 0.30, glow around lights 0.89, dirt 0.42, grain 0.50.

What it says: 150 fps is 6.7 ms for everything. The empty street alone takes 7.9, so the street has to get cheaper too.
Each person costs about 0.1 ms, and has to come down to about 0.015. The rules need 2 ms with 250 people, which is also too much.

## Desktop, 23 December

RTX 3050 and i5-12400F, 1536x864, before and after the speed work. Another program used the graphics card at the same time, so they are only roughly right. The last column is after the houses for doors were added, with that program busier.

| | before | after | with houses |
|---|---|---|---|
| An empty street | 587 | 983 | 544 |
| 25 people | 452 | 876 | 447 |
| 80 people | 300 | 615 | 303 |
| 250 people | 176 | 382 | 210 |
| Under water | 384 | 710 | 318 |
| Choosing | 272 | 553 | 339 |

To do: run it again while nothing else uses the graphics card, to know whether the houses cost that much. And on the laptop.
