"""Share normal HUD interaction with the free first-person pointer."""

def apply(root, read, write, edit):
    base = 'crates/aurora-viewer/src/'
    app = base + 'app.rs'
    edit(app, 'mod script_clicks;', 'mod script_clicks;\nmod hud_pointer;')
    write(base+'app/hud_pointer.rs', (root/'overlay/hud_pointer.rs').read_text())
    path = base+'app/script_clicks.rs'
    text = read(path)
    start = text.index('    /// Left press in mouselook.\n')
    end = text.index('    /// A press scripts hear:', start)
    write(path, text[:start]+text[end:])
    text = read(app)
    start = text.index('        if self.hud_drag_requested()', text.index('    fn world_press('))
    end = text.index('        // the click combo counts', start)
    original = text[start:end]
    assert 'self.media.on_click(' in original and 'self.activate_object_action(' in original
    write(app, text[:start]+'''        if self.hud_pointer_press(false) || self.gfx.is_none() {
            return;
        }
'''+text[end:])
    edit(app, '''        self.media.on_release(aurora_media::Modifiers {
            control: self.ctrl,
            alt: self.alt,
            shift: self.shift,
            command: self.command,
        });''', '        self.hud_pointer_release();')
    # The media plugin sees the same modifiers on press, move, wheel and up.
    for indent, tail in [('                    ', 'if let Some(c) = self.media.on_hover'),
                         ('                ', 'let ray = if self.media.focus.is_some()')]:
        block = indent+'''let mods = aurora_media::Modifiers {
'''+indent+'''    control: self.ctrl,
'''+indent+'''    alt: self.alt,
'''+indent+'''    shift: self.shift,
'''+indent+'''    command: self.command,
'''+indent+'''};
'''
        # Anchor to the unique hover/wheel region, avoiding unrelated modifiers.
        text = read(app)
        anchor = text.index(tail)
        pos = text.rfind(block, 0, anchor)
        assert pos >= 0 and anchor-pos < 2500
        write(app, text[:pos]+text[pos+len(block):])
    edit(app, '                    if let Some(c) = self.media.on_hover',
         '                    let mods = self.hud_media_modifiers(hud);\n                    if let Some(c) = self.media.on_hover')
    edit(app, '                        self.media.on_scroll(&self.world, &self.scene, ray, depth, steps, mods, hud)',
         '                        let mods = self.hud_media_modifiers(hud);\n                        self.media.on_scroll(&self.world, &self.scene, ray, depth, steps, mods, hud)')
