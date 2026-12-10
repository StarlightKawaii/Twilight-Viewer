"""Apply the Nightly 11 local viewer changes after the base viewer overlays."""
import json
from pathlib import Path

def apply(root, source):
    changed = []
    for name, edits in json.loads((root / 'overlay/personal_weather_edits.json').read_text()).items():
        path = source / name
        contents = path.read_text()
        for before, after in edits:
            if contents.count(before) != 1:
                raise ValueError(f'{name}: expected one match for {before[:80]!r}')
            contents = contents.replace(before, after, 1)
        path.write_text(contents)
        changed.append(name)
    for source_name, target_name in [('personal_weather.rs','weather/personal.rs'), ('demo_woodland.rs','demo_woodland.rs'), ('weather_cities.rs','weather/cities.rs')]:
        name = 'crates/aurora-viewer/src/' + target_name
        (source / name).write_bytes((root / 'overlay' / source_name).read_bytes())
        changed.append(name)
    from weather_city_index import build
    changed.append(build(source))
    return changed
