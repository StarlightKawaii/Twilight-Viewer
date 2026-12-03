"""Real evidence output and native asset-ID permissions, including revocation."""
from pathlib import Path
import os
import tempfile
import unittest

import test_profile_tab as compiled_harness
from test_hud_compass import function

ROOT = Path(__file__).resolve().parents[1]


class SafetyEvidenceTests(unittest.TestCase):
    def test_protected_ids_are_hidden_for_ui_copy_and_report(self):
        source = (ROOT / "upstream/crates/aurora-viewer/src/world/inventory/actions.rs").read_text()
        rules = "\n".join(function(source, marker) for marker in [
            "pub fn agent_mask(", "fn owned_by(", "pub fn held(", "pub fn asset_uuid_shown("
        ])
        with tempfile.TemporaryDirectory(prefix="twilight-asset-rights-") as folder:
            path = Path(folder) / "actions.rs"
            path.write_text(rules)
            ui_path = Path(folder) / "safety_ui.rs"
            ui_source = (ROOT / "upstream/crates/aurora-viewer/src/app/twilight_safety.rs").read_text()
            ui_path.write_text("impl App {\n" + function(ui_source, "pub(super) fn twilight_safety_ui(") + "\n}\n")
            old = os.environ.get("TWILIGHT_ASSET_ACTIONS")
            old_ui = os.environ.get("TWILIGHT_SAFETY_UI")
            os.environ["TWILIGHT_ASSET_ACTIONS"] = str(path)
            os.environ["TWILIGHT_SAFETY_UI"] = str(ui_path)
            try:
                compiled_harness.ProfileTabTests().run_harness("safety_evidence_harness.rs", [
                    "uuid", "chrono", "aurora_i18n", "aurora_prim", "aurora_assets", "egui"
                ])
            finally:
                if old is None:
                    os.environ.pop("TWILIGHT_ASSET_ACTIONS", None)
                else:
                    os.environ["TWILIGHT_ASSET_ACTIONS"] = old
                if old_ui is None:
                    os.environ.pop("TWILIGHT_SAFETY_UI", None)
                else:
                    os.environ["TWILIGHT_SAFETY_UI"] = old_ui
