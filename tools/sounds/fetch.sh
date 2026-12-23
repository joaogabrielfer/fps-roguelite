#!/bin/bash
# Downloads the free recordings that mix.py works with into a folder: bash tools/sounds/fetch.sh DIR
# Needs curl and bsdtar. About 200 MB. FluidR3_GM.sf2 has to be put in the same folder by hand
# (Debian: fluid-soundfont-gm, Arch: soundfont-fluid), it's 140 MB.
set -u
cd "$1" || exit 1
for k in \
    100-cc0-sfx 16-monster-growls 2-wooden-squish-splatter-sequences 20-rustles-dry-leaves \
    25-cc0-bang-firework-sfx 25-cc0-mud-sfx 35-wooden-crackshitsdestructions 40-cc0-water-splash-slime-sfx \
    54-casino-sound-effects-cards-dice-chips 75-cc0-breaking-falling-hit-sfx 80-cc0-creture-sfx-2 80-cc0-rpg-sfx \
    crickets-ambient-noise-loopable crowd-shoutingspeaking-ambience fantozzis-footsteps-grasssand-stone \
    fire-crackling ghost-monster-voice-moaning-growling heartbeat-single-sound muffled-distant-explosion \
    playing-card-sounds shotgun-reload-sound-effects squish-sounds-effects swish-bamboo-stick-weapon-swhoshes \
    the-free-firearm-sound-library \
; do
    [ -d "$k" ] && continue
    mkdir -p "$k"
    curl -sL -m 25 "https://opengameart.org/content/$k" | grep -oE 'https://opengameart.org/sites/default/files/[^"]+\.(zip|7z|ogg|wav|mp3|flac)"' | tr -d '"' | sort -u | while read -r u; do
        f=$(basename "$(printf '%b' "${u//%/\\x}")")
        curl -sL -m 400 -o "$k/$f" "$u"
        case "$f" in *.zip | *.7z) bsdtar -xf "$k/$f" -C "$k" ;; esac
    done
    echo "$k"
    sleep 0.5
done
