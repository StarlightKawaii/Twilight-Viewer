#!/usr/bin/env python3
"""Render the changed workspaces and arrival effect in an offline demo only."""
import os
from pathlib import Path
import re
import subprocess

root = Path(__file__).resolve().parents[1]
binary = root / "dist/Twilight Viewer.app/Contents/MacOS/twilight-viewer"
out = root / "test-output"
out.mkdir(exist_ok=True)
scenarios = [
    ("build", {"TWILIGHT_DEMO_CONTROLS": "build"}, 760,
     b"twilight-smoke build=true photo=false mouselook=false"),
    ("photo", {"TWILIGHT_DEMO_CONTROLS": "photo"}, 760,
     b"twilight-smoke build=false photo=true mouselook=false"),
    ("bulk", {"TWILIGHT_DEMO_CONTROLS": "bulk"}, 760,
     b"twilight-bulk-ui open=true"),
    ("asset", {"TWILIGHT_DEMO_CONTROLS": "asset", "AURORA_DEMO_IMPORTS": "local-mesh"}, 760,
     b"twilight-smoke build=false photo=false mouselook=false"),
    ("mist", {"AURORA_DEMO_REZ_EFFECT": "cold", "AURORA_DEMO_POS": "129,134", "AURORA_REZ_EFFECT": "1", "TWILIGHT_MIST_CHECK": "1"}, 360,
     b"twilight-mist enabled=true"),
    ("mist-loaded", {"AURORA_DEMO_REZ_EFFECT": "cold", "AURORA_DEMO_POS": "129,134", "AURORA_REZ_EFFECT": "1", "TWILIGHT_MIST_CHECK": "1"}, 600,
     b"twilight-mist enabled=true"),
    ("mist-off", {"AURORA_DEMO_REZ_EFFECT": "cold", "AURORA_DEMO_POS": "129,134", "AURORA_REZ_EFFECT": "0", "TWILIGHT_MIST_CHECK": "1"}, 360,
     b"twilight-mist enabled=false faces=0"),
]
for mode, extra, frames, expected in scenarios:
    capture = out / f"twilight-{mode}.png"
    env = dict(os.environ, AURORA_DEMO="1", AURORA_CAPTURE=str(capture),
               AURORA_CAPTURE_EXIT="1", AURORA_CAPTURE_FRAMES=str(frames), **extra)
    result = subprocess.run([str(binary), "--title", f"Test Twilight {mode} offline"], env=env,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=180)
    (out / f"twilight-{mode}.log").write_bytes(result.stdout)
    if result.returncode != 0 or not capture.exists():
        raise SystemExit(f"Offline {mode} smoke test failed; see its log")
    if expected not in result.stdout:
        raise SystemExit(f"Offline {mode} did not reach the requested state")
    if mode == "mist":
        match = re.search(rb"twilight-mist enabled=true faces=(\d+)", result.stdout)
        if not match or int(match[1]) == 0:
            raise SystemExit("Mist did not reach any loading faces")
    if capture.read_bytes()[:8] != b"\x89PNG\r\n\x1a\n":
        raise SystemExit(f"Invalid {mode} capture")
    print(f"Captured offline {mode} scene: {capture.name}")
