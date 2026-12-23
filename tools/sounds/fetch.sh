#!/bin/bash
# Downloads the free recordings that mix.py and music.py work with into a folder: bash tools/sounds/fetch.sh DIR
# Needs curl, bsdtar and git. About 200 MB of sounds and 1.5 GB of instruments.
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

# The instruments, note by note, from GitHub. Only the folders that are used.
get() { # who/what, folder here, what to take
    url=$1 d=$2
    shift 2
    [ -d "$d" ] || git clone -q --depth 1 --filter=blob:none --no-checkout "https://github.com/$url" "$d"
    # Some of these call sounds text, and then git would change bytes in them.
    echo '* -text -eol' >"$d/.git/info/attributes"
    git -C "$d" sparse-checkout set --no-cone '/LICENSE*' '/license' "$@"
    git -C "$d" checkout -q
    echo "$d"
}
get sfzinstruments/karoryfer.big-rusty-drums rusty '/Samples/kick_24/kick/' '/Samples/snare_14/center/' '/Samples/snare_14/rimshot/' '/Samples/snare_14/brush/' \
    '/Samples/tom_1[458]/center/' '/Samples/tom_22/mallet/' '/Samples/hihat_14/tc/' '/Samples/hihat_14/open/' '/Samples/crash_17/cr/' '/Samples/china_18/cn/'
get sfzinstruments/karoryfer.frankensnare frankensnare '/Samples/14p_basic/'
get sfzinstruments/karoryfer.growlybass growlybass '/sustain/*_ff_*' '/staccato/'
get sfzinstruments/karoryfer.black-and-green-guitars guitars '/Samples/black/ord/*[3456]_f_*' '/Samples/black/stac/'
get sfzinstruments/karoryfer.shinyguitar shinyguitar '/Samples/acoustic/*_vl[34]_*'
get sfzinstruments/karoryfer.war-tuba tuba '/Samples/*_s_vl[34]_*dyn.wav'
get sfzinstruments/karoryfer.bear-sax bearsax '/Samples/*_vl4_*'
get sfzinstruments/virtuosity_drums virtuosity '/Samples/perc/close/'
get sgossner/VSCO-2-CE vsco '/Brass/Trumpet/stac/*_v3_*' '/Brass/Trumpet/sus/*_v3_*' '/Brass/OldTrombone/Short/*_v3_*' '/Brass/OldTrombone/Sustain/*_v4_1*' \
    '/Brass/OldTrombone/Fall/' '/Strings/Solo?Contrabass/SusNV/' '/Strings/Cello?Section/trem/'
get sgossner/VCSL vcsl '/Chordophones/Composite?Chordophones/Strumstick/Finger/' '/Idiophones/Plucked?Idiophones/Mbira?Mavembe*/' \
    '/Idiophones/Struck?Idiophones/Anvil/' '/Idiophones/Struck?Idiophones/Balafon/Hard?Mallet/' '/Idiophones/Struck?Idiophones/Glockenspiel/' \
    '/Idiophones/Struck?Idiophones/Hand?Chimes/' '/Idiophones/Struck?Idiophones/Tambourine?1/' '/Idiophones/Struck?Idiophones/Tubular?Bells?1/' \
    '/Idiophones/Struck?Idiophones/Xylophone/Hard?Mallets/'
