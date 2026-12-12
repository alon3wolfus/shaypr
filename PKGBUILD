# Local checkout recipe. Run makepkg from the Shaypr checkout root.
pkgname=shaypr
pkgver=0.14.2
pkgrel=2
pkgdesc='Handwritten notebooks and PDF annotation'
arch=('x86_64' 'aarch64')
url='https://github.com/alon3wolfus/shaypr'
license=('GPL-3.0-or-later')
depends=('alsa-lib' 'cairo' 'fontconfig' 'gcc-libs' 'glib2' 'glibc' 'gtk4'
         'hicolor-icon-theme' 'libadwaita' 'libxkbcommon' 'pango' 'python' 'shared-mime-info')
makedepends=('appstream' 'clang' 'cmake' 'desktop-file-utils' 'gettext' 'git'
             'meson' 'ninja' 'pkgconf' 'rust')
options=('!lto' '!debug')

prepare() {
    mkdir -p "$srcdir/shaypr"
    git -C "$startdir" ls-files -z --cached --others --exclude-standard -- \
        . ':(exclude)src' ':(exclude)pkg' ':(exclude)*.pkg.tar.*' \
        ':(exclude)inspo' ':(exclude)docs/screenshots' |
        tar -C "$startdir" --null -T - -cf - | tar -C "$srcdir/shaypr" -xf -
}

build() {
    export CARGO_PROFILE_RELEASE_DEBUG=${CARGO_PROFILE_RELEASE_DEBUG:-0}
    arch-meson "$srcdir/shaypr" "$srcdir/build" -Dshaypr-install=true
    meson compile -C "$srcdir/build"
}

package() {
    DESTDIR="$pkgdir" meson install -C "$srcdir/build" --no-rebuild
}
