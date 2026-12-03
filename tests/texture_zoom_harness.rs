#![allow(dead_code)]
use uuid::Uuid;struct Palette;
#[derive(Clone)]struct TextureView{item:Uuid,fit:bool,zoom:f32}
include!(env!("TWILIGHT_TEXTURE_VIEW"));
fn frame(ctx:&egui::Context,texture:&egui::TextureHandle,events:Vec<egui::Event>)->Vec<(String,egui::Rect)> {
    let output=ctx.run_ui(egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(640.0,450.0))),events,..Default::default()},|ui|{
        texture_view(ui,&Palette,Uuid::from_u128(9),texture);
    });
    fn text(shape:&egui::Shape,list:&mut Vec<(String,egui::Rect)>){match shape {egui::Shape::Vec(shapes)=>for s in shapes{text(s,list)},egui::Shape::Text(s)=>list.push((s.galley.text().into(),egui::Rect::from_min_size(s.pos,s.galley.size()))),_=>{}}}
    let mut list=vec![];for shape in output.shapes{text(&shape.shape,&mut list);}list
}
fn click(ctx:&egui::Context,texture:&egui::TextureHandle,label:&str){
    let list=frame(ctx,texture,vec![]);let at=list.iter().find(|(name,_)|name==label).expect(label).1.center();
    frame(ctx,texture,vec![egui::Event::PointerMoved(at),egui::Event::PointerButton{pos:at,button:egui::PointerButton::Primary,pressed:true,modifiers:Default::default()}]);
    frame(ctx,texture,vec![egui::Event::PointerButton{pos:at,button:egui::PointerButton::Primary,pressed:false,modifiers:Default::default()}]);
}
fn state(ctx:&egui::Context)->TextureView{ctx.data(|d|d.get_temp::<TextureView>(egui::Id::unique("twilight-texture-view"))).unwrap()}
#[test]fn texture_fit_actual_size_and_presets_use_display_zoom_only(){
    let ctx=egui::Context::default();let texture=ctx.load_texture("test-texture",egui::ColorImage::filled([1024,512],egui::Color32::WHITE),Default::default());
    frame(&ctx,&texture,vec![]);frame(&ctx,&texture,vec![]);assert!(state(&ctx).fit&&state(&ctx).zoom<1.0);
    click(&ctx,&texture,aurora_i18n::tr!("twilight-texture-actual"));assert!(!state(&ctx).fit);assert_eq!(state(&ctx).zoom,1.0);
    click(&ctx,&texture,"200%");assert!(!state(&ctx).fit);assert_eq!(state(&ctx).zoom,2.0);
    click(&ctx,&texture,aurora_i18n::tr!("twilight-texture-fit"));assert!(state(&ctx).fit);assert_eq!(texture.size(),[1024,512]);
}
