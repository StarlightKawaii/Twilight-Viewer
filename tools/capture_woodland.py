"""Capture the actual packaged viewer in an offline woodland with two independent views."""
from pathlib import Path
import os
import re
import subprocess
import sys
import tempfile
from smoke_image import check_scene

binary, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
out.mkdir(parents=True, exist_ok=True)
for mode in ('observer','snow','rain','setup','manual','city','night','about'):
    with tempfile.TemporaryDirectory() as home:
        path = out / ('nightly11-about.png' if mode=='about' else f'nightly11-woodland-{mode}.png')
        scene = 'observer' if mode=='about' else mode
        env = dict(os.environ, HOME=home, AURORA_DEMO='1', TWILIGHT_OFFLINE_TEST='1',
                   TWILIGHT_WOODLAND=scene, AURORA_DEMO_POS='98,63',
                   AURORA_DEMO_CLOUDS='fair', AURORA_DEMO_CLOUDS_PITCH='3',
                   AURORA_CAPTURE=str(path), AURORA_CAPTURE_FRAMES='240', AURORA_CAPTURE_EXIT='1')
        if mode=='about':env.update(AURORA_DEMO_ABOUT='info',AURORA_CAPTURE_FRAMES='760')
        result = subprocess.run([str(binary)],env=env,stdout=subprocess.PIPE,
                                stderr=subprocess.STDOUT,timeout=230)
        log=result.stdout.decode(errors='replace')
        if result.returncode or f'Woodland demo: {scene}; offline scene;' not in log or not path.exists():
            raise RuntimeError(f'{mode} capture failed ({result.returncode})\n{log[-9000:]}')
        if re.search('Validation Error|Shader compilation failed|Device lost',log,re.I):
            raise RuntimeError(f'{mode} graphics failure\n{log[-9000:]}')
        if mode=='night':
            if path.stat().st_size<10000 or path.read_bytes()[:8]!=bytes.fromhex('89504e470d0a1a0a'):
                raise RuntimeError('Night sky capture was empty')
        else:
            print(mode,check_scene(path,require_colour=mode not in ('setup','manual','city','about')),flush=True)
assert (out/'nightly11-woodland-observer.png').read_bytes() != (out/'nightly11-woodland-snow.png').read_bytes()
