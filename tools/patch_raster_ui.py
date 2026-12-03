"""Prefer cached pixel textures for visible UI surfaces and decoration."""

def apply(root, read, write, edit):
    b = 'crates/aurora-viewer/src/'
    for target, overlay in [
        ('ui/ui_raster.rs', 'ui_raster.rs'),
        ('ui/compass.rs', 'compass.rs'),
        ('ui/twilight_surface.rs', 'twilight_surface.rs'),
        ('app/twilight_crowd.rs', 'crowd_app.rs'),
    ]:
        write(b + target, (root / 'overlay' / overlay).read_text())
    edit(b + 'ui/mod.rs', 'pub(crate) mod compass;',
         'pub(crate) mod compass;\npub(crate) mod ui_raster;')
    write('ARCHITECTURE.md', read('ARCHITECTURE.md') + '''

### Twilight cached raster UI
`ui/ui_raster.rs` builds and caches transparent compass and alert decoration
textures at display density. Compass pixels rotate with the map; upright
cardinal labels use the native font atlas. Alert pulses tint one cached image.
`ui/twilight_surface.rs` caches marble for panel, bar and raised button colours.
Text, input geometry, clipping and accessibility remain native. Textures follow
palette changes and preserve opacity; no external artwork file is required.
''')
    write('TASKS.md', read('TASKS.md') + '''

- [x] Prefer cached raster marble surfaces, compass bezel/ticks and alert glow.
- [x] Keep native text/input and palette/opacity behaviour with raster decoration.
''')
