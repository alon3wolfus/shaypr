"""Keep the install build's private source tree in sync with the checkout."""

import filecmp
from pathlib import Path
import shutil
import stat
import sys


SKIP_ROOT = {
    ".git", ".agents", ".aws", ".codex", "target", "tmp", "_mesonbuild",
    "src", "pkg", "rnote-upstream", "_flatpak_app", "_flatpak_repo",
    "docs", "inspo", "dist",
}
# Meson writes this file with the installed app ID and its resource paths.
GENERATED_CONFIG = Path("crates/rnote-ui/src/config.rs")


def remove(path):
    if path.is_dir() and not path.is_symlink():
        shutil.rmtree(path)
    else:
        path.unlink(missing_ok=True)


def sync(source, destination, cache, relative=Path()):
    destination.mkdir(exist_ok=True)
    names = set()
    for entry in source.iterdir():
        name = entry.name
        path = relative / name
        if (
            path == GENERATED_CONFIG
            or entry == cache
            or (relative == Path() and (name in SKIP_ROOT or ".pkg.tar." in name))
        ):
            continue
        names.add(name)
        target = destination / name
        if entry.is_symlink():
            if not target.is_symlink() or target.readlink() != entry.readlink():
                remove(target)
                target.symlink_to(entry.readlink())
        elif entry.is_dir():
            if target.is_symlink() or not target.is_dir():
                remove(target)
            sync(entry, target, cache, path)
        elif entry.is_file():
            if target.is_symlink() or not target.is_file():
                remove(target)
            if not target.exists() or not filecmp.cmp(entry, target, shallow=False):
                shutil.copyfile(entry, target)
            if stat.S_IMODE(entry.stat().st_mode) != stat.S_IMODE(target.stat().st_mode):
                shutil.copymode(entry, target)

    if relative == GENERATED_CONFIG.parent:
        names.add(GENERATED_CONFIG.name)
    for entry in destination.iterdir():
        if entry.name not in names:
            remove(entry)


if __name__ == "__main__":
    checkout, staged = (Path(value).resolve() for value in sys.argv[1:])
    sync(checkout, staged, staged.parent.parent)
