"""Run the real workspace routing against the viewer's compiled egui library."""
from pathlib import Path
import subprocess
import os
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


class ProfileTabTests(unittest.TestCase):
    def test_only_our_profile_docks_in_either_supported_layout(self):
        from test_hud_compass import function
        source=(ROOT/"upstream/crates/aurora-viewer/src/ui/people.rs").read_text()
        with tempfile.TemporaryDirectory(prefix="twilight-people-detail-") as folder:
            path=Path(folder)/"detail.rs";path.write_text(function(source,"fn twilight_detail("))
            old=os.environ.get("TWILIGHT_PEOPLE_DETAIL");os.environ["TWILIGHT_PEOPLE_DETAIL"]=str(path)
            try:self.run_harness("profile_tab_harness.rs")
            finally:
                if old is None:os.environ.pop("TWILIGHT_PEOPLE_DETAIL",None)
                else:os.environ["TWILIGHT_PEOPLE_DETAIL"]=old

    def test_right_click_on_duplicate_attachment_names_selects_the_correct_uuid(self):
        self.run_harness("equipment_ui_harness.rs")

    def run_harness(self, harness, names=None, libraries_override=None):
        rustc = ROOT / ".tools/rust/bin/rustc"
        target = ROOT / "target/aarch64-apple-darwin/release"
        if not rustc.exists() or not target.exists():
            self.skipTest("Compiled Apple Silicon dependencies unavailable")
        # Consume the release libraries' LLVM bitcode with this Rust toolchain,
        # rather than asking Apple's older linker to read it.
        args = [str(rustc), "--edition=2024", "--test", "--target", "aarch64-apple-darwin", "-C", "lto=thin", "-C", "opt-level=1", str(ROOT / "tests" / harness)]
        folders = set()
        for library in target.rglob("*.rlib"):
            if not library.name.startswith("._"):
                folders.add(library.parent)
        # egui re-exports derive macros compiled for the host, outside the
        # explicit target directory.
        host = ROOT / "target/release"
        for pattern in ["*.rlib", "*.dylib"]:
            for library in host.rglob(pattern):
                if not library.name.startswith("._"):
                    folders.add(library.parent)
        for name in names or ["egui", "uuid", "aurora_i18n"]:
            libraries = [p for p in target.rglob(f"lib{name}-*.rlib") if not p.name.startswith("._")]
            if not libraries:
                self.skipTest(f"Compiled {name} library required")
            library = Path((libraries_override or {}).get(name,max(libraries, key=lambda p: p.stat().st_mtime_ns)))
            args += ["--extern", f"{name}={library}"]
        for folder in sorted(folders):
            args += ["-L", f"dependency={folder}"]
        with tempfile.TemporaryDirectory(prefix="twilight-profile-") as folder:
            binary = Path(folder) / "profile-tab-tests"
            built = subprocess.run(args + ["-o", str(binary)], capture_output=True, text=True)
            self.assertEqual(built.returncode, 0, built.stderr[-8000:])
            ran = subprocess.run([str(binary)], capture_output=True, text=True)
            self.assertEqual(ran.returncode, 0, ran.stdout + ran.stderr)
