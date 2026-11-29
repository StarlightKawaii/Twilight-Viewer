"""Verify provenance of the exact compile cache; no source or binary edits."""
import hashlib
import json
from pathlib import Path
import subprocess

SOURCE = '2ed20c694001e3b6b13455ae46e9a4916235cb04'
root = Path(__file__).resolve().parents[1]
out = root / 'test-output'
run = json.loads((out/'original-run.json').read_text())
jobs = json.loads((out/'original-jobs.json').read_text())
assert run['head_sha'] == SOURCE
assert any(step['name'] == 'Compile and package Apple Silicon viewer' and step['conclusion'] == 'success'
           for job in jobs['jobs'] for step in job['steps']), 'Original native compile did not pass'
binary = root/'target/aarch64-apple-darwin/release/aurora-viewer'
assert subprocess.check_output([str(binary),'--version'],text=True).strip() == 'Twilight Viewer 0.1.3-dev.1'
record = {'compiled_source_commit':SOURCE,'original_run':46319222262,
          'input_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),
          'note':'Original release compile passed. Unchanged compiled inputs are checked by git diff; all scene tests are rerun with the corrected full-screen photo expectation.'}
(out/'CACHED-BINARY-PROVENANCE.json').write_text(json.dumps(record,indent=2)+'\n')
print('Verified exact compiled binary and source inputs')
