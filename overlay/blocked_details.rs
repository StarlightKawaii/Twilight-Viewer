//! Friendly names from supplied inventory/object metadata, never guessed.
use super::*;
use crate::blocked_lookup::Requests;
use crate::world::inventory::asset_ids::AssetIds;
impl App {
    pub(super) fn twilight_blocked_details(&mut self, ctx: &egui::Context) {
        if let Some((kind, id)) = ctx.data_mut(|d| {
            let key = egui::Id::unique("twilight-unblock-asset");
            let value = d.get_temp::<(crate::asset_safety::Kind, u128)>(key);
            d.remove::<(crate::asset_safety::Kind, u128)>(key);
            value
        }) {
            if crate::asset_safety::unblock(kind, id) {
                self.scene
                    .retry_safety_asset(kind, uuid::Uuid::from_u128(id));
                for r in self
                    .twilight_safety_records
                    .iter()
                    .filter(|r| r.id == id && r.kind == kind)
                {
                    for id in &r.objects {
                        if let Some(index) = self.world.objects.index_of_uuid(id) {
                            if let Some(o) = self.world.objects.get_mut(index) {
                                o.shape_dirty = true;
                            }
                        }
                    }
                }
            }
        }
        if ctx
            .data_mut(|d| d.remove_temp::<bool>(egui::Id::unique("twilight-open-safety-blocks")))
            .unwrap_or(false)
        {
            self.twilight_input.safety_open = true;
        }
        if !self.twilight_input.safety_open {
            return;
        }
        self.twilight_update_safety_links(ctx);
        let refresh = ctx.data_mut(|d| {
            let key = egui::Id::unique("twilight-refresh-block-details");
            let value = d.get_temp::<(crate::asset_safety::Kind, u128)>(key);
            d.remove::<(crate::asset_safety::Kind, u128)>(key);
            value
        });
        let request_key = egui::Id::unique("twilight-block-metadata-requests");
        let mut requested = ctx
            .data(|d| d.get_temp::<Requests>(request_key))
            .unwrap_or_default();
        let active: std::collections::HashSet<_> = self
            .twilight_safety_records
            .iter()
            .flat_map(|r| r.objects.iter().copied())
            .collect();
        requested.prune(&active);
        if let Some((kind, id)) = refresh {
            requested.force(
                self.twilight_safety_records
                    .iter()
                    .filter(|r| r.id == id && r.kind == kind)
                    .flat_map(|r| r.objects.iter().copied()),
            );
        }
        let key = egui::Id::unique("twilight-block-details-refresh");
        let can_request = ctx
            .data(|d| d.get_temp::<Instant>(key))
            .is_none_or(|at| at.elapsed() >= Duration::from_secs(1));
        if can_request {
            ctx.data_mut(|d| d.insert_temp(key, Instant::now()));
        }
        let mut requests = Vec::new();
        let mut names = Vec::new();
        let ids = AssetIds::diagnostics(&self.world);
        let wanted: std::collections::HashSet<_> = self
            .twilight_safety_records
            .iter()
            .map(|r| uuid::Uuid::from_u128(r.id))
            .collect();
        let inventory_by_asset: std::collections::HashMap<_, _> = self
            .world
            .inventory
            .items
            .values()
            .filter(|it| wanted.contains(&it.asset_id))
            .map(|it| (it.asset_id, it))
            .collect();
        for (number, r) in self.twilight_safety_records.iter().enumerate() {
            let asset = uuid::Uuid::from_u128(r.id);
            let inventory = inventory_by_asset.get(&asset).copied();
            let props = self.twilight_block_properties(&r.objects);
            let generic = aurora_i18n::tr!(
                "twilight-block-unnamed",
                kind = r.kind_label(),
                number = number + 1
            );
            let name = inventory
                .map(|it| it.name.as_str())
                .filter(|n| !n.is_empty() && uuid::Uuid::parse_str(n).is_err())
                .or_else(|| {
                    props
                        .map(|p| p.name.as_str())
                        .filter(|n| !n.is_empty() && uuid::Uuid::parse_str(n).is_err())
                })
                .map(str::to_owned)
                .unwrap_or(generic);
            let owner = inventory
                .map(|it| it.owner)
                .or_else(|| props.map(|p| p.owner_id))
                .or_else(|| {
                    r.objects.iter().find_map(|id| {
                        self.world
                            .objects
                            .index_of_uuid(id)
                            .and_then(|i| self.world.objects.get(i))
                            .map(|o| o.owner_id)
                    })
                });
            let creator = inventory
                .map(|it| it.creator)
                .or_else(|| props.map(|p| p.creator_id));
            let person = |id: Option<uuid::Uuid>| -> String {
                match id.filter(|id| !id.is_nil()) {
                    Some(id) if self.world.rlva_can_name(id) => self.world.social.name_of(&id),
                    Some(_) => aurora_i18n::tr!("twilight-block-hidden-name").to_owned(),
                    None => aurora_i18n::tr!("twilight-block-unknown").to_owned(),
                }
            };
            let owner_label = if inventory.is_some() {
                "twilight-block-owner"
            } else {
                "twilight-block-object-owner"
            };
            let creator_label = if inventory.is_some() {
                "twilight-block-creator"
            } else {
                "twilight-block-object-creator"
            };
            let mut details = vec![
                ids.hide_in(&name),
                format!(
                    "{}: {}",
                    aurora_i18n::text(owner_label),
                    if let Some(group) = inventory
                        .filter(|it| it.group_owned)
                        .map(|it| it.group_id)
                        .or_else(|| props
                            .filter(|p| !p.group_id.is_nil()
                                && (p.owner_id.is_nil() || p.owner_id == p.group_id))
                            .map(|p| p.group_id))
                    {
                        self.world
                            .groups
                            .group(&group)
                            .map(|g| g.name.clone())
                            .unwrap_or_else(|| aurora_i18n::tr!("common-group").to_owned())
                    } else {
                        person(owner)
                    }
                ),
                format!("{}: {}", aurora_i18n::text(creator_label), person(creator)),
            ];
            if let Some(description) = inventory
                .map(|it| it.desc.as_str())
                .or_else(|| props.map(|p| p.description.as_str()))
                .filter(|d| !d.is_empty())
            {
                details.push(ids.hide_in(description));
            }
            details.push(
                aurora_i18n::text(crate::asset_safety::simple_reason(r.kind, r.reason()))
                    .to_owned(),
            );
            ctx.data_mut(|d| {
                d.insert_temp(
                    egui::Id::unique(("twilight-safety-details", r.kind as u8, r.id)),
                    details,
                )
            });
            for id in [owner, creator]
                .into_iter()
                .flatten()
                .filter(|id| !id.is_nil() && self.world.rlva_can_name(*id))
            {
                names.push(id);
            }
            if can_request {
                for id in &r.objects {
                    if (props.is_none_or(|p| !p.full) || requested.is_forced(id))
                        && (self.world.objects.index_of_uuid(id).is_some()
                            || self.world.derender.twilight_property_key(id).is_some())
                    {
                        requests.push(*id);
                    }
                }
            }
        }
        let requests = if can_request {
            requested.schedule(requests, Instant::now(), 8)
        } else {
            Vec::new()
        };
        ctx.data_mut(|d| d.insert_temp(request_key, requested));
        for id in names {
            self.world.social.want_name(id);
        }
        self.twilight_request_block_properties(&requests);
    }
}

