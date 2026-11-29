//! Twilight's embedded, static login artwork. Never loads a remote image.

pub(super) fn paint(ui: &egui::Ui) -> bool {
    let ctx = ui.ctx();
    let key = egui::Id::unique("twilight-login-artwork");
    let cached = ctx.data(|data| data.get_temp::<Option<egui::TextureHandle>>(key));
    let texture = cached.unwrap_or_else(|| {
        let bytes = include_bytes!("../../../../../assets/branding/twilight-login.png");
        let texture = image::load_from_memory(bytes).ok().map(|image| {
            let image = image.to_rgba8();
            let size = [image.width() as usize, image.height() as usize];
            ctx.load_texture(
                "twilight-login-artwork",
                egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()),
                egui::TextureOptions::LINEAR,
            )
        });
        ctx.data_mut(|data| data.insert_temp(key, texture.clone()));
        texture
    });
    let Some(texture) = texture else { return false };
    let rect = ctx.content_rect();
    let image_aspect = texture.size_vec2().x / texture.size_vec2().y;
    let screen_aspect = rect.width() / rect.height().max(1.0);
    let (width, height) = if screen_aspect > image_aspect {
        (1.0, image_aspect / screen_aspect)
    } else {
        (screen_aspect / image_aspect, 1.0)
    };
    let uv = egui::Rect::from_center_size(egui::pos2(0.5, 0.5), egui::vec2(width, height));
    ctx.layer_painter(egui::LayerId::background())
        .image(texture.id(), rect, uv, egui::Color32::WHITE);
    true
}
