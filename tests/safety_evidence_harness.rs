//! Actual evidence formatter and shared asset-ID policy; no grid or GPU.
#![allow(dead_code)]
extern crate self as aurora_net;
use uuid::Uuid;

// Inventory data boundary only. UUID types stay in the harness's one compiled
// dependency graph; all permission decisions below come from production code.
pub mod inventory {
    #[derive(Default)]
    pub struct InvItem {
        pub id: uuid::Uuid,
        pub asset_id: uuid::Uuid,
        pub owner: uuid::Uuid,
        pub owner_mask: u32,
        pub everyone_mask: u32,
        pub group_owned: bool,
    }
}

mod scene {
    pub mod meshes {
        pub const BLANK_MATERIAL: uuid::Uuid = uuid::Uuid::from_u128(0x1000);
    }
    pub mod avatar {
        pub const BAKES: [(u8, &str, uuid::Uuid); 1] =
            [(0, "test bake", uuid::Uuid::from_u128(0xbabe))];
        pub fn bake_slot_for(id: &uuid::Uuid) -> Option<usize> {
            BAKES.iter().position(|b| b.2 == *id)
        }
    }
    pub mod sounds {
        pub fn is_collision(_: &uuid::Uuid) -> bool {
            false
        }
    }
}
mod gestures {
    pub mod builtins {
        pub const ANIMATIONS: &[(&str, uuid::Uuid)] = &[];
    }
}

mod world {
    pub mod inventory {
        use std::collections::HashMap;
        pub struct Inventory {
            pub owner: uuid::Uuid,
            pub items: HashMap<uuid::Uuid, aurora_net::inventory::InvItem>,
            pub generation: u64,
            pub(crate) full_assets: crate::actual_asset_ids::Cache,
            pub preview_allowed: bool,
        }
        impl Default for Inventory {
            fn default() -> Self {
                Self {
                    owner: uuid::Uuid::nil(),
                    items: HashMap::new(),
                    generation: 0,
                    full_assets: Default::default(),
                    preview_allowed: true,
                }
            }
        }
        impl Inventory {
            pub fn can_preview(&self, _: i8) -> bool {
                self.preview_allowed
            }
        }
        pub mod actions {
            use super::Inventory;
            use aurora_net::inventory::InvItem;
            use uuid::Uuid;
            pub const COPY: u32 = 0x8000;
            pub const MODIFY: u32 = 0x4000;
            pub const TRANSFER: u32 = 0x2000;
            pub const FULL: u32 = COPY | MODIFY | TRANSFER;
            // The actual owner/agent/item rule, extracted without unrelated
            // network and inventory mutation entry points.
            include!(env!("TWILIGHT_ASSET_ACTIONS"));
        }
        pub mod asset_ids {
            pub use crate::actual_asset_ids::*;
        }
    }
    #[derive(Default)]
    pub struct World {
        pub inventory: inventory::Inventory,
        pub local_assets: std::collections::HashMap<uuid::Uuid, ()>,
    }
}
// Only an ignored native timing test refers to this unrelated thumbnail gate.
mod ui {
    pub mod inventory {
        pub mod thumbnail {
            pub fn image_source_allowed(
                _: &crate::Inventory,
                _: &uuid::Uuid,
                _: bool,
                _: bool,
            ) -> bool {
                false
            }
        }
    }
}
pub use world::inventory::{Inventory, actions};
#[path = "../upstream/crates/aurora-viewer/src/world/inventory/asset_ids.rs"]
pub mod actual_asset_ids;
#[path = "../overlay/asset_safety.rs"]
mod asset_safety;
#[path = "../overlay/safety_evidence.rs"]
mod safety_evidence;

mod report_abuse {
    pub const DETAILS_MAX_CHARS: usize = 800;
    #[derive(Debug, PartialEq)]
    pub enum ReportTarget {
        Nothing,
        Object(uuid::Uuid),
    }
}

mod app_checks {
    use super::*;
    use actual_asset_ids::AssetIds;
    #[derive(Default)]
    struct Input {
        safety_open: bool,
    }
    #[derive(Default)]
    struct Form {
        details: String,
    }
    #[derive(Default)]
    struct Report {
        form: Form,
    }
    struct App {
        twilight_input: Input,
        twilight_safety_records: Vec<safety_evidence::Evidence>,
        world: world::World,
        report_abuse: Report,
        opened: Option<report_abuse::ReportTarget>,
    }
    impl App {
        fn open_report_abuse(&mut self, target: report_abuse::ReportTarget) {
            self.opened = Some(target);
        }
    }
    // Actual window and button handlers, compiled with real egui events.
    include!(env!("TWILIGHT_SAFETY_UI"));

