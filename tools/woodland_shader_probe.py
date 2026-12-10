from pathlib import Path
import json
p=Path('upstream/crates/aurora-render/src/shaders/env.wgsl')
s=p.read_text()
for old,new in json.loads(Path('tools/woodland_shader_probe.json').read_text()):
    assert s.count(old)==1,old
    s=s.replace(old,new)
p.write_text(s)
