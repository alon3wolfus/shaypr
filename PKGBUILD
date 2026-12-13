# Build from a Shaypr checkout or an extracted GitHub source archive.
pkgname=shaypr
pkgver=0.14.2
pkgrel=3
pkgdesc='Handwritten notebooks and PDF annotation'
arch=('x86_64' 'aarch64')
url='https://github.com/alon3wolfus/shaypr'
license=('GPL-3.0-or-later')
depends=('alsa-lib' 'cairo>=1.18' 'fontconfig' 'gcc-libs' 'gdk-pixbuf2'
         'glib2>=2.76' 'glibc' 'graphene' 'gtk4>=1:4.18' 'hicolor-icon-theme'
         'libadwaita>=1:1.7' 'libxkbcommon' 'libxml2.so' 'pango' 'python'
         'shared-mime-info')
optdepends=('ffmpeg: record audio notes with a PulseAudio or PipeWire Pulse server'
            'libpulse: choose a recording input with pactl')
makedepends=('appstream' 'clang' 'cmake' 'desktop-file-utils' 'gettext' 'git'
             'meson' 'ninja' 'pkgconf' 'rust')
options=('!lto' '!debug')

prepare() {
    # Stage only the build inputs. Keep local references, generated config
    # and previous package outputs out of the source tree used by Meson.
    mkdir -p "$srcdir/shaypr"
    tar -C "$startdir" --exclude=crates/rnote-ui/src/config.rs \
        --exclude=crates/rnote-ui/data/screenshots --exclude=__pycache__ \
        -cf - AUTHORS LICENSE Cargo.toml Cargo.lock meson.build meson_options.txt \
        build-aux crates | tar -C "$srcdir/shaypr" -xf -
}

build() {
    export CARGO_PROFILE_RELEASE_DEBUG=${CARGO_PROFILE_RELEASE_DEBUG:-0}
    arch-meson "$srcdir/shaypr" "$srcdir/build" -Dshaypr-install=true
    meson compile -C "$srcdir/build"
}

check() {
    local data="$srcdir/build/crates/rnote-ui/data"
    desktop-file-validate "$data/io.github.alon3wolfus.Shaypr.desktop"
    glib-compile-schemas --strict --dry-run "$data"
    appstreamcli validate --no-net "$data/io.github.alon3wolfus.Shaypr.metainfo.xml"
}

package() {
    DESTDIR="$pkgdir" meson install -C "$srcdir/build" --no-rebuild
    local notices="$pkgdir/usr/share/licenses/$pkgname"
    install -Dm644 -t "$notices" "$srcdir/shaypr"/{AUTHORS,LICENSE}
    for asset in fonts sounds; do
        install -Dm644 "$srcdir/shaypr/crates/rnote-engine/data/$asset/LICENSES.md" \
            "$notices/$asset.md"
    done
}
