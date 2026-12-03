#![allow(dead_code)]
mod theme {
    pub struct Palette;
}
mod graphics_safety {
    thread_local! {static SAFE:std::cell::Cell<bool>=const{std::cell::Cell::new(true)};}
    pub struct Limits {
        pub photo_boost: bool,
    }
    pub fn current() -> Limits {
        Limits {
            photo_boost: SAFE.get(),
        }
    }
    pub fn set(v: bool) {
        SAFE.set(v);
    }
}
mod widgets {
    pub fn switch(ui: &mut egui::Ui, _: &crate::theme::Palette, on: &mut bool) -> egui::Response {
        let r = ui.checkbox(on, "");
        ui.ctx()
            .data_mut(|d| d.insert_temp(egui::Id::unique("last-switch"), r.rect));
        r
    }
}
#[path = "../overlay/workflow_controls.rs"]
mod controls;
fn frame(ctx: &egui::Context, events: Vec<egui::Event>, mut body: impl FnMut(&mut egui::Ui)) {
    let _ = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 900.0),
            )),
            events,
            ..Default::default()
        },
        |ui| body(ui),
    );
}
fn click(ctx: &egui::Context, at: egui::Pos2, mut body: impl FnMut(&mut egui::Ui)) {
    frame(
        ctx,
        vec![
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
        &mut body,
    );
    frame(
        ctx,
        vec![egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
        body,
    );
}
#[test]
fn headings_keep_padding_even_when_global_button_padding_is_zero() {
    let ctx = egui::Context::default();
    let labels = ["Twilight", "Explore", "World", "Create", "Photo", "Connect"];
    for _ in 0..3 {
        frame(&ctx, vec![], |ui| {
            ui.spacing_mut().button_padding = egui::Vec2::ZERO;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let mut last: Option<egui::Rect> = None;
                for label in labels {
                    let r = controls::menu_heading(ui, label);
                    let w = ui
                        .fonts_mut(|f| {
                            f.layout_no_wrap(
                                label.into(),
                                egui::FontId::proportional(13.0),
                                egui::Color32::WHITE,
                            )
                        })
                        .size()
                        .x;
                    assert!(r.rect.width() >= w + 23.5);
                    if let Some(before) = last {
                        assert!(r.rect.left() - before.right() >= 7.9);
                    }
                    last = Some(r.rect);
                }
            });
        });
    }
}
#[test]
fn centered_tabs_have_matching_margins() {
    let ctx = egui::Context::default();
    frame(&ctx, vec![], |ui| {
        ui.horizontal(|ui| {
            let bounds = ui.available_rect_before_wrap();
            controls::center_start(ui, &[124.0, 124.0, 164.0, 124.0]);
            let mut rect = egui::Rect::NOTHING;
            for width in [124.0, 124.0, 164.0, 124.0] {
                rect |= ui
                    .allocate_exact_size(egui::vec2(width, 36.0), egui::Sense::hover())
                    .0;
            }
            assert!(((rect.left() - bounds.left()) - (bounds.right() - rect.right())).abs() < 1.0);
        });
    });
}
#[test]
fn quality_switch_is_temporary_independent_and_unavailable_when_unsafe() {
    let ctx = egui::Context::default();
    let p = theme::Palette;
    let (mut quality, mut warned, blur) = (false, false, false);
    let mut draw = |ui: &mut egui::Ui| {
        controls::quality(ui, &p, &mut quality, &mut warned, true);
    };
    frame(&ctx, vec![], &mut draw);
    let r = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::unique("last-switch")))
        .unwrap();
    click(&ctx, r.center(), &mut draw);
    assert!(quality && warned);
    assert!(!blur);
    let mut draw = |ui: &mut egui::Ui| {
        controls::quality(ui, &p, &mut quality, &mut warned, true);
    };
    click(&ctx, r.center(), &mut draw);
    assert!(!quality);
    graphics_safety::set(false);
    warned = false;
    let mut draw = |ui: &mut egui::Ui| {
        controls::quality(ui, &p, &mut quality, &mut warned, true);
    };
    frame(&ctx, vec![], &mut draw);
    click(&ctx, r.center(), &mut draw);
    assert!(!quality && !warned);
}
#[test]
fn appearance_preview_dimensions_stay_inside_small_and_large_panes() {
    for size in [
        egui::vec2(390.0, 330.0),
        egui::vec2(600.0, 500.0),
        egui::vec2(1180.0, 570.0),
    ] {
        for hud in [false, true] {
            let (side, center, height) = controls::equipment_size(size, hud);
            assert!(side * 2.0 + center + 16.0 <= size.x + 0.1);
            assert!(height < size.y);
            assert!(center <= 300.0);
        }
    }
}

#[test]fn first_person_hint_expires_at_five_seconds_without_alt_reset(){
    let ctx=egui::Context::default();
    for (time,active,expected) in [(10.0,true,1.0),(14.0,true,1.0),(14.75,true,0.5),(15.0,true,0.0),(35.0,true,0.0),(36.0,false,0.0),(37.0,true,1.0)] {
        let mut alpha=0.0;
        let _=ctx.run_ui(egui::RawInput{time:Some(time),..Default::default()},|ui|alpha=controls::hint_alpha(ui.ctx(),active));
        assert!((alpha-expected).abs()<0.01,"at {time}: {alpha}, expected {expected}");
    }
}

#[path="../upstream/crates/aurora-viewer/src/twilight_navigation.rs"] mod navigation;
#[test]fn twilight_is_first_in_the_actual_menu_model(){assert_eq!(navigation::GROUPS[0],navigation::Group::Twilight);assert_eq!(navigation::GROUPS.len(),6);}
#[test]fn chat_padding_keeps_content_inside_its_border_and_holds_parent_size(){let ctx=egui::Context::default();frame(&ctx,vec![],|ui|{let outer=ui.available_rect_before_wrap();controls::padded(ui,12.0,|ui|{assert!((ui.max_rect().left()-outer.left()-12.0).abs()<0.1);assert!((outer.right()-ui.max_rect().right()-12.0).abs()<0.1);assert!(ui.clip_rect().contains_rect(ui.max_rect()));ui.allocate_space(egui::vec2(4000.0,2000.0));});assert!(ui.min_rect().width()<=outer.width()+0.1,"content cannot widen the chat window");});}
#[test]fn outstretched_arms_fit_in_a_narrow_avatar_pane_at_default_zoom(){
    for size in [egui::vec2(160.0,420.0),egui::vec2(220.0,400.0),egui::vec2(300.0,300.0),egui::vec2(500.0,300.0)] {
        let distance=3.0*controls::avatar_fit_zoom(size);
        let half_width=distance*(0.75f32*0.5).tan()*size.x/size.y;
        assert!(half_width>1.0,"a unit-radius avatar must fit horizontally at {size:?}");
    }
    assert!(controls::avatar_fit_zoom(egui::vec2(0.0,420.0)).is_finite());
}
