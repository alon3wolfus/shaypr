"""Find the persistent Meson build for one Shaypr installation."""

import hashlib
import json
import os
from pathlib import Path
import re
import sys


def matches_install(build, prefix, datadir):
    if not (build / "build.ninja").is_file():
        return False
    try:
        options = json.loads((build / "meson-info/intro-buildoptions.json").read_text())
        values = {item["name"]: item["value"] for item in options}
        return (
            values["shaypr-install"] is True
            and values["ui"] is True
            and values["cli"] is True
            and values["profile"] == "default"
            and Path(values["prefix"]) == prefix
            and prefix / values["datadir"] == datadir
        )
    except (OSError, ValueError, KeyError, TypeError):
        # An interrupted or unrelated build cannot identify a compatible install.
        return False


def install_cache(root, prefix, datadir):
    # Keep both the staged sources and the build at a stable absolute path.
    # Moving either breaks Meson paths and Cargo's dependency fingerprints.
    key = hashlib.sha256(os.fsencode(prefix) + b"\0" + os.fsencode(datadir) + b"\0")
    destination = root / key.hexdigest()
    if destination.exists():
        return destination

    # Older releases included the checkout path in the key. Reuse the latest
    # matching build in place, even if the original checkout has been moved.
    candidates = (
        path for path in root.glob("*")
        if re.fullmatch("[0-9a-f]{64}", path.name)
        and not path.is_symlink()
        and matches_install(path / "build", prefix, datadir)
    )
    return max(candidates, key=lambda p: (p / "build/build.ninja").stat().st_mtime_ns,
               default=destination)


if __name__ == "__main__":
    print(install_cache(*(Path(arg) for arg in sys.argv[1:])))
