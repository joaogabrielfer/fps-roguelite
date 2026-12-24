#!/usr/bin/env bash
# Keeps the rules and numbers of this folder next to the recordings made with them, so those can become tables later,
# after the rules changed: scripts/keep-version.sh, and then
# save/recordings/versions/RULES/headless --root save/recordings/versions/RULES rows save/recordings --out DIR
cd "$(dirname "$0")/.." || exit 1
cargo build --profile playtest -p headless || exit 1
name=$(git rev-parse --short=10 HEAD)
to=save/recordings/versions/$name
mkdir -p "$to"
cp target/playtest/headless "$to/"
strip "$to/headless" 2>/dev/null
find data mods -type d -exec mkdir -p "$to/{}" \; 2>/dev/null
find data mods -name '*.toml' -exec cp --parents {} "$to/" \; 2>/dev/null
echo "$to"
