#!/usr/bin/env bash
set -euo pipefail

if (( $# > 1 )) || [[ ${1:-} == -* && ${1:-} != --help ]]; then
    printf 'Usage: %s [absolute-install-prefix]\n' "$0" >&2
    exit 2
fi
if [[ ${1:-} == --help ]]; then
    printf 'Usage: %s [absolute-install-prefix]\nDefault prefix: ~/.local\n' "$0"
    exit 0
fi
if (( EUID == 0 )); then
    printf 'Run this installer as your desktop user. Use the Arch package for a system installation.\n' >&2
    exit 1
fi
prefix=${1:-"$HOME/.local"}
if [[ $prefix != /* ]]; then
    printf 'The install prefix must be an absolute path.\n' >&2
    exit 2
fi
data_dir="$prefix/share"
if [[ $# == 0 ]]; then
    data_dir=${XDG_DATA_HOME:-"$prefix/share"}
    [[ $data_dir == /* ]] || data_dir="$prefix/share"
fi

source_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
cache_dir=${XDG_CACHE_HOME:-"$HOME/.cache"}
mkdir -p -- "$cache_dir"
work_dir=$(mktemp -d "$cache_dir/shaypr-install.XXXXXXXX")
export CARGO_PROFILE_RELEASE_DEBUG=${CARGO_PROFILE_RELEASE_DEBUG:-0}
trap 'rm -rf -- "$work_dir"' EXIT
mkdir "$work_dir/source"
tar --exclude='./.git' --exclude='./target' --exclude='./tmp' --exclude='./_mesonbuild' \
    --exclude='./src' --exclude='./pkg' --exclude='*.pkg.tar.*' \
    --exclude='./rnote-upstream' --exclude='./_flatpak_app' --exclude='./_flatpak_repo' \
    -C "$source_dir" -cf - . | tar -C "$work_dir/source" -xf -

meson setup "$work_dir/build" "$work_dir/source" -Dshaypr-install=true \
    --prefix="$prefix" --datadir="$data_dir"
meson compile -C "$work_dir/build"
meson install -C "$work_dir/build" --no-rebuild

printf 'Shaypr installed. Open it with rofi -show drun or run %s/bin/shaypr.\n' "$prefix"
