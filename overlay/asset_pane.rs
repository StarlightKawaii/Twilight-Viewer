//! Inventory's selected asset, using the existing preview renderer and image cache.
use crate::{theme::Palette, world::inventory::Inventory};
use super::inventory::{InventoryUi, InvAction};
use crate::twilight_asset_preview as preview;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Clone, Default)]
struct State { item: Option<Uuid>, view: aurora_render::preview::View }

pub(crate) fn show(ui: &mut egui::Ui, p: &Palette, inv: &Inventory, st: &mut InventoryUi, images: &HashMap<Uuid, egui::TextureHandle>, actions: &mut Vec<InvAction>) {
    ui.ctx().data_mut(|d|d.remove::<Uuid>(egui::Id::unique("twilight-item-preview-target")));
    ui.heading(aurora_i18n::tr!("twilight-asset-pane"));
    if ui.small_button(aurora_i18n::tr!("twilight-asset-local-workspace")).clicked() { st.twilight_local_assets=true; }
    ui.separator();
    let Some(item)=preview::selected(inv,st.selected) else {
        ui.label(aurora_i18n::tr!("twilight-asset-select")); return;
    };
    let name=st.selected.and_then(|id|inv.items.get(&id)).unwrap_or(item).name.as_str();
    ui.label(egui::RichText::new(name).strong());
    if !preview::allowed(inv,item) {
        ui.label(aurora_i18n::tr!("twilight-asset-preview-denied")); return;
    }
    if item.asset_type==0 {
        st.wanted_images.insert(item.asset_id);
        if let Some(texture)=images.get(&item.asset_id) {
            texture_view(ui,p,item.id,texture);
        } else { ui.spinner(); ui.label(aurora_i18n::tr!("twilight-asset-loading")); }
        return;
    }
    if matches!(item.asset_type,6|49) {
        if preview::studio_blocked(ui.ctx()) {ui.label(aurora_i18n::tr!("twilight-asset-preview-denied"));return;}
        if let Some(ready)=preview::ready(ui.ctx(),item.id,item.asset_id) {
            if let Some(model)=ready.model {
                let key=egui::Id::unique("twilight-selected-asset-view");
                let mut state=ui.ctx().data(|d|d.get_temp::<State>(key)).unwrap_or_default();
                if state.item!=Some(item.id) {state=State{item:Some(item.id),..Default::default()};}
                state.view.background=[f32::from(p.field.r())/255.0,f32::from(p.field.g())/255.0,f32::from(p.field.b())/255.0,1.0];
                ui.horizontal_wrapped(|ui|{
                    if ui.button(aurora_i18n::tr!("twilight-asset-reset-view")).clicked(){state.view.reset_camera();}
                    ui.checkbox(&mut state.view.edges,aurora_i18n::tr!("twilight-asset-wireframe"));
                });
                ui.small(aurora_i18n::tr!("twilight-asset-orbit-help"));
                let size=egui::vec2(ui.available_width().max(100.0),ui.available_height().clamp(180.0,800.0));
                aurora_render::preview::paint(ui,egui::Id::unique("twilight-inventory-3d"),model,&mut state.view,size);
                ui.ctx().data_mut(|d|d.insert_temp(key,state));
            } else {
                if ready.message=="twilight-asset-loading" {ui.spinner();}
                ui.label(aurora_i18n::text(ready.message));
            }
        } else {ui.spinner();ui.label(aurora_i18n::tr!("twilight-asset-loading"));}
        return;
    }
    if matches!(item.asset_type,1|7|10|20|21|56) {
        let key=egui::Id::unique("twilight-opened-native-selection");
        let selected=(item.id,item.asset_id);
        if ui.ctx().data(|d|d.get_temp::<(Uuid,Uuid)>(key))!=Some(selected) {
            super::twilight_workspace_layout::preview_item(ui.ctx(),item.id);
            actions.push(InvAction::Preview(item.id,None));
            ui.ctx().data_mut(|d|d.insert_temp(key,selected));
        }
        super::twilight_workspace_layout::item_slot(ui,Some(item.id));
    } else {
        ui.label(aurora_i18n::tr!("twilight-workflow-no-viewer"));
    }
}

#[derive(Clone)]
struct TextureView {item:Uuid,fit:bool,zoom:f32}
fn texture_view(ui:&mut egui::Ui,_p:&Palette,item:Uuid,texture:&egui::TextureHandle) {
    let key=egui::Id::unique("twilight-texture-view");
    let mut state=ui.ctx().data(|d|d.get_temp::<TextureView>(key)).filter(|v|v.item==item).unwrap_or(TextureView{item,fit:true,zoom:1.0});
    let [width,height]=texture.size();
    ui.small(aurora_i18n::tr!("twilight-texture-dimensions",width=width,height=height));
    ui.horizontal_wrapped(|ui| {
        if ui.selectable_label(state.fit,aurora_i18n::tr!("twilight-texture-fit")).clicked(){state.fit=true;}
        if ui.selectable_label(!state.fit && state.zoom==1.0,aurora_i18n::tr!("twilight-texture-actual")).clicked(){state.fit=false;state.zoom=1.0;}
        for percent in [25,50,200,400] {
            if ui.small_button(format!("{percent}%")).clicked(){state.fit=false;state.zoom=percent as f32/100.0;}
        }
    });
    let native=texture.size_vec2();
    let space=(ui.available_size()-egui::vec2(16.0,42.0)).max(egui::Vec2::splat(1.0));
    if state.fit {state.zoom=(space.x/native.x.max(1.0)).min(space.y/native.y.max(1.0)).clamp(0.05,8.0);}
    let mut percent=state.zoom*100.0;
    if ui.add(egui::Slider::new(&mut percent,5.0..=800.0).logarithmic(true).text(aurora_i18n::tr!("twilight-texture-zoom")).suffix(" %")).changed(){state.fit=false;state.zoom=percent/100.0;}
    ui.small(aurora_i18n::tr!("twilight-texture-tip"));
    egui::ScrollArea::both().id_salt("twilight-texture-scroll").auto_shrink([false,false]).show(ui,|ui| {
        ui.add(egui::Image::new(texture).fit_to_exact_size(native*state.zoom));
    });
    ui.ctx().data_mut(|d|d.insert_temp(key,state));
}
