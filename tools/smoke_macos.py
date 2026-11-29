#!/usr/bin/env python3
"""Exercise the new build/photo paths in an offline, isolated demo only."""
import os
from pathlib import Path
import subprocess

root = Path(__file__).resolve().parents[1]
binary = root / "dist/Twilight Viewer.app/Contents/MacOS/twilight-viewer"
out = root / "test-output"
out.mkdir(exist_ok=True)
for mode in ["build", "photo"]:
    capture = out / f"twilight-{mode}.png"
    env = dict(os.environ, AURORA_DEMO="1", TWILIGHT_DEMO_CONTROLS=mode,
               AURORA_CAPTURE=str(capture), AURORA_CAPTURE_EXIT="1", AURORA_CAPTURE_FRAMES="760")
    result = subprocess.run([str(binary), "--title", f"Test Twilight {mode} offline"], env=env,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=180)
    (out / f"twilight-{mode}.log").write_bytes(result.stdout)
    if result.returncode != 0 or not capture.exists():
        raise SystemExit(f"Offline {mode} smoke test failed; see its log")
    expected = b"twilight-smoke build=true photo=false mouselook=false" if mode == "build" else b"twilight-smoke build=false photo=true mouselook=false"
    if expected not in result.stdout:
        raise SystemExit(f"Offline {mode} did not reach the requested control state")
    if capture.read_bytes()[:8] != b"\x89PNG\r\n\x1a\n":
        raise SystemExit(f"Invalid {mode} capture")
    print(f"Captured offline {mode} scene: {capture.name}")
