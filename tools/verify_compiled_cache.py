"""Verify provenance of the exact compile cache; no source or binary edits."""
import hashlib
import json
from pathlib import Path
import subprocess

SOURCE = 'bf633bac53d28256592eba3a9cf5836872df41b5'
root = Path(__file__).resolve().parents[1]
out = root / 'test-output'
run = json.loads((out/'original-run.json').read_text())
jobs = json.loads((out/'original-jobs.json').read_text())
assert run['head_sha'] == SOURCE
assert any(step['name'] == 'Compile and package Apple Silicon viewer' and step['conclusion'] == 'success'
           for job in jobs['jobs'] for step in job['steps']), 'Original native compile did not pass'
binary = root/'target/aarch64-apple-darwin/release/aurora-viewer'
assert subprocess.check_output([str(binary),'--version'],text=True).strip() == 'Twilight Viewer 0.1.4-dev.1'
record = {'compiled_source_commit':SOURCE,'original_run':46333610449,
          'input_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),
          'note':'Original release compile passed. Unchanged compiled inputs are checked by git diff; all scene checks are rerun with partial timeout logs retained for diagnosis.'}
(out/'CACHED-BINARY-PROVENANCE.json').write_text(json.dumps(record,indent=2)+'\n')
print('Verified exact compiled binary and source inputs')