impl App {
    pub(super) fn twilight_blacklist_item_details(
        &mut self,
        ctx: &egui::Context,
        p: &crate::theme::Palette,
    ) {
        let key = egui::Id::unique("twilight-blacklist-detail");
        let Some(row) = ctx.data(|d| d.get_temp::<crate::world::derender::RowId>(key)) else {
            return;
        };
        let Some(entry) = self
            .world
            .derender
            .entries()
            .find(|(id, _)| **id == row.id)
            .map(|(_, e)| e.clone())
        else {
            ctx.data_mut(|d| d.remove::<crate::world::derender::RowId>(key));
            return;
        };
        let props = self.twilight_block_properties(&[row.id]);
        let person = |id: Option<uuid::Uuid>| match id.filter(|id| !id.is_nil()) {
            Some(id) if self.world.rlva_can_name(id) => self.world.social.name_of(&id),
            Some(_) => aurora_i18n::tr!("twilight-block-hidden-name").to_owned(),
            None => aurora_i18n::tr!("twilight-block-unknown").to_owned(),
        };
        let owner = props.map(|p| p.owner_id);
        let creator = props.map(|p| p.creator_id);
        let ids = AssetIds::diagnostics(&self.world);
        let group_owner = props
            .filter(|p| !p.group_id.is_nil() && (p.owner_id.is_nil() || p.owner_id == p.group_id))
            .map(|p| p.group_id);
        let name = props
            .map(|p| p.name.as_str())
            .filter(|n| !n.is_empty() && uuid::Uuid::parse_str(n).is_err())
            .unwrap_or(entry.name.as_str());
        let name = if name.is_empty() || uuid::Uuid::parse_str(name).is_ok() {
            aurora_i18n::tr!("blacklist-unknown-object").to_owned()
        } else {
            ids.hide_in(name)
        };
        let mut open = true;
        let mut unblock = false;
        crate::ui::widgets::Floater::new(
            "twilight-block-item-details",
            aurora_i18n::tr!("twilight-block-details"),
            egui::pos2(350.0, 220.0),
            egui::vec2(520.0, 320.0),
        )
        .show(ctx, p, &mut open, |ui| {
            ui.heading(name);
            ui.label(format!(
                "{}: {}",
                aurora_i18n::tr!("twilight-block-object-owner"),
                if let Some(group) = group_owner {
                    self.world
                        .groups
                        .group(&group)
                        .map(|g| g.name.clone())
                        .unwrap_or_else(|| aurora_i18n::tr!("common-group").to_owned())
                } else {
                    person(owner)
                }
            ));
            ui.label(format!(
                "{}: {}",
                aurora_i18n::tr!("twilight-block-object-creator"),
                person(creator)
            ));
            if let Some(props) = props.filter(|p| !p.description.is_empty()) {
                ui.label(ids.hide_in(&props.description));
            }
            ui.label(aurora_i18n::tr!("twilight-block-reason-manual"));
            if !entry.region.is_empty() {
                ui.label(ids.hide_in(&entry.region));
            }
            unblock = ui
                .button(aurora_i18n::tr!("twilight-block-unblock-selected"))
                .clicked();
        });
        for id in [owner, creator]
            .into_iter()
            .flatten()
            .filter(|id| !id.is_nil())
        {
            self.world.social.want_name(id);
        }
        if unblock {
            self.world.remove_blacklist_rows(&[row]);
        }
        if !open || unblock {
            ctx.data_mut(|d| d.remove::<crate::world::derender::RowId>(key));
        }
    }
}

