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

source_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
cache_dir=${XDG_CACHE_HOME:-"$HOME/.cache"}/shaypr-install
work_dir=$(python3 "$source_dir/build-aux/install_cache.py" "$cache_dir" "$prefix" "$data_dir")
mkdir -p -- "$work_dir"
exec {lock_fd}>"$work_dir/install.lock"
flock "$lock_fd"

export CARGO_PROFILE_RELEASE_DEBUG=${CARGO_PROFILE_RELEASE_DEBUG:-0}
export CARGO_PROFILE_RELEASE_LTO=${CARGO_PROFILE_RELEASE_LTO:-thin}
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=${CARGO_PROFILE_RELEASE_CODEGEN_UNITS:-16}

# Keep using downloaded crates in older private builds. New builds can share
# Cargo's normal registry and git cache with other checkouts and projects.
if [[ ! -d "$work_dir/build/cargo-home" ]]; then
    export CARGO_HOME=${CARGO_HOME:-"$HOME/.cargo"}
fi

python3 "$source_dir/build-aux/sync_install_source.py" "$source_dir" "$work_dir/source"
if [[ -f "$work_dir/build/build.ninja" ]]; then
    printf 'Reusing the Shaypr build cache at %s.\n' "$work_dir/build"
else
    printf 'Preparing the Shaypr build cache at %s. The first build compiles dependencies.\n' "$work_dir/build"
    meson setup "$work_dir/build" "$work_dir/source" -Dshaypr-install=true \
        --prefix="$prefix" --datadir="$data_dir"
fi
meson compile -C "$work_dir/build"

# Refresh only Shaypr's fonts, and only if this install will change them.
export SHAYPR_FONTS_UNCHANGED=1
for font in "$work_dir/source"/crates/rnote-engine/data/fonts/*.ttf; do
    if ! cmp -s "$font" "$data_dir/fonts/shaypr-fonts/${font##*/}"; then
        unset SHAYPR_FONTS_UNCHANGED
        break
    fi
done
meson install -C "$work_dir/build" --no-rebuild

printf 'Shaypr installed. Open it with rofi -show drun or run %s/bin/shaypr.\n' "$prefix"
