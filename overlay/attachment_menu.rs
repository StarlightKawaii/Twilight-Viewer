//! Resolve a list item against the live world, then use the shared attachment menu.
use super::*;

impl App {
    pub(super) fn twilight_attachment_menu(&mut self) {
        let Some((item, pos)) = ui::twilight_equipment::take_menu_request(&self.egui_ctx) else {
            return;
        };
        if !self.in_world() || self.world.rlva.has("showinv") {
            return;
        }
        let Some(idx) = self.world.worn_attachment(&item) else {
            return;
        };
        let Some(object) = self.world.objects.get(idx) else {
            return;
        };
        let key = object.key;
        let point = Scene::object_transform(&self.world, idx, Instant::now(), 0)
            .map(|(p, _, _)| p)
            .unwrap_or(self.world.agent.position);
        if !self.world.rlva_can_designate(idx, Some(point)) {
            return;
        }
        self.object_menu_pick(Some(idx), None, Vec::new(), false);
        self.build.release_menu_selection(&self.world);
        if self.build.open
            && crate::build::menu_selectable(&self.world, idx, false)
            && crate::build::BuildTool::menu_only(&self.world, idx)
        {
            self.build.close(&mut self.world, &mut self.settings.build);
        }
        self.build
            .select_for_menu_near(&mut self.world, &self.settings.build, idx, false, false);
        self.flush_build();
        self.twilight_input.pointer_menu = true;
        self.context_menu = Some(ui::context::ContextMenu {
            pos,
            point,
            target: ui::context::Target::Attachment { key },
            pie_path: Vec::new(),
            pie_input_frame: None,
        });
    }
}
