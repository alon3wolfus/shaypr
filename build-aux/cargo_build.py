#!/usr/bin/env python3

import filecmp
import os
from pathlib import Path
from shutil import copy2
from subprocess import run
import sys

_, build_root, source_root, cargo_home, cargo, binary, output, *options = sys.argv
environment = os.environ.copy()
environment.setdefault("CARGO_HOME", cargo_home.removeprefix("CARGO_HOME="))
copy_only = options == ["--copy-only"]
if target := environment.get("CARGO_TARGET_DIR"):
    target = Path(target).resolve()
    if not copy_only:
        options[options.index("--target-dir") + 1] = str(target)
    binary = target / Path(binary).relative_to(Path(build_root) / "target")

if not copy_only:
    run([cargo, "build", "--locked", *options], cwd=source_root, env=environment, check=True)
if not os.path.isfile(output) or not filecmp.cmp(binary, output, shallow=False):
    copy2(binary, output)