    struct Label {
        text: String,
        rect: egui::Rect,
    }
    fn frame(
        ctx: &egui::Context,
        app: &mut App,
        events: Vec<egui::Event>,
    ) -> (Vec<Label>, Vec<String>) {
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 900.0),
                )),
                events,
                ..Default::default()
            },
            |ui| app.twilight_safety_ui(ui.ctx()),
        );
        fn collect(shape: &egui::Shape, out: &mut Vec<Label>) {
            match shape {
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        collect(shape, out);
                    }
                }
                egui::Shape::Text(t) => out.push(Label {
                    text: t.galley.text().to_owned(),
                    rect: egui::Rect::from_min_size(t.pos, t.galley.size()),
                }),
                _ => {}
            }
        }
        let mut labels = Vec::new();
        for s in output.shapes {
            collect(&s.shape, &mut labels);
        }
        let copies = output
            .platform_output
            .commands
            .into_iter()
            .filter_map(|c| match c {
                egui::OutputCommand::CopyText(text) => Some(text),
                _ => None,
            })
            .collect();
        (labels, copies)
    }
    fn click(ctx: &egui::Context, app: &mut App, pos: egui::Pos2) -> Vec<String> {
        let mut copies = Vec::new();
        for pressed in [true, false] {
            copies.extend(
                frame(
                    ctx,
                    app,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::default(),
                        },
                    ],
                )
                .1,
            );
        }
        copies
    }
    pub fn exercise(record: safety_evidence::Evidence, asset: Uuid, object: Uuid, agent: Uuid) {
        let ctx = egui::Context::default();
        for theme in [egui::Theme::Dark, egui::Theme::Light] {
            ctx.style_mut_of(theme, |s| s.animation_time = 0.0);
        }
        let mut app = App {
            twilight_input: Input { safety_open: true },
            twilight_safety_records: vec![record],
            world: Default::default(),
            report_abuse: Default::default(),
            opened: None,
        };
        app.world.inventory.owner = agent;
        app.world.inventory.items.insert(
            Uuid::from_u128(1),
            inventory::InvItem {
                id: Uuid::from_u128(1),
                asset_id: asset,
                owner: agent,
                owner_mask: actions::FULL,
                ..Default::default()
            },
        );
        ctx.data_mut(|d|d.insert_temp(egui::Id::unique(("twilight-safety-details",app.twilight_safety_records[0].kind as u8,asset.as_u128())),vec!["Tiny dress mesh".to_owned(),"Object owner: Test Resident".to_owned(),"Object creator: Test Creator".to_owned(),"Why: This mesh is too large for the safe graphics limit.".to_owned()]));
        for _ in 0..3 {
            frame(&ctx, &mut app, vec![]);
        }
        let labels = frame(&ctx, &mut app, vec![]).0;
        let header = labels
            .iter()
            .find(|l| l.text == "Tiny dress mesh")
            .expect("friendly asset header")
            .rect
            .center();
        click(&ctx, &mut app, header);
        let kind=app.twilight_safety_records[0].kind;
        asset_safety::flag(kind,asset.as_u128(),"test safety refusal");
        let labels=frame(&ctx,&mut app,vec![]).0;
        let refresh=labels.iter().find(|l|l.text=="Refresh details").expect("metadata refresh control").rect.center();
        assert!(click(&ctx,&mut app,refresh).is_empty(),"refresh does not copy or publish an ID");
        assert_eq!(ctx.data(|d|d.get_temp::<(asset_safety::Kind,u128)>(egui::Id::unique("twilight-refresh-block-details"))),Some((kind,asset.as_u128())));
        assert!(asset_safety::blocked(kind,asset.as_u128()),"metadata refresh is not an unblock");
        // Revoke access after the window opened. Header and body must update;
        // the collapsing state survives because it has a stable explicit ID.
        app.world.inventory.items.clear();
        app.world.inventory.generation += 1;
        let labels = frame(&ctx, &mut app, vec![]).0;
        assert!(labels.iter().all(|l| !l.text.contains(&asset.to_string())));
        let copy = labels
            .iter()
            .find(|l| l.text == "Copy evidence")
            .expect("expanded evidence controls")
            .rect
            .center();
        let copies = click(&ctx, &mut app, copy);
        let text = copies.first().expect("native clipboard command");
        assert!(!text.contains(&asset.to_string()));
        assert!(text.contains(&object.to_string()));
        let labels = frame(&ctx, &mut app, vec![]).0;
        let report = labels
            .iter()
            .find(|l| l.text == "Review Linden Lab report")
            .expect("manual report control")
            .rect
            .center();
        click(&ctx, &mut app, report);
        assert_eq!(app.opened, Some(report_abuse::ReportTarget::Object(object)));
        assert!(!app.report_abuse.form.details.contains(&asset.to_string()));
        assert!(app.report_abuse.form.details.contains(&object.to_string()));
    }
}

