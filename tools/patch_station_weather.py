def apply(root,read,write,edit):
    weather='crates/aurora-viewer/src/weather/mod.rs'
    app='crates/aurora-viewer/src/app.rs'
    ui='crates/aurora-viewer/src/ui/weather_window.rs'
    write('crates/aurora-viewer/src/weather/station.rs',(root/'overlay/station_weather.rs').read_text())
    edit(weather,'use glam::Vec2;', 'pub mod station;\n\nuse glam::Vec2;')
    edit(weather,'pub struct WeatherSettings {','''pub struct WeatherSettings {
    pub station_follow: bool,
    pub station_link: String,
    pub station_bolts: bool,
    #[serde(skip)] pub station_status: String,
    #[serde(skip)] pub station_attempt: u32,
    #[serde(skip)] pub station_now: Option<station::Observation>,''')
    edit(weather,'            enabled: false,\n            precipitation_on: false,','''            station_follow: false, station_link: String::new(), station_bolts: true, station_status: String::new(), station_attempt: 0, station_now: None,
            enabled: false,
            precipitation_on: false,''')
    edit(app,'    weather_saved: crate::weather::WeatherSettings,','    weather_saved: crate::weather::WeatherSettings,\n    station_weather: crate::weather::station::Follow,')
    edit(app,'            weather_saved: Default::default(),','            weather_saved: Default::default(),\n            station_weather: Default::default(),')
    edit(app,'        let chosen = self.settings.weather.in_effect();\n        rlva::rlva_hold_weather(&mut self.weather_now, chosen, self.world.rlva.has("setenv"));','''        let region = self.world.main().filter(|_|self.in_world()).map_or("",|r|r.name.as_str());
        let pos=self.world.agent.position;
        let xy=(pos.x.floor().clamp(0.0,255.0) as u8,pos.y.floor().clamp(0.0,255.0) as u8);
        let (station,status)=self.station_weather.update(&self.settings.weather,region,xy,self.net.runtime(),std::time::Instant::now());
        let locked=self.world.rlva.has("setenv");
        self.settings.weather.station_status=if locked && station.is_some() {"Linked · environment changes are locked".into()} else {status};
        let applied=station.is_some() && !locked;
        self.settings.weather.station_now=if applied { self.station_weather.current().cloned() } else { None };
        let chosen=station.unwrap_or_else(||self.settings.weather.in_effect());
        rlva::rlva_hold_weather(&mut self.weather_now,chosen,locked);
        if applied {self.station_weather.applied(self.net.runtime());}''')
    edit(ui,'    summary(ui, p, w);','''    ui.collapsing("Weather station", |ui| {
        ui.add_enabled(!w.station_link.is_empty(), egui::Checkbox::new(&mut w.station_follow, "Follow station"));
        ui.label("Paste the link from HUD Options → Station link, then press Apply. Your viewer checks every four seconds and shares your metre tile while in the station’s region.");
        let id = ui.make_persistent_id("station-link-draft");
        let (mut draft,mut invalid) = ui.ctx().data_mut(|d| d.get_temp::<(String,bool)>(id))
            .unwrap_or_else(|| (w.station_link.clone(),false));
        if ui.add(egui::TextEdit::singleline(&mut draft).password(true).hint_text("Station HTTPS link")).changed() { invalid=false; }
        ui.horizontal_wrapped(|ui| {
            let apply=ui.add_enabled(!draft.trim().is_empty(), egui::Button::new("Apply"));
            if apply.clicked() {
                invalid=!crate::weather::station::apply_link(w,&draft);
                if !invalid {draft=w.station_link.clone();}
            }
            let label=if invalid { "Invalid link · copy the station HTTPS link from the HUD" }
                else if draft!=w.station_link { "Edited · press Apply to check this link" }
                else if !w.station_follow { "Disconnected" }
                else if w.station_status.is_empty() { "Checking station link…" }
                else {w.station_status.as_str()};
            ui.label(label);
        });
        ui.ctx().data_mut(|d|d.insert_temp(id,(draft,invalid)));
        ui.checkbox(&mut w.station_bolts, "Allow station lightning");
        if w.station_follow {
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut w.snow_settles, "Snow on ground");
                ui.checkbox(&mut w.snow_footprints, "Footprints");
                ui.checkbox(&mut w.snow_on_avatars, "Snow on avatars");
                ui.checkbox(&mut w.ice, "Ice");
                ui.checkbox(&mut w.snow_deep, "Deep snow");
                ui.checkbox(&mut w.puddles, "Puddles");
                ui.checkbox(&mut w.aurora, "Northern lights");
            });
        }
    });
    summary(ui, p, w);''')
    edit(ui, 'let drawn = w.in_effect();', 'let drawn = w.station_now.as_ref().map_or_else(|| w.in_effect(), |station| station.apply(w));')
    edit(ui, 'widgets::switch(ui, p, &mut w.enabled).on_hover_text', 'if w.station_now.is_some() { widgets::switch(ui, p, &mut w.station_follow).on_hover_text("Follow station"); return; }\n                widgets::switch(ui, p, &mut w.enabled).on_hover_text')
    import json
    for path, before, after in json.loads((root/"overlay/station_cloud_edits.json").read_text()):
        edit(path, before, after)
    for path, before, after in json.loads((root/"overlay/station_zip_edits.json").read_text()):
        edit(path, before, after)
    write("crates/aurora-viewer/src/weather/sky.rs",(root/"overlay/weather_sky.rs").read_text())
    for path, before, after in json.loads((root/"overlay/station_sky_edits.json").read_text()):
        edit(path, before, after)
