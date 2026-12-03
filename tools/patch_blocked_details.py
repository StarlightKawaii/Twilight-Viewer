"""Named safety refusals with factual ownership and a bounded retry action."""
def apply(root,read,write,edit):
    b='crates/aurora-viewer/src/'
    p=b+'asset_safety.rs'
    write(p,read(p)+'''

/// Clear a session refusal; decoding/upload validation still runs on retry.
pub(crate) fn unblock(kind:Kind,id:u128)->bool {
    let mut s=state().lock().unwrap_or_else(|e|e.into_inner());
    let changed=s.blocked.remove(&(kind,id));
    if changed {s.order.retain(|entry|*entry!=(kind,id));REVISION.fetch_add(1,std::sync::atomic::Ordering::Relaxed);}
    changed
}
pub(crate) fn simple_reason(kind:Kind,reason:&str)->&'static str {
    if reason.contains("Renderer refused") {"twilight-block-reason-gpu"}
    else if reason.contains("exceeds") || reason.contains("ceiling") {match kind {Kind::Texture=>"twilight-block-reason-texture",Kind::Mesh=>"twilight-block-reason-mesh"}}
    else {"twilight-block-reason-invalid"}
}
''')
    p=b+'safety_evidence.rs';edit(p,'    pub(crate) fn kind_label(&self)', '    pub(crate) fn reason(&self)->&str {&self.reason}\n\n    pub(crate) fn kind_label(&self)')
    # UI only asks for a retry; the frame applies it and requests fresh data.
    p=b+'app/twilight_safety.rs'
    source=read(p)
    start=source.index('                            egui::CollapsingHeader::new(format!(')
    end=source.index('                            .id_salt',start)
    source=source[:start]+'''                            let details=ctx.data(|d|d.get_temp::<Vec<String>>(egui::Id::unique(("twilight-safety-details",r.kind as u8,r.id))));
                            let label=details.as_ref().and_then(|v|v.first()).cloned().unwrap_or_else(||aurora_i18n::tr!("twilight-block-unnamed",kind=r.kind_label(),number=i+1));
                            egui::CollapsingHeader::new(label)
'''+source[end:]
    source=source.replace('                                ui.label(r.text(&ids));','''                                if let Some(details)=&details {for line in details.iter().skip(1){ui.label(line);}}
                                if crate::asset_safety::blocked(r.kind,r.id) {
                                    if ui.button(aurora_i18n::tr!("twilight-block-unblock")).clicked(){ctx.data_mut(|d|d.insert_temp(egui::Id::unique("twilight-unblock-asset"),(r.kind,r.id)));}
                                } else {ui.label(aurora_i18n::tr!("twilight-block-unblocked"));}
                                ui.small(aurora_i18n::tr!("twilight-block-retry-help"));
                                ui.collapsing(aurora_i18n::tr!("twilight-block-technical"),|ui|{ui.label(r.text(&ids));});''')
    write(p,source)
    write(b+'app/twilight_blocked_details.rs',(root/'overlay/blocked_details.rs').read_text())
    edit(b+'app.rs','mod twilight_safety;','mod twilight_safety;\nmod twilight_blocked_details;')
    edit(b+'app.rs','                self.twilight_safety_ui(&ctx);','                self.twilight_blocked_details(&ctx);\n                self.twilight_safety_ui(&ctx);')
    p=b+'scene/mod.rs'
    edit(p,'    pub fn head_world(&self, world: &World, id: &Uuid, now: Instant) -> Option<Vec3> {','''    pub(crate) fn retry_safety_asset(&mut self,kind:crate::asset_safety::Kind,id:Uuid) {
        match kind {
            crate::asset_safety::Kind::Texture=>{self.textures.refresh(&id);}
            crate::asset_safety::Kind::Mesh=>{
                self.meshes.retry_failed(&id);
                self.geoms.retain(|key,entry| !matches!(key,GeomKey::Mesh{id:mesh,..} if *mesh==id) || !matches!(entry.state,GeomState::Failed));
            }
        }
    }
    pub fn head_world(&self, world: &World, id: &Uuid, now: Instant) -> Option<Vec3> {''')
    edit(b+'asset_safety.rs','    if width == 0\n        || height == 0\n        || width > 4096','    if width == 0 || height == 0 { return Some("Texture has zero width or height"); }\n    if width > 4096')
    # Link the native blacklist and GPU refusals without duplicating lists.
    p=b+'app/derender.rs'
    edit(p,'        let action = self.blacklist_ui.show(ctx, p, &self.world.derender, &ids, &mut open);','''        let action = self.blacklist_ui.show(ctx, p, &self.world.derender, &ids, &mut open);
        if ctx.data_mut(|d|d.remove_temp::<bool>(egui::Id::unique("twilight-open-safety-blocks"))).unwrap_or(false){self.twilight_input.safety_open=true;}''')
    edit(p,'            None => {}\n        }\n    }','            Some(ui::blacklist::BlacklistAction::Details(row)) => {\n                self.egui_ctx.data_mut(|d|d.insert_temp(egui::Id::unique("twilight-blacklist-detail"),row));\n                self.twilight_request_block_properties(&[row.id]);\n            }\n            None => {}\n        }\n        self.twilight_blacklist_item_details(ctx,p);\n    }')
    p=b+'ui/blacklist.rs';s=read(p)
    s=s.replace('    OpenIgnored,','    OpenIgnored,\n    Details(RowId),',1)
    s=s.replace('            ui.horizontal(|ui| {\n                ui.set_height(BUTTONS);','            ui.horizontal(|ui| {\n                ui.set_height(BUTTONS);\n                if ui.add_enabled(self.selected.len()==1,egui::Button::new(aurora_i18n::tr!("twilight-block-details"))).clicked() {\n                    if let Some(row)=self.selected.iter().next(){action=Some(BlacklistAction::Details(*row));}\n                }',1)
    s=s.replace('aurora_i18n::tr!("blacklist-remove-selected")','aurora_i18n::tr!("twilight-block-unblock-selected")')
    anchor='                    self.header(ui, p);'
    if anchor not in s:raise ValueError('Find native blacklist header insertion')
    s=s.replace(anchor,'''                if ui.button(aurora_i18n::tr!("twilight-block-open-safety")).clicked(){ctx.data_mut(|d|d.insert_temp(egui::Id::unique("twilight-open-safety-blocks"),true));}
'''+anchor,1);write(p,s)
    write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'\nBlocked-asset details use supplied inventory metadata and bounded native\nfull ObjectProperties requests. Names respect live RLVa/asset-ID rules.\nAn unblock retries through the same hard validation limits; it is not a GPU\nsafety override. Object-owner metadata is labelled separately from asset\ncreator metadata; unknown creators are not inferred from the object owner.\n')

    p=b+'ui/blacklist_sound_tests.rs'
    edit(p,'aurora_i18n::tr!("blacklist-remove-selected")','aurora_i18n::tr!("twilight-block-unblock-selected")')

    edit(b+'app/area_search.rs','fn property_commands(packets:', 'pub(super) fn property_commands(packets:')
    p=b+'world/derender.rs'
    edit(p,'    pub fn unnamed(&self) -> Vec<Uuid> {','    pub(crate) fn twilight_property_key(&self,id:&Uuid)->Option<ObjKey> {\n        self.hidden.iter().find_map(|(key,hidden)|hidden.update.as_ref().filter(|u|u.full_id==*id).map(|_|*key))\n    }\n    pub fn unnamed(&self) -> Vec<Uuid> {')
    p=b+'app/derender.rs'
    edit(p,'        log::info!("derender {target} (permanent: {permanent})");','        if !avatar && !self.build.props.get(&target).is_some_and(|p|p.full) {self.twilight_request_block_properties(&[target]);}\n        log::info!("derender {target} (permanent: {permanent})");')
