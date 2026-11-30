//! Original moon and willow artwork; labels remain native, readable text.
use egui::{Color32,Pos2,Rect,Vec2};
pub(crate) fn header(ui: &egui::Ui) {
    let key=egui::Id::unique("twilight-moon-trim");
    let cached=ui.ctx().data(|data|data.get_temp::<egui::TextureHandle>(key));
    // Texture upload needs the context lock too. Release the data lock first.
    let texture=cached.or_else(|| {
        let decoded=image::load_from_memory(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"),"/../../assets/branding/twilight-moon-trim.png"))).ok()?.to_rgba8();
        let size=[decoded.width() as usize,decoded.height() as usize];
        let t=ui.ctx().load_texture("Twilight moon and willow",egui::ColorImage::from_rgba_unmultiplied(size,&decoded),egui::TextureOptions::LINEAR);
        ui.ctx().data_mut(|data|data.insert_temp(key,t.clone()));Some(t)
    });
    if let Some(t)=texture {
        let available=ui.available_rect_before_wrap();
        if available.width()<150.0 {return;}
        let size=Vec2::new(180.0,58.0);
        let r=Rect::from_min_size(Pos2::new(available.right()-size.x,available.top()-10.0),size);
        ui.painter().with_clip_rect(available).image(t.id(),r,Rect::from_min_max(Pos2::ZERO,Pos2::new(1.0,1.0)),Color32::from_white_alpha(160));
    }
}