#[test]
fn evidence_obeys_current_rights_and_keeps_report_object_ids() {
    use actions::{COPY, FULL, MODIFY, TRANSFER};
    use actual_asset_ids::AssetIds;
    use asset_safety::{Flag, Kind};
    use aurora_net::inventory::InvItem;
    let agent = Uuid::from_u128(0xa);
    let asset = Uuid::from_u128(0xabc_1234);
    let nested = Uuid::from_u128(0xdef_5678);
    let object = Uuid::from_u128(0x987_6543);
    let item_id = Uuid::from_u128(1);
    let evidence = |kind| {
        safety_evidence::Evidence::new(
            Flag {
                id: asset.as_u128(),
                kind,
                at: std::time::UNIX_EPOCH,
                reason: format!("test refusal; related asset {nested}"),
            },
            vec![object],
            "Test region".into(),
            [1.0, 2.0, 3.0],
        )
    };
    let cases = [
        ("owner/full", agent, false, FULL, 0, true),
        ("owner/no-copy", agent, false, MODIFY | TRANSFER, 0, false),
        ("owner/no-modify", agent, false, COPY | TRANSFER, 0, false),
        ("owner/no-transfer", agent, false, COPY | MODIFY, 0, false),
        ("group", Uuid::from_u128(0xb), true, FULL, 0, false),
        (
            "group/full-everyone",
            Uuid::from_u128(0xb),
            true,
            FULL,
            FULL,
            true,
        ),
        ("other owner", Uuid::from_u128(0xc), false, FULL, 0, false),
        ("library", Uuid::from_u128(0xd), false, FULL, COPY, false),
        (
            "library/full-everyone",
            Uuid::from_u128(0xd),
            false,
            FULL,
            FULL,
            true,
        ),
    ];
    for language in ["en", "fr", "ja"] {
        aurora_i18n::select(language, None);
        for kind in [Kind::Texture, Kind::Mesh] {
            let record = evidence(kind);
            for (name, owner, group_owned, owner_mask, everyone_mask, shown) in cases {
                let mut world = world::World::default();
                world.inventory.owner = agent;
                world.inventory.items.insert(
                    item_id,
                    InvItem {
                        id: item_id,
                        asset_id: asset,
                        owner,
                        group_owned,
                        owner_mask,
                        everyone_mask,
                        ..Default::default()
                    },
                );
                world.inventory.generation += 1;
                let ids = AssetIds::diagnostics(&world);
                let text = record.text(&ids);
                assert_eq!(
                    text.contains(&asset.to_string()),
                    shown,
                    "{language}/{kind:?}/{name}: {text}"
                );
                assert!(
                    text.contains(&ids.id(asset).to_string()),
                    "display/copy/report use the same tag"
                );
                assert!(
                    !text.contains(&nested.to_string()),
                    "a reason must not leak another protected ID"
                );
                assert!(
                    text.contains(&object.to_string()),
                    "the reported object stays identifiable"
                );
                assert!(
                    text.contains("1970-01-01") && text.contains("Test region"),
                    "catalog must resolve: {text}"
                );
            }
            // Same stored record; fresh permissions win even over a still-
            // populated, throttled frame cache.
            let mut world = world::World::default();
            world.inventory.owner = agent;
            world.inventory.items.insert(
                item_id,
                InvItem {
                    id: item_id,
                    asset_id: asset,
                    owner: agent,
                    owner_mask: FULL,
                    ..Default::default()
                },
            );
            assert!(
                record
                    .text(&AssetIds::diagnostics(&world))
                    .contains(&asset.to_string())
            );
            let _ = AssetIds::per_frame(&world);
            world.inventory.items.remove(&item_id);
            world.inventory.generation += 1;
            assert!(
                world
                    .inventory
                    .recent_full_permission_assets()
                    .contains(&asset)
            );
            assert!(
                !record
                    .text(&AssetIds::diagnostics(&world))
                    .contains(&asset.to_string())
            );
            world.local_assets.insert(asset, ());
            assert!(
                record
                    .text(&AssetIds::diagnostics(&world))
                    .contains(&asset.to_string())
            );
            world.inventory.preview_allowed = false;
            assert!(
                !record
                    .text(&AssetIds::diagnostics(&world))
                    .contains(&asset.to_string()),
                "RLVa texture restriction wins"
            );
            world.inventory.preview_allowed = true;
            world.local_assets.clear();
            assert!(
                !record
                    .text(&AssetIds::diagnostics(&world))
                    .contains(&asset.to_string())
            );
        }
    }
    aurora_i18n::select("en", None);
    // Built-in assets remain public under the texture restriction too.
    let mut world = world::World::default();
    world.inventory.preview_allowed = false;
    let mut record = evidence(Kind::Texture);
    record.id = aurora_prim::te::BLANK_TEXTURE.as_u128();
    assert!(
        record
            .text(&AssetIds::diagnostics(&world))
            .contains(&aurora_prim::te::BLANK_TEXTURE.to_string())
    );
    app_checks::exercise(evidence(Kind::Texture), asset, object, agent);
}
