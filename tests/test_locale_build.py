"""Compile the real locale index with invalid macOS metadata beside valid text."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


class LocaleBuildTests(unittest.TestCase):
    def test_binary_sidecars_never_enter_the_compiled_locale_index(self):
        rustc = ROOT / ".tools/rust/bin/rustc"
        if not rustc.exists():
            available = shutil.which("rustc")
            if not available:
                self.skipTest("Rust compiler unavailable")
            rustc = Path(available)
        with tempfile.TemporaryDirectory(prefix="twilight-locales-") as folder:
            root = Path(folder)
            locales = root / "crates/aurora-i18n/locales"
            locales.mkdir(parents=True)
            output = root / "out"
            output.mkdir()
            (locales / "en.ftl").write_text("hello = Hello\n")
            (locales / "fr.ftl").write_text("hello = Bonjour\n")
            (locales / "._en.ftl").write_bytes(b"\x00\x05\x16\x07\xb0")
            (locales / "directory.ftl").mkdir()

            import test_tools
            prepare = test_tools.load("prepare_source")
            self.assertEqual([p.name for p in prepare.locale_files(root)], ["en.ftl", "fr.ftl"])

            build = root / "build-locales"
            result = subprocess.run([str(rustc), "--edition=2024", str(ROOT / "overlay/locales_build.rs"), "-o", str(build)], capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            env = dict(os.environ, CARGO_MANIFEST_DIR=str(locales.parent), OUT_DIR=str(output))
            result = subprocess.run([str(build)], env=env, capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)

            # Compiling include_str! reproduces the original UTF-8 failure if
            # metadata or the directory gets into the generated source.
            wrapper = output / "check.rs"
            wrapper.write_text('include!("locales.rs");\nfn main() { assert_eq!(SOURCES, &[("en", "hello = Hello\\n"), ("fr", "hello = Bonjour\\n")]); }\n')
            binary = output / "check"
            result = subprocess.run([str(rustc), "--edition=2024", str(wrapper), "-o", str(binary)], capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            subprocess.run([str(binary)], check=True)
