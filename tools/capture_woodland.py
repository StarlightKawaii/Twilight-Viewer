"""Photograph a fresh offline session of the packaged viewer for each requested scene."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from smoke_image import check_scene

binary = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
out.mkdir(parents=True, exist_ok=True)
scenes = ('observer', 'snow', 'rain', 'setup', 'manual', 'city', 'night', 'about')
for mode in (sys.argv[3:] or scenes):
    if mode not in scenes and mode != 'flurries':
        raise ValueError(f'Unknown woodland scene {mode}')
    scene = 'observer' if mode == 'about' else mode
    name = 'nightly11-about' if mode == 'about' else f'nightly11-woodland-{mode}'
    path = out / f'{name}.png'
    with tempfile.TemporaryDirectory() as home:
        env = dict(os.environ, HOME=home, AURORA_DEMO='1', TWILIGHT_OFFLINE_TEST='1',
                   TWILIGHT_WOODLAND=scene, AURORA_DEMO_POS='98,63',
                   AURORA_DEMO_CLOUDS='fair', AURORA_DEMO_CLOUDS_PITCH='3',
                   AURORA_WINDOW_SIZE='1280,800', AURORA_CAPTURE=str(path),
                   AURORA_CAPTURE_FRAMES='690', AURORA_CAPTURE_EXIT='1')
        if mode in ('observer', 'snow', 'rain', 'night'):
            env['AURORA_DEMO_UI_FEATURE'] = 'off'
        if mode == 'flurries':
            frames = (630, 658, 760, 800, 865, 940)
            env.update(AURORA_DEMO_UI_FEATURE='off', AURORA_DEMO_CLOUDS_PITCH='-10',
                       AURORA_CAPTURE_FRAMES=','.join(map(str, frames)))
        if mode == 'about':
            env['AURORA_DEMO_ABOUT'] = 'info'
        result = subprocess.run([str(binary)], env=env, stdout=subprocess.PIPE,
                                stderr=subprocess.STDOUT, timeout=320)
        log = result.stdout.decode(errors='replace')
        if (result.returncode or f'Woodland demo: {scene}; offline scene;' not in log
                or re.search('Validation Error|Shader compilation failed|Device lost', log, re.I)):
            raise RuntimeError(f'{mode} capture failed ({result.returncode})\n{log[-9000:]}')
        if mode == 'flurries':
            from smoke_image import check_flurries
            check_flurries([out / f'{name}-{n}.png' for n in frames])
            continue
        print(mode, check_scene(path, region=(0.05, 0.07, 0.94, 0.91), require_colour=False), flush=True)
if {'observer', 'snow'}.issubset(sys.argv[3:] or scenes):
    if (out / 'nightly11-woodland-observer.png').read_bytes() == (out / 'nightly11-woodland-snow.png').read_bytes():
        raise ValueError('The observer and personal snow views are identical')
