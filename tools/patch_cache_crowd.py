"""Background texture retention, visibility-first crowd control and fae performance alerts."""
import json

def apply(root,read,write,edit):
    b='crates/aurora-viewer/src/'
    for target,name in [('cache_age.rs','cache_age.rs'),('crowd_policy.rs','crowd_policy.rs'),('performance_alerts.rs','performance_alerts.rs'),('scene/twilight_crowd.rs','crowd_scene.rs'),('app/twilight_crowd.rs','crowd_app.rs'),('app/twilight_state.rs','twilight_state.rs')]:
        write(b+target,(root/'overlay'/name).read_text())
    edit(b+'main.rs','mod graphics_presets;','mod graphics_presets;\nmod crowd_policy;\nmod performance_alerts;')
    path=b+'app.rs'
    edit(path,'mod twilight;','mod twilight;\nmod twilight_crowd;')
    edit(path,'        let disk_cache = crate::cache::DiskCache::new(cache.clone(), settings.cache_size_mb);','        let disk_cache = crate::cache::DiskCache::new(cache.clone(), settings.cache_size_mb);\n        disk_cache.set_retention_days(settings.twilight_texture_days);')
    edit(path,'            self.disk_cache.set_limit_mb(self.settings.cache_size_mb);','            self.disk_cache.set_limit_mb(self.settings.cache_size_mb);\n            self.disk_cache.set_retention_days(self.settings.twilight_texture_days);')
    edit(path,'            self.scene.lod_factor = self.settings.lod_factor;','            self.scene.lod_factor = if self.settings.twilight_auto_graphics && self.settings.photo_held.is_none() { self.twilight_input.crowd.lod_factor() } else { self.settings.lod_factor };')
    edit(path,'        self.autotune_frame(work, held_to);','        self.twilight_crowd_frame(work, held_to);\n        if !self.settings.twilight_auto_graphics { self.autotune_frame(work, held_to); }')
    edit(path,'        // another viewer in front on this card: a window behind draws slowly','''        let cap = if self.settings.twilight_auto_graphics && self.in_front() && !timed
            && !gfx.renderer.vr_engaged() && crate::cli::get().fps_limit.is_none() { 0.0 } else { cap };
        // another viewer in front on this card: a window behind draws slowly''')
    edit(path,'                self.show_twilight_pace(&ctx, &p);','                self.show_twilight_pace(&ctx, &p);\n                self.twilight_fae_alert(&ctx, &p);')
    edit(path,'            self.world.region_alerts.cfg = crate::world::region_alerts::Config {','            self.world.region_alerts.twilight_lag_enabled = self.settings.twilight_perf_alerts;\n            self.world.region_alerts.cfg = crate::world::region_alerts::Config {')
    edit(path,'            self.scene.update_complexity(\n                &self.world,','''            let club = self.settings.twilight_club_mode || self.twilight_input.crowd.mist;
            let mut mist = std::collections::HashSet::new();
            let mut keep = std::collections::HashSet::new();
            for (idx, o) in self.world.objects.avatars() {
                let friend = friends.contains(&o.full_id);
                let exception = exceptions.get(&o.full_id).copied().unwrap_or(0);
                if crate::crowd_policy::should_mist(club, o.full_id == self.world.agent_id, friend, self.settings.twilight_club_friends, exception) {
                    mist.insert(idx);
                    exceptions.insert(o.full_id, 1);
                } else if club && friend && self.settings.twilight_club_friends && exception != 3 {
                    keep.insert(idx);
                }
            }
            let frozen = club && self.settings.twilight_club_freeze && self.twilight_input.crowd.frozen;
            self.scene.set_twilight_crowd(&mut self.world, mist, keep, frozen);
            self.scene.update_complexity(
                &self.world,''')
    edit(path,'                    mode: self.settings.complexity_mode,','                    mode: if club { u8::from(self.settings.twilight_club_friends) } else { self.settings.complexity_mode },')
    path=b+'settings.rs'
    edit(path,'    pub twilight_visual_effects: bool,','''    pub twilight_visual_effects: bool,
    pub twilight_auto_graphics: bool,
    pub twilight_club_mode: bool,
    pub twilight_club_friends: bool,
    pub twilight_club_freeze: bool,
    pub twilight_perf_alerts: bool,
    pub twilight_texture_days: u32,
    /// One-time adoption of the requested maximum object detail.
    #[serde(default)]
    pub twilight_detail_initialized: bool,''')
    edit(path,'            twilight_visual_effects: false,','''            twilight_visual_effects: false,
            twilight_auto_graphics: false,
            twilight_club_mode: false,
            twilight_club_friends: true,
            twilight_club_freeze: true,
            twilight_perf_alerts: true,
            twilight_texture_days: 7,
            twilight_detail_initialized: true,''')
    edit(path,'            lod_factor: 2.0,','            lod_factor: 4.0,')
    edit(path,'        self.lod_factor = self.lod_factor.clamp(0.5, 4.0);','''        if !self.twilight_detail_initialized {
            self.lod_factor = 4.0;
            self.twilight_detail_initialized = true;
        }
        self.twilight_texture_days = self.twilight_texture_days.min(90);
        self.lod_factor = self.lod_factor.clamp(0.5, 4.0);''')
    path=b+'cache.rs'
    edit(path,'use std::path::{Path, PathBuf};','use std::path::{Path, PathBuf};\n#[path = "cache_age.rs"]\nmod cache_age;')
    edit(path,'pub struct DiskCache {','pub struct DiskCache {\n    retention_days: Arc<AtomicU64>,')
    edit(path,'        let usage = Arc::new(AtomicU64::new(0));','        let retention_days = Arc::new(AtomicU64::new(0));\n        let usage = Arc::new(AtomicU64::new(0));')
    edit(path,'            let mut last_walk = Instant::now();','            let retention_days = retention_days.clone();\n            let session_start = SystemTime::now();\n            let mut last_walk = Instant::now();')
    edit(path,'                            let (mut files, mut sizes) = scan(&root);','''                            let (mut files, mut sizes) = scan(&root);
                            // Let the current scene read and mark its cache first.
                            let aged = if session_start.elapsed().unwrap_or_default() >= Duration::from_secs(120) {
                                cache_age::expire(&root, &mut files, retention_days.load(Ordering::Relaxed) as u32, SystemTime::now(), session_start)
                            } else { cache_age::Expired::default() };
                            if aged.files > 0 {
                                sizes[0] = sizes[0].saturating_sub(aged.bytes);
                                *last_trim.lock() = Some((SystemTime::now(), aged.files, aged.bytes));
                                log::info!("cache: expired {} unused texture files ({} MB)", aged.files, aged.bytes / (1024 * 1024));
                            }''')
    edit(path,'        let cache = DiskCache {\n            limit,','        let cache = DiskCache {\n            retention_days,\n            limit,')
    edit(path,'    pub fn set_limit_mb(&self, mb: u32) {','''    pub fn set_retention_days(&self, days: u32) {
        if self.retention_days.swap(u64::from(days.min(90)), Ordering::Relaxed) != u64::from(days.min(90)) { self.trim(); }
    }

    pub fn set_limit_mb(&self, mb: u32) {''')
    path=b+'scene/mod.rs'
    edit(path,'pub mod complexity;','pub mod complexity;\nmod twilight_crowd;')
    edit(path,'    pub too_complex: std::collections::HashSet<usize>,','''    pub too_complex: std::collections::HashSet<usize>,
    twilight_club_mist: HashSet<usize>,
    twilight_club_keep: HashSet<usize>,
    twilight_club_frozen: bool,''')
    edit(path,'            too_complex: Default::default(),','''            too_complex: Default::default(),
            twilight_club_mist: Default::default(),
            twilight_club_keep: Default::default(),
            twilight_club_frozen: false,''')
    edit(path,'    pub is_avatar: bool,','    pub is_avatar: bool,\n    club_mist: bool,')
    edit(path,'        let wearer = Self::wearer_avatar(world, idx);\n        let owner_avatar = wearer.map(|(_, i)| i);','''        let wearer = Self::wearer_avatar(world, idx);
        if !hud && wearer.is_some_and(|(_, av)| self.twilight_club_mist.contains(&av)) {
            self.stop_drawing(renderer, world, idx);
            return;
        }
        let owner_avatar = wearer.map(|(_, i)| i);''')
    edit(path,'        let jelly = self.too_complex.contains(&idx);','        let club_mist = self.twilight_club_mist.contains(&idx);\n        let jelly = self.too_complex.contains(&idx);')
    edit(path,'                    .filter(|p| world.rlva_body_part_visible(o.full_id == world.agent_id, p.name))','                    .filter(|p| world.rlva_body_part_visible(o.full_id == world.agent_id, p.name) && (!club_mist || crate::crowd_policy::body_part(p.name)))')
    edit(path,'            || g.jelly != jelly','            || g.jelly != jelly\n            || g.club_mist != club_mist')
    edit(path,'                if !world.rlva_body_part_visible(o.full_id == world.agent_id, part.name) {','                if !world.rlva_body_part_visible(o.full_id == world.agent_id, part.name) || (club_mist && !crate::crowd_policy::body_part(part.name)) {')
    edit(path,'                let tex = self.shown_bake(renderer, world, idx, part.bake_te);','                let tex = if club_mist { None } else { self.shown_bake(renderer, world, idx, part.bake_te) };')
    edit(path,'                    rec.flags[0] |= flags::FULLBRIGHT;\n                } else if let Some(t) = tex.filter','''                    rec.flags[0] |= flags::FULLBRIGHT;
                    if club_mist && !rlva_silhouette {
                        rec.base_color = [0.6, 0.55, 0.7, 0.65];
                        rec.flags[3] |= flags::TWILIGHT_CLUB_MIST;
                    }
                } else if let Some(t) = tex.filter''')
    edit(path,'                    te_alpha: if hidden { 0.0 } else { 1.0 },','                    te_alpha: if hidden { 0.0 } else if club_mist && !rlva_silhouette { 0.65 } else { 1.0 },')
    edit(path,'                    system: Some(SystemPart::of(part.name)),','                    system: if club_mist && !rlva_silhouette { None } else { Some(SystemPart::of(part.name)) },')
    edit(path,'            g.jelly = jelly;','            g.jelly = jelly;\n            g.club_mist = club_mist;')
    edit(path,'        for &index in self.portals.planes.keys() {\n            avatar_ok[index] = true;\n        }','''        for &index in self.portals.planes.keys() {
            avatar_ok[index] = true;
        }
        // Cheap bodies keep live poses rather than becoming static pictures.
        for &(distance, index) in &avatars {
            if (self.twilight_club_mist.contains(&index) && distance < dd) || self.twilight_club_keep.contains(&index) {
                avatar_ok[index] = true;
            }
        }''')
    edit(path,'            // an impostor keeps its last pose until its picture is nearly','''            // Mist figures sample animation at up to 30 Hz. At sustained
            // very low FPS they hold an existing pose, while their normal
            // clocks and simulator signals above keep advancing.
            if self.twilight_club_mist.contains(&idx) && owner != world.agent_id
                && world.avatar_poses.contains_key(&owner)
                && (self.twilight_club_frozen || self.posed_at.get(&owner).is_some_and(|at| now.saturating_duration_since(*at) < std::time::Duration::from_secs_f32(1.0 / 30.0))) {
                if let Some(s) = self.skeletons.get(&owner) { shape_dz.push((owner, s.shape_dz)); }
                self.motions.insert(owner, motions);
                held.push(owner);
                continue;
            }
            // an impostor keeps its last pose until its picture is nearly''')
    path='crates/aurora-render/src/types.rs'
    edit(path,'    pub const STUDIO_STAGE: u32 = 1 << 29;','    pub const STUDIO_STAGE: u32 = 1 << 29;\n    pub const TWILIGHT_CLUB_MIST: u32 = 1 << 28;')
    path='crates/aurora-render/src/shaders/common.wgsl'
    text=read(path);anchor=next(line for line in text.splitlines() if line.startswith('const FLAG_STUDIO_STAGE:'))
    edit(path,anchor,anchor+'\nconst FLAG_TWILIGHT_CLUB_MIST: u32 = 268435456u;')
    path='crates/aurora-render/src/shaders/object.wgsl'
    edit(path,'    col = rez_apply(rec, in, m.n, col);','    if ((rec.flags.w & FLAG_TWILIGHT_CLUB_MIST) != 0u) { col = twilight_crowd_colour(in.world_pos); }\n    col = rez_apply(rec, in, m.n, col);')
    write(path,read(path)+'\n'+(root/'overlay/crowd_mist.wgsl').read_text())
    path=b+'ui/options/pages/graphics.rs'
    edit(path,'        let p = cx.p;\n        cx.wide().row_with(tr!("twilight-graphics-recommended")','''        cx.toggle(tr!("twilight-auto-graphics"), tr!("twilight-auto-graphics-help"), &field!(twilight_auto_graphics));
        cx.toggle(tr!("twilight-club-mode"), tr!("twilight-club-mode-help"), &field!(twilight_club_mode));
        cx.toggle(tr!("twilight-club-friends"), tr!("twilight-club-mode-help"), &field!(twilight_club_friends));
        cx.toggle(tr!("twilight-club-freeze"), tr!("twilight-auto-graphics-help"), &field!(twilight_club_freeze));
        let p = cx.p;
        cx.wide().row_with(tr!("twilight-graphics-recommended")''')
    path=b+'ui/options/pages/network.rs'
    edit(path,'    cx.group(tr!("ui-options-disk-cache"), |cx| {','''    cx.toggle(tr!("twilight-lag-alerts"), tr!("twilight-lag-alerts-help"), &field!(twilight_perf_alerts));
    cx.group(tr!("ui-options-disk-cache"), |cx| {
        cx.row(tr!("twilight-cache-age"),tr!("twilight-cache-age-help"),&field!(twilight_texture_days),|ui,s| {
            ui.add(egui::Slider::new(&mut s.twilight_texture_days,0..=90).suffix(tr!("twilight-cache-days"))).changed()
        });''')
    path=b+'app/twilight_menu.rs'
    edit(path,'            ui.label(egui::RichText::new("View and movement").color(p.violet_pale));','''            changed |= ui.checkbox(&mut self.settings.twilight_auto_graphics, aurora_i18n::tr!("twilight-auto-graphics")).changed();
            changed |= ui.checkbox(&mut self.settings.twilight_club_mode, aurora_i18n::tr!("twilight-club-mode")).changed();
            changed |= ui.checkbox(&mut self.settings.twilight_club_friends, aurora_i18n::tr!("twilight-club-friends")).changed();
            changed |= ui.checkbox(&mut self.settings.twilight_club_freeze, aurora_i18n::tr!("twilight-club-freeze")).changed();
            changed |= ui.checkbox(&mut self.settings.twilight_perf_alerts, aurora_i18n::tr!("twilight-lag-alerts")).changed();
            if self.twilight_input.crowd.frozen { ui.small(aurora_i18n::tr!("twilight-club-frozen")); }
            ui.separator();
            ui.label(egui::RichText::new("View and movement").color(p.violet_pale));''')
    path=b+'world/region_alerts.rs'
    edit(path,'pub struct RegionAlerts {','''pub struct RegionAlerts {
    pub twilight_lag_enabled: bool,
    pub twilight_pending: Option<crate::performance_alerts::Kind>,
    twilight_watch: crate::performance_alerts::RegionWatch,''')
    edit(path,'    pub(super) fn on_sim_stats_alert(&mut self, stats: &SimStats) {','''    pub(super) fn on_sim_stats_alert(&mut self, handle: aurora_net::RegionHandle, stats: &SimStats) {
        if !self.region_alerts.twilight_lag_enabled { self.region_alerts.twilight_watch.clear(); }
        else if self.main_region == Some(handle) {
            if let Some(kind) = self.region_alerts.twilight_watch.sample(handle, std::time::Instant::now(), stats.get(sim_stat::FPS), stats.get(sim_stat::TIME_DILATION), stats.get(sim_stat::FRAMEMS), stats.get(sim_stat::SCRIPTMS)) {
                let (title,body) = crate::performance_alerts::keys(kind);
                self.notifications.push(Kind::Info, aurora_i18n::text(title), aurora_i18n::text(body), Data::None);
                self.region_alerts.twilight_pending = Some(kind);
            }
        }''')
    edit(b+'world/mod.rs','aurora_net::estate::EstateEvent::Stats { stats, .. } => self.on_sim_stats_alert(stats),','aurora_net::estate::EstateEvent::Stats { handle, stats } => self.on_sim_stats_alert(*handle, stats),')
    for filename in ['crowd_locales.json','alert_locales.json']:
        for lang,values in json.loads((root/'overlay'/filename).read_text()).items():
            rel='crates/aurora-i18n/locales/'+lang+'.ftl'
            write(rel,read(rel)+'\n# Twilight crowd, cache and performance alerts\n'+''.join(k+' = '+v+'\n' for k,v in values.items()))
    write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'''

## Twilight crowd control and texture retention

`crowd_policy.rs` is a pure controller with a 30 FPS floor goal, avatar-first
simplification, delayed freezes, slow restoration and LOD reduction last.
`app/twilight_crowd.rs` supplies active foreground work time, and keeps its
quality changes out of the saved preferences. `scene/twilight_crowd.rs`
refreshes changed avatar families. Mist bodies use three posed system parts,
no bake textures or attachments, 30 Hz sampling, and an existing-pose hold
at very low FPS. Own avatar, explicit full-render choices, friends when kept,
blocked residents and RLVa remain governed by their visibility rules.
The shader uses flag bit 28 of flags.w for inexpensive procedural bands.
`performance_alerts.rs` requires sustained fresh region samples or a genuine
texture-progress stall; notifications are local, rate-limited and never
identify a script culprit. The fae alert has a still Reduced Motion form.
`cache_age.rs` runs in the existing background cache walk. Texture format
groups are kept together, recent/session reads are protected, and links,
temporary files, other cache types and user data are outside age cleanup.
''')
    write('TASKS.md',read('TASKS.md')+'''

## Twilight performance follow-up

- Add optional mist club bodies with friend exemptions and live dancing.
- Add a reversible Auto Graphics toggle, target at least 30 FPS, LOD last.
- Warn separately about sustained server slowdown, accompanying script time
  and stalled texture loading; use a soft fae alert with repeat cooldown.
- Expire texture groups unused for seven days by default, configurable/off,
  in the existing background cache worker; do not clear live user caches now.
- Benchmark real clubs and verify HUD texture alpha with human live testing.
''')
    path=b+'scene/mod.rs'
    edit(path,'    pub max_avatars: usize,','    pub max_avatars: usize,\n    /// Cheap unified above-water sorting; no rigged depth blocking scenery.\n    pub twilight_unified_alpha: bool,')
    edit(path,'            max_avatars: 16,','            max_avatars: 16,\n            twilight_unified_alpha: true,')
    edit(path,'        self.lists.blend_depth = blend_order::sort(&mut self.blend_tmp, blend_order::rigged_apart());','''        // Merge rigged and ordinary above-water faces back-to-front on
        // the inexpensive standard path. Nothing writes rigged depth over
        // scenery awaiting its draw. HUD, underwater and reflection paths
        // retain their separate native ordering.
        self.lists.blend_depth = blend_order::sort(&mut self.blend_tmp, blend_order::rigged_apart() && !self.twilight_unified_alpha);''')
    path=b+'app.rs'
    edit(path,'            self.scene.draw_distance = self.settings.draw_distance;','            self.scene.draw_distance = self.settings.draw_distance;\n            self.scene.twilight_unified_alpha = self.settings.twilight_blend_order() == 0;')
    write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'''
The standard above-water alpha list uses the existing unified CPU sort,
with zero rigged-depth prefix. This follows AYAstorm's group-merge principle
without its OpenGL implementation or new render targets; underwater, HUD,
reflections and exact/stochastic paths retain their own ordering. Correct
composition at every intersecting pixel still requires order-independent
transparency, so the cheap sort is not presented as a universal alpha fix.
''')