impl App {
    // Reuse Area Search's native full-property read. Deselect only these
    // temporary reads; retain both editing and Inspect's existing selections.
    pub(super) fn twilight_request_block_properties(&mut self, ids: &[uuid::Uuid]) {
        let mut packets = std::collections::HashMap::<aurora_net::RegionHandle, Vec<u32>>::new();
        for id in ids.iter().take(8) {
            let key = self
                .world
                .objects
                .index_of_uuid(id)
                .and_then(|i| self.world.objects.get(i))
                .filter(|o| !o.is_avatar())
                .map(|o| o.key)
                .or_else(|| self.world.derender.twilight_property_key(id));
            if let Some(key) = key {
                packets.entry(key.region).or_default().push(key.local_id);
            }
        }
        let kept = self
            .build
            .highlighted(&self.world)
            .into_iter()
            .map(|(i, _)| i)
            .chain(self.inspect_prims().into_iter().map(|(i, _)| i))
            .filter_map(|i| self.world.objects.get(i).map(|o| o.key))
            .collect();
        for command in super::area_search::property_commands(packets, &kept) {
            self.send(command);
        }
    }
}

impl App {
    pub(super) fn twilight_block_properties(
        &self,
        ids: &[uuid::Uuid],
    ) -> Option<&aurora_net::build::ObjectProps> {
        crate::blocked_lookup::preferred(ids.iter().flat_map(|id| {
            self.build
                .props
                .get(id)
                .into_iter()
                .chain(self.interactions.props.get(id))
                .chain(self.area_search_feed.twilight_property(id))
        }))
    }
}
