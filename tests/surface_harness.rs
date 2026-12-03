//! Real egui faces; only the surrounding theme boundary is inert.
mod theme {
    pub struct Palette {
        pub panel: egui::Color32,
        pub bar: egui::Color32,
        pub raised: egui::Color32,
        pub amber: egui::Color32,
        pub violet_light: egui::Color32,
    }
    #[derive(Default)]
    pub struct Theme;
    impl Theme {
        pub fn palette(&self) -> Palette {
            Palette {
                panel: egui::Color32::from_rgb(100, 90, 110),
                bar: egui::Color32::from_rgb(80, 70, 90),
                raised: egui::Color32::from_rgb(110, 100, 120),
                amber: egui::Color32::from_rgb(220, 190, 140),
                violet_light: egui::Color32::from_rgb(190, 170, 220),
            }
        }
    }
}
mod surface_opacity {
    pub fn same_colour(a: egui::Color32, b: egui::Color32) -> bool {
        let alpha = a.a();
        if alpha == 0 {
            return false;
        }
        let margin = 2 + 128 / i32::from(alpha);
        a.to_srgba_unmultiplied()[..3]
            .iter()
            .zip(&b.to_srgba_unmultiplied()[..3])
            .all(|(a, b)| (i32::from(*a) - i32::from(*b)).abs() <= margin)
    }
}
#[path = "../overlay/twilight_surface.rs"]
mod surface;

#[path = "../overlay/ui_raster.rs"]
mod ui_raster;
