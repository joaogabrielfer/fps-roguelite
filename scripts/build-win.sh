#!/usr/bin/env bash
# Builds the game for Windows from Linux or WSL.
#
#   scripts/build-win.sh                      -> dist/windows
#   scripts/build-win.sh /mnt/c/Games/fps     -> that folder
#   scripts/build-win.sh --install [FOLDER]   first installs what's missing (Arch: pacman and rustup)
#
# The folder is ready to play: double click game.exe. Building again replaces the programs and data/,
# and keeps save/, reports/ and your mods. So change numbers in the repo's data/, or in a mod.
set -euo pipefail

target=x86_64-pc-windows-gnu
gcc=x86_64-w64-mingw32-gcc
install=false
[[ ${1:-} == --install ]] && { install=true; shift; }
case ${1:-} in -*) sed -n '2,9s/^# \{0,1\}//p' "$0"; exit 1 ;; esac

here=$PWD
cd "$(dirname "${BASH_SOURCE[0]}")/.."
repo=$PWD
out=${1:-$repo/dist/windows}
[[ $out == /* ]] || out=$here/$out
# Only a folder made by this script gets its data/ replaced.
if [[ -e $out/data && ! -e $out/game.exe ]]; then
    echo "$out already has a data folder and no game.exe, so it isn't a build of this game. Pick another folder."
    exit 1
fi

# --- what it needs
# rustup installed from its website lives here, and not every shell knows.
PATH=$PATH:$HOME/.cargo/bin
packages=()
need() { command -v "$1" >/dev/null || packages+=("$2"); }
need cc base-devel
need cmake cmake
need clang clang
need $gcc mingw-w64-gcc
need rustup rustup
if ((${#packages[@]})); then
    if $install && command -v pacman >/dev/null; then
        sudo=; ((EUID)) && sudo=sudo
        # A full upgrade, because Arch doesn't support installing on top of an outdated system.
        $sudo pacman -Syu --needed "${packages[@]}"
    else
        echo "Missing: ${packages[*]}"
        echo "On Arch, run this script with --install, or: sudo pacman -S --needed ${packages[*]}"
        echo "Elsewhere the names differ. On Ubuntu, mingw-w64-gcc is gcc-mingw-w64-x86-64 and clang also needs libclang-dev."
        exit 1
    fi
fi
rustup show active-toolchain >/dev/null 2>&1 || rustup default stable
rustup target list --installed | grep -qx $target || rustup target add $target

# --- build
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=$gcc
# The Windows drives are very slow from WSL, so the thousands of temporary files stay on the Linux side.
if [[ $repo == /mnt/* && -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR=${XDG_CACHE_HOME:-$HOME/.cache}/fps-roguelite
fi
cargo build --release --target $target -p game -p headless
built=${CARGO_TARGET_DIR:-$repo/target}/$target/release

# --- put it together
mkdir -p "$out/mods"
for exe in game.exe headless.exe; do
    cp "$built/$exe" "$out/$exe" || { echo "Couldn't replace $out/$exe. Is it still running?"; exit 1; }
done
rm -rf "$out/data" "$out/mods/_example"
cp -r data "$out/data"
cp -r mods/_example "$out/mods/_example"

echo
echo "Done: $out"
if command -v wslpath >/dev/null; then
    echo "In Windows: $(wslpath -w "$out")"
fi
