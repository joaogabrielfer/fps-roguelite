#!/usr/bin/env bash
# Films a recorded run without a window or sound on the computer: film.sh LIST OUT WxH BLUR game-options...
# LIST is for `game --film`. BLUR pictures are laid over each other for each one of the film. Gives OUT.mp4, OUT.f32 and OUT.txt.
list=$(realpath "$1"); out=$(realpath -m "$2"); size=$3; blur=$4; shift 4
cd "$(dirname "$0")/../.." || exit 1
rm -f "$out.rgb"; mkfifo "$out.rgb"
mix=""; [ "$blur" -gt 1 ] && mix="-vf tmix=frames=$blur,select='eq(mod(n,$blur),$((blur-1)))',setpts=N/60/TB"
ffmpeg -v error -y -f rawvideo -pix_fmt rgb24 -s "$size" -r 60 -i "$out.rgb" $mix -r 60 -c:v libx264 -preset veryfast -crf 11 -pix_fmt yuv420p "$out.mp4" &
id=$(pactl load-module module-null-sink sink_name=fpsquiet 2>/dev/null)
PULSE_SINK=fpsquiet gamescope --backend headless -W 1280 -H 720 -- target/release/game --size "$size" --film "$list:$out" "$@" </dev/null >"$out.txt" 2>"$out.err"
[ -n "$id" ] && pactl unload-module "$id"
wait; rm -f "$out.rgb"; grep -iE "panicked|error:|wants" "$out.err" | head -3
