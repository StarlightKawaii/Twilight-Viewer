"""Exercise the actual chat selection, expiry and preview code without a grid."""
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

from test_hud_compass import function

ROOT = Path(__file__).resolve().parents[1]
VIEWER = ROOT / "upstream/crates/aurora-viewer/src"


class ChatDisplayTests(unittest.TestCase):
    def test_closed_chat_and_style(self):
        console = (VIEWER / "ui/chat/console.rs").read_text()
        world = (VIEWER / "world/mod.rs").read_text()
        settings = (VIEWER / "settings.rs").read_text()
        source = (ROOT / "tests/chat_display_harness.rs").read_text()
        for marker, text, signature in [
            ("/* selected */", console, "pub(super) fn recent("),
            ("/* opacity */", console, "fn alpha("),
            ("/* receive */", world, "fn preview_received_im("),
            ("/* style */", settings, "pub(crate) fn uses_twilight_chat("),
        ]:
            source = source.replace(marker, function(text, signature))

        bundled = ROOT / ".tools/rust/bin/rustc"
        rustc = str(bundled) if bundled.exists() else shutil.which("rustc")
        self.assertIsNotNone(rustc, "The offline chat checks require Rust.")
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "test_chat.rs"
            path.write_text(source)
            binary = Path(tmp) / "test_chat"
            subprocess.run([rustc, "--edition=2024", "--test", str(path), "-o", str(binary)], check=True)
            subprocess.run([str(binary)], check=True)
