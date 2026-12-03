// Twilight keeps favorite places visible in the traditional map side panel.
impl WorldMapUi {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn twilight_favorite_map(
        &mut self, ui: &mut egui::Ui, p: &Palette, world: &mut World,
        tiles: &mut MapTiles, cam: &MapCamera, opts: &mut MapSettings,
        size: Vec2, actions: &mut Vec<WorldMapAction>,
    ) {
        self.ov.landmarks.refresh(&world.inventory);
        self.want_landmark_folders(&world.inventory);
        let list = std::mem::take(&mut self.ov.landmarks);
        let pins = if opts.world_landmarks { list.pins_filtered(&mut world.landmarks, true) } else { Vec::new() };
        let input = self.map(ui, p, world, tiles, cam, opts, size, Some(&pins));
        let picked = input.pin.map(|(i, double)| (pins[i].index, double));
        if std::env::var("AURORA_DEMO").as_deref() == Ok("1")
            && std::env::var_os("TWILIGHT_FAVORITES_CHECK").is_some() {
            // Once per process, without making any grid request.
            static LOGGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if !pins.is_empty() && !LOGGED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                eprintln!("twilight-favorites pins={} entries={}", pins.len(), list.items.iter().filter(|l| l.favorite).count());
            }
        }
        self.ov.landmarks = list;
        if let Some((index, double)) = picked {
            self.select_landmark(world, index);
            if double && opts.world_double_click_tp && world.rlva_landmark_button_enabled()
                && let Some(l) = self.ov.landmarks.items.get(index) {
                actions.push(WorldMapAction::TeleportLandmark(l.asset));
            }
        }
        self.follow_landmark(world, cam);
    }

    pub(super) fn twilight_favorites_side(&mut self, ui: &mut egui::Ui, p: &Palette, world: &mut World, cam: &MapCamera) {
        self.ov.landmarks.refresh(&world.inventory);
        self.want_landmark_folders(&world.inventory);
        ui.label(egui::RichText::new(aurora_i18n::tr!("common-favorites")).strong().color(p.amber));
        let mut chosen = None;
        egui::ScrollArea::vertical().id_salt("twilight-map-favorites").max_height(138.0).show(ui, |ui| {
            let mut count = 0;
            for (index, l) in self.ov.landmarks.items.iter().enumerate().filter(|(_, l)| l.favorite) {
                count += 1;
                let selected = self.landmark.as_ref().is_some_and(|(id, _, _)| *id == l.item);
                if ui.selectable_label(selected, format!("★ {}", l.name)).clicked() { chosen = Some(index); }
            }
            if count == 0 { ui.small(aurora_i18n::tr!("twilight-map-favorites-empty")); }
        });
        if let Some(index) = chosen { self.select_landmark(world, index); }
        self.follow_landmark(world, cam);
        widgets::divider(ui, p);
    }
}
