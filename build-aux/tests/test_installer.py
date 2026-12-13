import json
import os
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from install_cache import install_cache
from sync_install_source import GENERATED_CONFIG, sync


class InstallerTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.cache = self.root / "cache"
        self.prefix = self.root / "install directory"
        self.data = self.prefix / "share"

    def legacy_build(self, digit, **options):
        directory = self.cache / (digit * 64)
        build = directory / "build"
        info = build / "meson-info"
        info.mkdir(parents=True)
        (build / "build.ninja").touch()
        values = {
            "prefix": str(self.prefix), "datadir": "share", "profile": "default",
            "shaypr-install": True, "ui": True, "cli": True, **options,
        }
        (info / "intro-buildoptions.json").write_text(json.dumps([
            {"name": k, "value": v} for k, v in values.items()
        ]))
        return directory

    def test_destinations_have_separate_caches(self):
        selected = install_cache(self.cache, self.prefix, self.data)
        selected.mkdir(parents=True)
        self.assertEqual(install_cache(self.cache, self.prefix, self.data), selected)
        self.assertNotEqual(install_cache(self.cache, self.prefix, self.root / "xdg"), selected)
        self.assertNotEqual(install_cache(self.cache, self.root / "other", self.data), selected)

    def test_reuse_newest_matching_legacy_build_in_place(self):
        first = self.legacy_build("a")
        os.utime(first / "build/build.ninja", (1, 1))
        latest = self.legacy_build("b", datadir=str(self.data))
        self.legacy_build("c", cli=False)
        self.legacy_build("d", profile="devel")
        self.legacy_build("e", prefix="/other")
        self.legacy_build("f", datadir="other")
        self.assertEqual(install_cache(self.cache, self.prefix, self.data), latest)

    def test_malformed_and_incomplete_builds_are_ignored(self):
        selected = install_cache(self.cache, self.prefix, self.data)
        invalid = self.legacy_build("0")
        (invalid / "build/meson-info/intro-buildoptions.json").write_text("{")
        partial = self.legacy_build("1")
        (partial / "build/build.ninja").unlink()
        self.assertEqual(install_cache(self.cache, self.prefix, self.data), selected)

    def test_moved_checkout_preserves_unchanged_inputs_and_generated_config(self):
        source = self.root / "original"
        source.mkdir()
        (source / GENERATED_CONFIG).parent.mkdir(parents=True)
        (source / GENERATED_CONFIG).write_text("development paths")
        (source / "Cargo.toml").write_text("old")
        staged = self.root / "staged"
        sync(source, staged, self.cache)
        (staged / GENERATED_CONFIG).write_text("installed paths")
        os.utime(staged / "Cargo.toml", (1, 1))
        moved = source.rename(self.root / "moved checkout")
        sync(moved, staged, self.cache)
        self.assertEqual((staged / "Cargo.toml").stat().st_mtime, 1)
        self.assertEqual((staged / GENERATED_CONFIG).read_text(), "installed paths")
        (moved / "Cargo.toml").write_text("new")
        sync(moved, staged, self.cache)
        self.assertEqual((staged / "Cargo.toml").read_text(), "new")

    def test_release_artifacts_and_private_references_stay_out_of_build(self):
        source = self.root / "checkout"
        source.mkdir()
        for name in ("dist", "pkg", "src", "inspo", "docs"):
            (source / name).mkdir()
            (source / name / "sample").touch()
        (source / "shaypr.pkg.tar.zst").touch()
        (source / "shaypr.pkg.tar.zst.sha256").touch()
        (source / "Cargo.lock").touch()
        staged = self.root / "staged"
        sync(source, staged, self.cache)
        self.assertEqual(list(staged.iterdir()), [staged / "Cargo.lock"])


if __name__ == "__main__":
    unittest.main()
