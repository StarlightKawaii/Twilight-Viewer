"""Apply Twilight's existing artwork to the quit confirmation, preserving its controls."""


def apply(root, read, write, edit):
    b='crates/aurora-viewer/src/'
    path=b+'ui/widgets/workspace.rs'
    edit(path,'pub struct Modal(egui::Modal, Option<(Palette, f32)>);','pub struct Modal(egui::Modal, Option<(Palette, f32)>, Option<egui::Frame>);')
    edit(path,'        Self(egui::Modal::new(id), None)','        Self(egui::Modal::new(id), None, None)')
    edit(path,'        Self(self.0.backdrop_color(Color32::TRANSPARENT), self.1)','        Self(self.0.backdrop_color(Color32::TRANSPARENT), self.1, self.2)')
    edit(path,'    /// Login glass includes the sky and account cards, drawn below the modal.','''    /// A custom local frame; keyboard and modal interaction stay the same.
    pub fn frame(mut self, frame: egui::Frame) -> Self {
        self.2 = Some(frame);
        self
    }

    /// Login glass includes the sky and account cards, drawn below the modal.''')
    edit(path,'''        let mut frame = egui::Frame::popup(&ctx.global_style())
            .inner_margin(18)
            .corner_radius(ctx.global_style().visuals.window_corner_radius);''','''        let custom_frame = self.2.is_some();
        let mut frame = self.2.unwrap_or_else(|| egui::Frame::popup(&ctx.global_style())
            .inner_margin(18)
            .corner_radius(ctx.global_style().visuals.window_corner_radius));''')
    edit(path,'            if self.1.is_none() && style.visuals.window_fill.a() < 255 {','            if !custom_frame && self.1.is_none() && style.visuals.window_fill.a() < 255 {')
    path=b+'ui/exit.rs'
    edit(path,'widgets::Modal::new(id).transparent_backdrop().show(ctx, |ui| {','widgets::Modal::new(id).transparent_backdrop().frame(super::twilight_fae::surface(p)).show(ctx, |ui| {')
    text=read(path)
    assert text.count('widgets::action_button(')==3
    text=text.replace('widgets::action_button(', 'super::twilight_fae::action_button(')
    write(path,text)
    edit(path,'.max(32.0);','.max(36.0);')
    edit(path,'        // Clicking the blurred backdrop leaves the choice open. Escape is','        super::twilight_fae::border(ctx,response.response.layer_id,response.response.rect);\n        // Clicking the blurred backdrop leaves the choice open. Escape is')
    write(b+'ui/twilight_fae.rs',(root/'overlay/fae_widgets.rs').read_text())
