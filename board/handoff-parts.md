# Weapon parts and hands: what is missing

1. One-handed animations (throw, spin, breech reload with flying shells, idle, candle hand). Nothing is there but the ground for them: `opens`, `spins` and `Hold::open` are read and not used yet, and `shell.obj` waits.
2. Not looked at yet: every part in your hand during a shot, a reload and a slide, you from outside, narrow windows, and the draw speed.
3. The hands test measures hands against the weapon and the weapon against your body. Not arms and sleeves, nor the masks on your belt.
4. The close-ups `fine_PART.mask` for single parts and `hook` were not baked again (`tools/models/fine.py -- cpu NAMES`): their metal is still pink.
5. Hardcoded still: the place names "Tip" and "Cord", and the moves of a shot and a reload in `view/hand.rs`.
