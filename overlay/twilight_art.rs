//! Original moon and willow artwork; labels remain native, readable text.
use egui::{Color32,Pos2,Rect,Vec2};
fn texture(ctx:&egui::Context)->Option<egui::TextureHandle> {
    let key=egui::Id::unique("twilight-moon-trim");
    let cached=ctx.data(|data|data.get_temp::<egui::TextureHandle>(key));
    // Texture upload needs the context lock too. Release the data lock first.
    cached.or_else(|| {
        let decoded=image::load_from_memory(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"),"/../../assets/branding/twilight-moon-trim.png"))).ok()?.to_rgba8();
        let size=[decoded.width() as usize,decoded.height() as usize];
        let t=ctx.load_texture("Twilight moon and willow",egui::ColorImage::from_rgba_unmultiplied(size,&decoded),egui::TextureOptions::LINEAR);
        ctx.data_mut(|data|data.insert_temp(key,t.clone()));Some(t)
    })
}
pub(crate) fn header(ui:&mut egui::Ui) {
    if let Some(t)=texture(ui.ctx()) {
        let (rect,_)=ui.allocate_exact_size(Vec2::new(77.0,44.0),egui::Sense::hover());
        ui.painter().image(t.id(),rect,Rect::from_min_max(Pos2::new(0.42,0.0),Pos2::new(1.0,1.0)),Color32::from_white_alpha(190));
    }
}
pub(crate) fn corner(ui:&egui::Ui) {
    if let Some(t)=texture(ui.ctx()) {
        let available=ui.available_rect_before_wrap();
        if available.width()<100.0 {return;}
        let rect=Rect::from_min_size(Pos2::new(available.right()-72.0,available.top()),Vec2::new(72.0,32.0));
        ui.painter().with_clip_rect(available).image(t.id(),rect,Rect::from_min_max(Pos2::new(0.25,0.0),Pos2::new(1.0,1.0)),Color32::from_white_alpha(190));
    }
}
