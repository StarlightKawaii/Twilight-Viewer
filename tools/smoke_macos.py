#!/usr/bin/env python3
"""Render the changed workspaces and arrival effect in an offline demo only."""
import os
from pathlib import Path
import re
import subprocess
import resource
from smoke_image import check_scene

if os.environ.get("GITHUB_ACTIONS") != "true":
    raise SystemExit("These mouse-capturing checks run only on the hosted Mac CI runner.")
root = Path(__file__).resolve().parents[1]
binary = root / "dist/Twilight Viewer.app/Contents/MacOS/twilight-viewer"
out = root / "test-output"
out.mkdir(exist_ok=True)
scenarios = [
    ("rlva-camera", {"AURORA_DEMO_RLVA":"no-mouselook"},880,b"RLVa demo: no-mouselook, frame 880"),
    ("workspace", {"TWILIGHT_DEMO_CONTROLS":"workspace"}, "700,719,725,735,745,755,765,820,840,865", b"twilight-workspace tab=Some(0)"),
    ("main-menu", {"TWILIGHT_DEMO_CONTROLS":"main-menu"},760,b"twilight-main-menu open=true pointer_free=true"),
    ("quick-prefs", {"TWILIGHT_DEMO_CONTROLS":"quick-prefs"},760,b"twilight-quick-prefs open=true"),
    ("settings", {"TWILIGHT_DEMO_CONTROLS":"settings"},760,b"twilight-settings page=maps open=true"),
    ("favorites", {"TWILIGHT_DEMO_CONTROLS": "map", "AURORA_DEMO_MAP": "1,legacy", "TWILIGHT_FAVORITES_CHECK": "1"}, 760, b"twilight-favorites pins="),
    ("movement", {"TWILIGHT_DEMO_CONTROLS": "movement"}, 760,
     b"twilight-movement run=true released=true crouch=true jump=true third=true first=true"),
    ("pointer", {"TWILIGHT_DEMO_CONTROLS": "pointer"}, 760,
     b"twilight-pointer preserved=true relative=true"),
    ("chat", {"TWILIGHT_DEMO_CONTROLS": "chat", "AURORA_DEMO_TAGS": "voice", "AURORA_DEMO_CHAT_BUBBLES": "talk", "TWILIGHT_CORNER_CHAT_CHECK": "1"}, 760,
     b"twilight-mmo chat=true requested=true eyes=true map=true"),
    ("chat-hidden", {"TWILIGHT_DEMO_CONTROLS": "chat-hidden", "AURORA_DEMO_TAGS": "voice", "AURORA_DEMO_CHAT_BUBBLES": "talk", "TWILIGHT_CORNER_CHAT_CHECK": "1"}, 760,
     b"twilight-mmo chat=false requested=false eyes=true map=true"),
    ("build", {"TWILIGHT_DEMO_CONTROLS": "build"}, 760,
     b"twilight-smoke build=true photo=false mouselook=false"),
    ("photo", {"TWILIGHT_DEMO_CONTROLS": "photo"}, 760,
     b"twilight-smoke build=false photo=true mouselook=false"),
    ("bulk", {"TWILIGHT_DEMO_CONTROLS": "bulk"}, 760,
     b"twilight-bulk-ui open=true"),
    ("asset", {"TWILIGHT_DEMO_CONTROLS": "asset", "AURORA_DEMO_IMPORTS": "local-mesh"}, 760,
     b"twilight-smoke build=false photo=false mouselook=false"),
    ("mist", {"AURORA_DEMO_REZ_EFFECT": "cold", "AURORA_DEMO_POS": "129,134", "AURORA_REZ_EFFECT": "1", "TWILIGHT_MIST_CHECK": "1"}, "350,375,400",
     b"twilight-mist enabled=true"),
    ("mist-loaded", {"AURORA_DEMO_REZ_EFFECT": "cold", "AURORA_DEMO_POS": "129,134", "AURORA_REZ_EFFECT": "1", "TWILIGHT_MIST_CHECK": "1"}, 600,
     b"twilight-mist enabled=true"),
    ("mist-off", {"AURORA_DEMO_REZ_EFFECT": "cold", "AURORA_DEMO_POS": "129,134", "AURORA_REZ_EFFECT": "0", "TWILIGHT_MIST_CHECK": "1"}, 360,
     b"twilight-mist enabled=false faces=0"),
]
def finder_limits():
    # Reproduce Finder's low soft limit; the viewer must raise its own limit.
    _, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
    resource.setrlimit(resource.RLIMIT_NOFILE, (min(256, hard), hard))

