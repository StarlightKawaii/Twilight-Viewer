"""Use complete right-click gestures in Twilight first person."""


def apply(root, read, write, edit):
    b = 'crates/aurora-viewer/src/'
    write(b+'app/first_person_menu.rs',(root/'overlay/first_person_menu.rs').read_text())
    edit(b+'app.rs','mod hud_pointer;','mod hud_pointer;\nmod first_person_menu;')
    path=b+'app.rs'
    text=read(path)
    start=text.index('        if self.settings.twilight_mmo_interface && self.camera.mouselook() && self.in_world() {',text.index('    fn mouselook_right_button('))
    end=text.index('        if pressed {\n            if !self.camera.mouselook()',start)
    old=text[start:end]
    assert 'self.open_context_menu();' in old and 'self.twilight_input.pointer_menu' in old
    write(path,text[:start]+'''        if self.first_person_right_button(pressed, over_ui) {
            return true;
        }
'''+text[end:])
