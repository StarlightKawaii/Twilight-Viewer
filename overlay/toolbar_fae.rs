//! Small, static hover lights reuse the existing cached raster glow.
use crate::theme::Palette;
pub(crate) fn face(ui:&egui::Ui,p:&Palette,rect:egui::Rect,hot:bool,pressed:bool,enabled:bool) {
    let painter=ui.painter();let alpha=if enabled {1.0}else{0.45};
    painter.rect_filled(rect.translate(egui::vec2(0.0,2.0)),7,p.navy.gamma_multiply(0.6*alpha));
    painter.rect_filled(rect,7,if pressed {p.field}else{p.raised}.gamma_multiply(alpha));
    let top=if pressed {p.muted_dim}else{p.violet_pale};let bottom=if pressed {p.violet_pale}else{p.navy};
    painter.line_segment([rect.left_top()+egui::vec2(7.0,1.0),rect.right_top()+egui::vec2(-7.0,1.0)],egui::Stroke::new(1.0,top.gamma_multiply(0.5*alpha)));
    painter.line_segment([rect.left_bottom()+egui::vec2(7.0,-1.0),rect.right_bottom()+egui::vec2(-7.0,-1.0)],egui::Stroke::new(1.0,bottom.gamma_multiply(0.8*alpha)));
    if hot && enabled {
        // Paint stays inside the button: its neighbours retain clear labels.
        let painter=painter.with_clip_rect(rect);
        let orb=egui::Rect::from_center_size(rect.center(),egui::vec2(13.0,13.0));
        painter.add(super::ui_raster::glow_shape(ui.ctx(),p,orb,0.75));
        painter.circle_filled(rect.center()+egui::vec2(0.0,8.0),2.0,p.violet_pale.gamma_multiply(0.8));
        painter.circle_filled(rect.center()+egui::vec2(8.0,-6.0),1.0,p.amber);
    }
}
