"""Run the production alpha module and the real parent insertion hooks."""
from pathlib import Path
import os
import tempfile
import unittest

import test_profile_tab as compiled_harness
from test_hud_compass import function

ROOT = Path(__file__).resolve().parents[1]


class FirestormAlphaTests(unittest.TestCase):
    def test_actual_alpha_pipeline_depth_writes_equal_depth_and_glow(self):
        source = (ROOT / "upstream/crates/aurora-render/src/renderer.rs").read_text()
        descriptors = "#[derive(Clone, Copy)]\n" + function(source, "enum Vb") + "\n"
        descriptors += function(source, "struct PipeDesc") + "\n" + function(source, "fn premultiplied(")
        marker = "let base = |label: &'static str, vs: &'static str, fs: &'static str| PipeDesc"
        # The first base is the stochastic constructor. The second is the
        # ordinary scene/HUD/reflection constructor changed by this fix.
        ordinary = source[source.index(marker, source.index(marker) + 1):]
        declarations = [function(ordinary, marker) + ";"]
        for key in ["let suppress =", "let blend_pipe =", "let hud_desc =", "let refl_blend_desc =", "let under_depth ="]:
            declarations.append(function(ordinary, key) + ";")
        for key in ["let static_compare =", "let blend = blend_pipe", "let blend_depth = blend_pipe", "let blend_under = blend_pipe", "let hud_blend =", "let refl_blend_rigged =", "let blend_under_depth_ss ="]:
            start = ordinary.index(key)
            declarations.append(ordinary[start:ordinary.index(";", start) + 1])
        # These declarations are a single block expression for include!.
        with tempfile.TemporaryDirectory(prefix="twilight-alpha-pipes-") as folder:
            specs = {
                "TWILIGHT_ALPHA_DESCRIPTORS": descriptors,
                "TWILIGHT_ALPHA_PIPELINES": "{\n" + "\n".join(declarations) + "\n(blend_depth, blend, blend_under, refl_blend_rigged, hud_blend, blend_under_depth_ss)\n}",
            }
            old = {key: os.environ.get(key) for key in specs}
            try:
                for key, value in specs.items():
                    path = Path(folder) / key
                    path.write_text(value)
                    os.environ[key] = str(path)
                compiled_harness.ProfileTabTests().run_harness("alpha_pipeline_harness.rs", ["wgpu"])
            finally:
                for key, value in old.items():
                    if value is None:
                        os.environ.pop(key, None)
                    else:
                        os.environ[key] = value

    def test_native_attachment_order_depth_policy_and_reused_ids(self):
        source = (ROOT / "upstream/crates/aurora-viewer/src/world/objects.rs").read_text()
        hooks = "impl ObjectStore {\n" + "\n".join(function(source, key) for key in ["fn link(", "fn unlink("]) + "\n}\n"
        hooks += "impl Object {\n" + "\n".join(function(source, key) for key in ["fn attachment_list_changed(", "pub fn is_attachment("]) + "\n}\n"
        with tempfile.TemporaryDirectory(prefix="twilight-alpha-compat-") as folder:
            path = Path(folder) / "parent_order.rs"
            path.write_text(hooks)
            keys = ["TWILIGHT_PARENT_ORDER", "AURORA_RIGGED_BLEND", "RUST_TEST_THREADS"]
            old = {key: os.environ.get(key) for key in keys}
            try:
                os.environ["TWILIGHT_PARENT_ORDER"] = str(path)
                os.environ.pop("AURORA_RIGGED_BLEND", None)
                os.environ["RUST_TEST_THREADS"] = "1"
                compiled_harness.ProfileTabTests().run_harness("firestorm_alpha_harness.rs", ["aurora_render", "aurora_prim", "glam"])
            finally:
                for key, value in old.items():
                    if value is None:
                        os.environ.pop(key, None)
                    else:
                        os.environ[key] = value
