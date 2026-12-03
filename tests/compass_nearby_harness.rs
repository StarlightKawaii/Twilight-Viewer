//! Real compass clip meshes and nearby UI policy, with inert radar data.
#![allow(dead_code)]
mod theme {
    pub struct Palette {
        pub bar: egui::Color32,
        pub amber: egui::Color32,
        pub ink: egui::Color32,
        pub violet_light: egui::Color32,
    }
    #[derive(Default)]
    pub struct Theme;
    impl Theme {
        pub fn palette(&self) -> Palette {
            Palette {
                bar: egui::Color32::BLACK,
                amber: egui::Color32::YELLOW,
                ink: egui::Color32::WHITE,
                violet_light: egui::Color32::LIGHT_BLUE,
            }
        }
    }
}
#[path = "../overlay/ui_raster.rs"]
mod ui_raster;
mod world {
    #[derive(Default)]
    pub struct Rlva {
        pub hidden: bool,
        pub names_hidden: bool,
    }
    impl Rlva {
        pub fn has(&self, key: &str) -> bool {
            (key == "shownearby" && self.hidden) || (key == "shownames" && self.names_hidden)
        }
    }
    pub struct Mutes;
    impl Mutes {
        pub fn is_muted_id(&self, _: &u128) -> bool {
            false
        }
    }
    pub struct World {
        pub rlva: Rlva,
        pub agent_id: u128,
        pub mutes: Mutes,
    }
    pub mod radar {
        pub struct Entry {
            pub id: u128,
            pub left_behind: bool,
            pub range: Option<f32>,
        }
        pub struct Radar(pub Vec<Entry>);
        impl Radar {
            pub fn entries(&self) -> impl Iterator<Item = &Entry> {
                self.0.iter()
            }
        }
        pub struct Ranges {
            pub whisper: f32,
            pub say: f32,
            pub shout: f32,
        }
        pub fn chat_ranges() -> Ranges {
            Ranges {
                whisper: 10.0,
                say: 20.0,
                shout: 100.0,
            }
        }
    }
}
mod ui {
    pub mod layout {
        pub fn work_area(ctx: &egui::Context) -> egui::Rect {
            ctx.content_rect()
        }
    }
    pub mod people {
        pub struct RadarSettings {
            pub show_muted: bool,
            pub limit_range: bool,
            pub range: f32,
            pub name_format: u8,
        }
        pub fn radar_name(w: &crate::world::World, id: &u128, _: u8) -> String {
            if w.rlva.has("shownames") {
                "Anonymous".into()
            } else {
                format!("Person {id}")
            }
        }
    }
}
#[test]
fn nearby_rows_have_no_panel_and_hide_names_and_out_of_range_people() {
    let ctx = egui::Context::default();
    let p = theme::Palette {
        bar: egui::Color32::BLACK,
        amber: egui::Color32::YELLOW,
        ink: egui::Color32::WHITE,
        violet_light: egui::Color32::LIGHT_BLUE,
    };
    let mut w = world::World {
        rlva: world::Rlva::default(),
        agent_id: 1,
        mutes: world::Mutes,
    };
    let radar = world::radar::Radar(vec![
        world::radar::Entry {
            id: 2,
            left_behind: false,
            range: Some(5.0),
        },
        world::radar::Entry {
            id: 3,
            left_behind: false,
            range: Some(70.0),
        },
    ]);
    let settings = ui::people::RadarSettings {
        show_muted: false,
        limit_range: false,
        range: 100.0,
        name_format: 0,
    };
    let mut range = 10.0;
    for mode in 0..3 {
        w.rlva.names_hidden = mode == 1;
        w.rlva.hidden = mode == 2;
        // Area positioning settles on its second pass.
        for _ in 0..2 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(800.0, 600.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    nearby::show(
                        ui.ctx(),
                        &p,
                        &w,
                        &radar,
                        &settings,
                        egui::Rect::from_min_size(
                            egui::pos2(500.0, 20.0),
                            egui::vec2(200.0, 200.0),
                        ),
                        &mut range,
                    );
                },
            );
            output.textures_delta.clear();
            let texts: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Text(t) => Some(t.galley.job.text.clone()),
                    _ => None,
                })
                .collect();
            assert!(!texts.iter().any(|t| t == "Person 3"));
            if mode > 0 {
                assert!(!texts.iter().any(|t| t == "Person 2"));
            }
            assert!(
                !output.shapes.iter().any(|s| match &s.shape {
                    egui::Shape::Rect(r) => r.rect.height() > 60.0 && r.fill.a() > 0,
                    _ => false,
                }),
                "no filled list panel"
            );
        }
    }
}

pub use ui::{layout, people};
#[path = "../overlay/compass.rs"]
mod compass;
#[path = "../overlay/nearby_overlay.rs"]
mod nearby;