def run_scenario(mode, extra, frames, expected):
    capture = out / f"twilight-{mode}.png"
    env = dict(os.environ, AURORA_DEMO="1", TWILIGHT_OFFLINE_TEST="1", AURORA_CAPTURE=str(capture),
               AURORA_CAPTURE_EXIT="1", AURORA_CAPTURE_FRAMES=str(frames), **extra)
    try:
        result = subprocess.run([str(binary), "--title", f"Test Twilight {mode} offline"], env=env,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=180, preexec_fn=finder_limits)
    except subprocess.TimeoutExpired as exc:
        (out / f"twilight-{mode}.log").write_bytes(exc.stdout or b"")
        raise SystemExit(f"Offline {mode} timed out; partial log and captures retained")
    (out / f"twilight-{mode}.log").write_bytes(result.stdout)
    captures=([capture.with_name(f"{capture.stem}-{frame}.png") for frame in str(frames).split(",")] if "," in str(frames) else [capture])
    if result.returncode != 0 or not all(path.exists() for path in captures):
        raise SystemExit(f"Offline {mode} smoke test failed; see its log")
    if re.search(rb'(?im)(?:ERROR[^\n]*(?:wgpu|metal|pipeline|queue)|Validation Error|XPC_ERROR_CONNECTION_INTERRUPTED|Too many open files|Device(?:Lost| lost)|Shader compilation failed)', result.stdout):
        raise SystemExit(f"Offline {mode} reported a graphics/resource error; see its log")
    if expected not in result.stdout:
        raise SystemExit(f"Offline {mode} did not reach the requested state")
    if b"twilight-skin name=twilight bars=true inventory=true" not in result.stdout and frames == 760 and mode != "photo":
        raise SystemExit("Twilight skin or desktop layout missing")
    if mode=="rlva-camera":
        state=re.search(rb"RLVa demo: no-mouselook, frame 880[^\n]*mouselook=false, cursor held=false",result.stdout)
        if not state: raise SystemExit("RLVa camera restriction was not enforced")
    if mode == "movement" and b"twilight-small-steps held=true wire=true run=true" not in result.stdout:
        raise SystemExit("Small steps or Shift override failed")
    if mode == "pointer" and b"twilight-pointer-stable true" not in result.stdout:
        raise SystemExit("Camera direction changed after recapturing the pointer")
    if mode=="pointer" and b"twilight-input resumed=true chat_paused=true alt_paused=true" not in result.stdout:
        raise SystemExit("Raw mouse motion, chat close or Alt handoff failed")
    if mode == "chat-hidden":
        corner = re.search(rb"twilight-corner-chat visible=true lines=(\d+)", result.stdout)
        if not corner or int(corner[1]) == 0:
            raise SystemExit("Closed chat did not draw its lower-corner feed")
    if mode == "chat" and b"twilight-corner-chat visible=true" in result.stdout:
        raise SystemExit("Corner feed stayed visible under the open chat panel")
    if mode == "mist":
        match = re.search(rb"twilight-mist enabled=true faces=(\d+)", result.stdout)
        if not match or int(match[1]) == 0:
            raise SystemExit("Mist did not reach any loading faces")
    capture=captures[-1]
    if capture.read_bytes()[:8] != b"\x89PNG\r\n\x1a\n":
        raise SystemExit(f"Invalid {mode} capture")
    # Asset Workspace covers the world. Its deliberately grey demo cube
    # must be visible in the actual 3D preview, rather than have world colour.
    panel_modes={"workspace","main-menu","quick-prefs","settings","bulk","build"}
    stats = (check_scene(capture, region=(0.71, 0.34, 0.94, 0.60), require_colour=False)
             if mode == "asset" else check_scene(capture,require_colour=mode not in panel_modes))
    if mode=="workspace":
        for tab in range(5):
            if f"twilight-workspace tab=Some({tab})".encode() not in result.stdout: raise SystemExit(f"Workspace tab {tab} did not open")
        if b"twilight-inventory detached=true open=true" not in result.stdout: raise SystemExit("Detached inventory closed instead of staying available for rezzing")
        if b"twilight-inventory combined=true open=true" not in result.stdout: raise SystemExit("Inventory did not rejoin the appearance screen")
        if b"twilight-appearance preview=true" not in result.stdout: raise SystemExit("Appearance did not produce a real 3D avatar model")
        for path in captures: check_scene(path,require_colour=False)
    if mode=="mist":
        for path in captures: check_scene(path)
        if captures[0].read_bytes()==captures[-1].read_bytes(): raise SystemExit("Arrival effect captures did not change over time")
    print(f"Scene pixels: {stats}")
    print(f"Captured offline {mode} scene: {capture.name}")

selected={name for name in os.environ.get("TWILIGHT_SMOKE_MODES","").split(",") if name}
failures=[]
for mode, extra, frames, expected in scenarios:
    if selected and mode not in selected: continue
    try:
        run_scenario(mode,extra,frames,expected)
    except (SystemExit,Exception) as exc:
        failures.append(f"{mode}: {exc}")
        print(f"FAILED {mode}: {exc}",flush=True)
if failures:
    raise SystemExit("Offline scene checks failed:\n"+"\n".join(failures))
