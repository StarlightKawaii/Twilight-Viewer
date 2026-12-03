"""Rank scene/avatar texture and mesh relief; quarantine unsafe assets locally."""
import json

def apply(root,read,write,edit):
 b='crates/aurora-viewer/src/'
 for target,overlay in [('adaptive_detail.rs','adaptive_detail.rs'),('asset_safety.rs','asset_safety.rs'),('safety_evidence.rs','safety_evidence.rs'),('crowd_policy.rs','crowd_policy.rs'),('scene/twilight_adaptive.rs','adaptive_scene.rs'),('app/twilight_safety.rs','safety_ui.rs')]:
  write(b+target,(root/'overlay'/overlay).read_text())
 edit(b+'main.rs','mod crowd_policy;','mod crowd_policy;\nmod adaptive_detail;\nmod asset_safety;\nmod safety_evidence;')
 edit(b+'scene/mod.rs','mod twilight_crowd;','mod twilight_crowd;\nmod twilight_adaptive;')
 edit(b+'scene/mod.rs','    twilight_club_frozen: bool,','    twilight_club_frozen: bool,\n    twilight_detail: twilight_adaptive::AdaptiveState,')
 edit(b+'scene/mod.rs','            twilight_club_frozen: false,','            twilight_club_frozen: false,\n            twilight_detail: Default::default(),')
 edit(b+'scene/mod.rs','        // (whatever comes of this sync; what the GPU places leaves below)','''        let lod = if !hud && o.visual_volume().is_mesh() && !o.is_client_preview() && !self.mesh_lod_overrides.contains_key(&o.key) {
            self.twilight_detail.plan.meshes.get(&o.full_id.as_u128()).map_or(lod, |cap| lod.min(*cap))
        } else { lod };
        // (whatever comes of this sync; what the GPU places leaves below)''')
 edit(b+'app.rs','mod twilight_crowd;','mod twilight_crowd;\nmod twilight_safety;')
 edit(b+'app.rs','    twilight_input: twilight::TwilightInput,','    twilight_input: twilight::TwilightInput,\n    twilight_safety_records: Vec<twilight_safety::SafetyRecord>,')
 edit(b+'app.rs','            twilight_input: Default::default(),','            twilight_input: Default::default(),\n            twilight_safety_records: Vec::new(),')
 edit(b+'app.rs','            let club = self.settings.twilight_club_mode || self.twilight_input.crowd.mist;','''            let mut exempt: std::collections::HashSet<_> = exceptions.iter().filter_map(|(id,mode)|matches!(*mode,2|3).then_some(*id)).collect();
            exempt.insert(self.world.agent_id);
            if self.settings.twilight_club_friends { exempt.extend(friends.iter().copied()); }
            let adaptive = self.settings.twilight_auto_graphics && self.in_front() && self.settings.photo_held.is_none() && self.vr_camera.is_none() && !self.world.teleporting;
            let auto_mist = self.scene.twilight_adaptive_plan(&self.world,&exempt,self.twilight_input.crowd.relief_steps(),adaptive);
            let club = self.settings.twilight_club_mode || !auto_mist.is_empty();''')
 edit(b+'app.rs','crate::crowd_policy::should_mist(club, o.full_id == self.world.agent_id,','crate::crowd_policy::should_mist(self.settings.twilight_club_mode || auto_mist.contains(&o.full_id.as_u128()), o.full_id == self.world.agent_id,')
 edit(b+'app.rs','                self.twilight_fae_alert(&ctx, &p);','                self.twilight_safety_observe();\n                self.twilight_fae_alert(&ctx, &p);\n                self.twilight_safety_ui(&ctx);')
 edit(b+'app/twilight_state.rs','    pub(crate) texture_watch:', '    pub(crate) safety_revision: u64,\n    pub(crate) safety_open: bool,\n    pub(crate) texture_watch:')
 edit(b+'app/twilight_menu.rs','            changed |= ui.checkbox(&mut self.settings.twilight_perf_alerts, aurora_i18n::tr!("twilight-lag-alerts")).changed();','''            changed |= ui.checkbox(&mut self.settings.twilight_perf_alerts, aurora_i18n::tr!("twilight-lag-alerts")).changed();
            if ui.button(aurora_i18n::tr!("twilight-safety-title")).clicked(){self.twilight_input.safety_open=true;}''')
 edit(b+'performance_alerts.rs','    Textures,','    Textures,\n    Safety,')
 edit(b+'performance_alerts.rs','        Kind::Scripts =>','        Kind::Safety => ("twilight-alert-safety-title", "twilight-alert-safety-body"),\n        Kind::Scripts =>')
 path=b+'scene/textures.rs'
 edit(path,'    max_resolution: u32,\n','    max_resolution: u32,\n    pub(super) twilight_limits: HashMap<Uuid,u32>,\n')
 edit(path,'            max_resolution: crate::settings::MAX_TEXTURE_RESOLUTION,','            max_resolution: crate::settings::MAX_TEXTURE_RESOLUTION,\n            twilight_limits: Default::default(),')
 edit(path,'            dropped: dropped_fetches,\n            legacy_bump_entries,\n            ..\n        } = self;','            dropped: dropped_fetches,\n            legacy_bump_entries,\n            twilight_limits,\n            ..\n        } = self;')
 edit(path,'            let (want, keep) = wanted(full_px, levels, e, dropped);','''            let (mut want, mut keep) = wanted(full_px, levels, e, dropped);
            // Shared HUD/UI/terrain/preview demand wins; photos bypass relief.
            let adaptive_min = if !full && !e.urgent && e.fixed_px <= 0.0 && !ui_wanted.contains(id) && e.source == TexSource::Asset {
                twilight_limits.get(id).map_or(0,|cap|capped_discard(full_px,*cap,levels))
            } else {0};
            want=want.max(adaptive_min);keep=keep.max(adaptive_min);''')
 edit(path,'                let keep = capped_discard(full_px, max_resolution, levels).min(e.want);','                let keep = capped_discard(full_px, max_resolution, levels).max(adaptive_min).min(e.want);')
 edit(path,'            if e.decoded.is_some_and(|d| d <= u.discard) && !self.legacy_bump_entries.contains_key(&u.id) {','''            let (width,height) = u.staged.as_ref().and_then(|s|s.levels.first().map(|l|(l.width,l.height))).or_else(||u.mips.first().map(|m|(m.0,m.1))).unwrap_or_default();
            let bytes=u.staged.as_ref().map_or_else(||u.mips.iter().map(|m|m.2.len() as u64).sum(),|s|s.bytes());
            let levels=u.staged.as_ref().map_or(u.mips.len(),|s|s.levels.len());
            let reason=crate::asset_safety::texture_reason(width,height,bytes,levels);
            if let Some(reason)=reason {crate::asset_safety::flag(crate::asset_safety::Kind::Texture,u.id.as_u128(),reason);}
            if crate::asset_safety::blocked(crate::asset_safety::Kind::Texture,u.id.as_u128()) {
                e.gone=true;e.failures=4;e.retry_at=None;e.decoded=Some(u.discard);
                Self::settle(&mut self.todo,&mut self.counts,u.id,e);u.retire(&mut self.trash);continue;
            }
            if e.decoded.is_some_and(|d| d <= u.discard) && !self.legacy_bump_entries.contains_key(&u.id) {''')
 edit(path,'                    e.failures += 1;\n                }\n                // (without a slot','''                    e.failures += 1;
                    e.gone=true;
                    crate::asset_safety::flag(crate::asset_safety::Kind::Texture,u.id.as_u128(),"Renderer refused this texture upload (not a global memory-pressure wait)");
                }
                // (without a slot''')
 path=b+'scene/jobs.rs'
 edit(path,'        let pick = !matches!(key, GeomKey::AvatarPart(_) | GeomKey::AvatarMorph { .. });','''        if let GeomKey::Mesh{id,..}=key {
            let vertices=faces.iter().flatten().map(|f|f.vertices.len() as u64).sum();
            let indices=faces.iter().flatten().map(|f|f.indices.len() as u64).sum();
            let valid=(vertices==0 && indices==0) || (min.is_finite() && max.is_finite() && faces.iter().flatten().all(|f|
                f.indices.len()%3==0 && f.indices.iter().all(|i|usize::from(*i)<f.vertices.len()) &&
                f.vertices.iter().all(|v|v.pos.iter().chain(v.uv.iter()).all(|n|n.is_finite())) &&
                f.skin.as_ref().is_none_or(|s|s.len()==f.vertices.len())));
            if let Some(reason)=crate::asset_safety::mesh_reason(vertices,indices,valid){crate::asset_safety::flag(crate::asset_safety::Kind::Mesh,id.as_u128(),reason);}
            if crate::asset_safety::blocked(crate::asset_safety::Kind::Mesh,id.as_u128()){return JobResult::GeometryFailed{key};}
        }
        let pick = !matches!(key, GeomKey::AvatarPart(_) | GeomKey::AvatarMorph { .. });''')
 edit(b+'scene/mod.rs','    fn request_geom(&mut self, key: GeomKey, obj: &Object, need: MeshNeed) -> bool {','''    fn request_geom(&mut self, key: GeomKey, obj: &Object, need: MeshNeed) -> bool {
        if let GeomKey::Mesh{id,..}=key && crate::asset_safety::blocked(crate::asset_safety::Kind::Mesh,id.as_u128()){return false;}''')
 locales=json.loads((root/'overlay/safety_locales.json').read_text())
 for lang,strings in locales.items():
  path='crates/aurora-i18n/locales/'+lang+'.ftl';write(path,read(path)+'\n# Twilight GPU safety\n'+'\n'.join(k+' = '+v for k,v in strings.items())+'\n')
 # Replace prior helper text with the final, resource-aware behaviour.
 original=json.loads((root/'overlay/crowd_locales.json').read_text())
 for lang,strings in original.items():
  path='crates/aurora-i18n/locales/'+lang+'.ftl';s=read(path)
  key='twilight-auto-graphics-help';old=next(l for l in s.splitlines() if l.startswith(key+' = '));edit(path,old,key+' = '+strings[key])
 write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'''

### Twilight cost-ranked relief and GPU asset safety
`adaptive_detail.rs` plans deterministic incremental texture/mesh relief by the
heavier remaining scene/avatar group, then its heaviest member. `scene/twilight_adaptive.rs`
samples at most 128 objects per frame, retains full costs for mist bodies,
protects HUD/own/friend/Always Render assets, and changes only selected scene
texture caps or mesh LOD. Global LOD stays 4. Source size is an estimate, not
proof of frame-time causation. `asset_safety.rs` quarantines invalid/extreme
assets before upload and records non-memory-pressure renderer texture refusals.
It is bounded session state, not an attack detector or GPU-crash attribution.
`safety_evidence.rs` stores typed observations rather than permission-sensitive
display text. `app/twilight_safety.rs` checks current `AssetIds::diagnostics`
rights for headers, evidence, clipboard and native report prefill. Protected
asset IDs become session-only hidden tags; object IDs remain useful for reports.
This uses the same full-permission/local/built-in rule as the inventory tools,
including RLVa texture-view restrictions, without the throttled frame cache.
Only a user's button click opens the native reviewable report form.
''')
 write('TASKS.md',read('TASKS.md')+'''

- [x] Reduce heavy scene/avatar textures first, chosen by measured metadata.
- [x] Add later targeted scene/attachment mesh relief, keeping global LOD max.
- [x] Quarantine unsafe assets and offer local evidence plus manual report review.
- [x] Apply the shared asset-ID permissions to safety display/copy/report paths;
  recheck current rights instead of exporting a stale permission snapshot.
''')
