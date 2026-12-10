"""Build from the checksum-pinned Nightly 10 source distribution."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import prepare_source
import patch_personal_weather
root = prepare_source.ROOT
source = root / 'upstream'
marker = source / '.twilight-patched.json'
data = json.loads(marker.read_text())
for name, expected in data['files'].items():
    assert prepare_source.digest((source/name).read_bytes()) == expected, name
patch = root / '.github/nightly11-base.patch'
subprocess.run(['patch','--batch','--forward','--fuzz=0','-p1','-i',str(patch)],cwd=source,check=True)
changed = [line[6:] for line in patch.read_text().splitlines() if line.startswith('+++ b/')]
retired='crates/aurora-viewer/src/weather/station.rs'
(source/retired).unlink(missing_ok=True)
data['files'].pop(retired,None)
changed=[p for p in changed if p!=retired]
changed.extend(patch_personal_weather.apply(root,source))
for name in ('twilight-build.txt','twilight-version.txt'):
    target = 'crates/aurora-version/' + name
    if (root/'overlay'/name).is_file():
        (source/target).write_bytes((root/'overlay'/name).read_bytes())
        changed.append(target)
for name in changed:
    data['files'][name] = prepare_source.digest((source/name).read_bytes())
data['patch_sha256'] = prepare_source.patch_digest()
marker.write_text(json.dumps(data, indent=2)+'\n')
prepare_source.prepare(source)
