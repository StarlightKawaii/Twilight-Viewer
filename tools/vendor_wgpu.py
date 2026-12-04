#!/usr/bin/env python3
"""Bundle the exact upstream GPU dependency and its M4 compiler workaround."""
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys

REV = '6c13013b3f9c8a7e45154d45d120ada0cbe55a23'
REPO = 'https://github.com/Aurora-Viewer/wgpu'
PACKAGES = ['naga', 'naga-types', 'wgpu', 'wgpu-core', 'wgpu-core-deps-apple',
            'wgpu-core-deps-emscripten', 'wgpu-core-deps-wasm',
            'wgpu-core-deps-windows-linux-android', 'wgpu-hal', 'wgpu-naga-bridge', 'wgpu-types']


def patched_metal(text):
    anchor = '                log::debug!(\n                    "Naga generated shader'
    if text.count(anchor) != 1:
        raise ValueError('Unrecognized Metal compiler source')
    return text.replace(anchor, '''                // Twilight: Apple M4's Metal compiler can abort while inlining
                // this PBR helper into terrain/creation pipelines. Outlining
                // preserves every lighting calculation and compile option.
                #[cfg(target_os = "macos")]
                let source = source.replace(
                    "metal::float3 shade_pbr(",
                    "__attribute__((noinline))\\nmetal::float3 shade_pbr(",
                );

'''+anchor)


def vendor(source, cargo_home, fetch_if_missing=True):
    dest = source / 'third_party/wgpu'
    marker = dest / '.twilight-vendor.json'
    if marker.exists():
        data = json.loads(marker.read_text())
        device = dest / 'wgpu-hal/src/metal/device.rs'
        if data['revision'] != REV or hashlib.sha256(device.read_bytes()).hexdigest() != data['metal_sha256']:
            raise ValueError('Vendored GPU dependency was changed')
        return
    if dest.exists():
        raise ValueError('Refusing to overwrite an unverified GPU source directory')
    checkout = None
    for candidate in sorted((cargo_home / 'git/checkouts').glob('wgpu-*/*')):
        if not (candidate / 'Cargo.toml').exists():
            continue
        got = subprocess.check_output(['git', '-C', str(candidate), 'rev-parse', 'HEAD'], text=True).strip()
        if got == REV:
            checkout = candidate
            break
    if checkout is None:
        # Still the original lockfile: download, do not compile or update it.
        if not fetch_if_missing:
            raise ValueError('Cargo did not fetch the pinned GPU revision into ' + str(cargo_home))
        subprocess.run(['cargo', 'fetch', '--locked'], cwd=source, check=True,
                       env={**os.environ, 'CARGO_HOME': str(cargo_home.resolve())})
        return vendor(source, cargo_home, fetch_if_missing=False)
    shutil.copytree(checkout, dest, ignore=shutil.ignore_patterns('.git', 'target'))
    device = dest / 'wgpu-hal/src/metal/device.rs'
    device.write_text(patched_metal(device.read_text()))
    paths = {}
    for manifest in dest.rglob('Cargo.toml'):
        text = manifest.read_text()
        package = re.search(r'(?ms)^\[package\]\s*(.*?)(?=^\[|\Z)', text)
        if not package:
            continue
        name = re.search(r'(?m)^name\s*=\s*"([^"]+)"', package[1])
        if name and name[1] in PACKAGES:
            if name[1] in paths:
                raise ValueError(f'Duplicate dependency package {name[1]}')
            paths[name[1]] = manifest.parent.relative_to(source).as_posix()
    if set(paths) != set(PACKAGES):
        raise ValueError(f'Missing GPU packages: {set(PACKAGES)-set(paths)}')
    manifest = source / 'Cargo.toml'
    text = manifest.read_text()
    if 'exclude = ' in text.split('[workspace.package]')[0]:
        raise ValueError('Workspace exclusions need review')
    text = text.replace('members = ["crates/*"]', 'members = ["crates/*"]\nexclude = ["third_party/wgpu"]', 1)
    for name in PACKAGES:
        original = f'{name} = {{ git = "{REPO}", rev = "{REV}" }}'
        if text.count(original) != 1:
            raise ValueError(f'Unexpected {name} patch declaration')
        text = text.replace(original, f'{name} = {{ path = "{paths[name]}" }}')
    manifest.write_text(text)
    lock = source / 'Cargo.lock'
    text = lock.read_text()
    line = f'source = "git+{REPO}?rev={REV}#{REV}"\n'
    if text.count(line) != len(PACKAGES):
        raise ValueError('GPU lockfile source count changed')
    lock.write_text(text.replace(line, ''))
    (dest / 'TWILIGHT-MODIFICATIONS.md').write_text(
        '# Twilight GPU changes\n\nPinned source: '+REPO+' at '+REV+'.\n\n'
        'The macOS Metal compiler marks generated `shade_pbr` as noinline. '
        'This avoids an Apple M4 compiler abort without removing PBR calculations '
        'or changing shader math options. Tested on M4 / macOS 27.2.1. '
        'Original MIT/Apache notices are preserved. Modified 2026-11-29.\n')
    marker.write_text(json.dumps({'repository': REPO, 'revision': REV,
        'metal_sha256': hashlib.sha256(device.read_bytes()).hexdigest()}, indent=2)+'\n')


if __name__ == '__main__':
    vendor(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
