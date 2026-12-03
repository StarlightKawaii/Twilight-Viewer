"""Soft seamless stone matching the reference; remove the Pace display."""

def apply(root,read,write,edit):
    b='crates/aurora-viewer/src/'
    write(b+'ui/twilight_surface.rs',(root/'overlay/twilight_surface.rs').read_text())
    write(b+'app/twilight.rs',(root/'overlay/twilight.rs').read_text())
    # The old wrapper also opened menus. Keep those calls under their own
    # name, while the Pace area's paint, hit box and save handler are gone.
    edit(b+'app.rs','                self.show_twilight_pace(&ctx, &p);','                self.show_twilight_overlays(&ctx, &p);')
    for file in (root/'upstream/crates/aurora-i18n/locales').glob('*.ftl'):
        if file.name.startswith('._') or not file.is_file():continue
        path='crates/aurora-i18n/locales/'+file.name
        original=read(path)
        text=''.join(line for line in original.splitlines(keepends=True) if not line.startswith(('twilight-pace =','twilight-pace-help =','twilight-small-steps =','twilight-normal-walk =')))
        if text!=original:write(path,text)
    write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'''

### Twilight soft marble and overlay dispatch
`ui/twilight_surface.rs` samples a periodic, warped multi-scale noise field
into a 512-pixel raster once. Theme changes recolour that field; original
surface alpha is applied once. Soft clouds and sparse hairline veins replace
embossed bands. Repeating lattice values and slopes prevent tile seams.
`App::show_twilight_overlays` opens the menu, quick preferences and acoustic
panel without the removed Pace area. Walking preferences remain available
in Quick Preferences; movement controls are unchanged.
''')
    write('TASKS.md',read('TASKS.md')+'''

## Twilight marble reference follow-up
- [x] Use subtle cloudy marble with fine veins, seamless in both axes, tinted
  by panel/bar/button colours and retaining opacity.
- [x] Remove the onscreen Pace bar while retaining menu/Quick Preferences
  dispatch and the existing walking preferences.
''')
