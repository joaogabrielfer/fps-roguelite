#!/usr/bin/env bash
# A picture of the game without a window or sound: scripts/pic.sh OUT.png --size 1920x1080 --run whip --room 2 ...
# All options are in `game --help`. T=2 is the second of the picture.
out=$(realpath -m "$1"); shift
cd "$(dirname "$0")/.." || exit 1
id=$(pactl load-module module-null-sink sink_name=fpsquiet 2>/dev/null)
PULSE_SINK=fpsquiet timeout 70 gamescope --backend headless -W 1280 -H 720 -- target/release/game --size 1280x720 --shot "${T:-2}:$out" "$@" </dev/null 2>&1 | grep -i "^--\|missing\|wants\|panicked\|error:" | head -3
[ -n "$id" ] && pactl unload-module "$id"
