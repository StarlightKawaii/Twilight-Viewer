"""Use the Legacy Viewer's attachment, depth-write and ordinary alpha rules."""

def apply(root, read, write, edit):
    viewer = 'crates/aurora-viewer/src/'
    render = 'crates/aurora-render/src/'
    path = viewer + 'scene/mod.rs'
    edit(path, '    /// Cheap unified above-water sorting; no rigged depth blocking scenery.\n    pub twilight_unified_alpha: bool,\n', '')
    edit(path, '            twilight_unified_alpha: true,\n', '')
    edit(path, '''        // Merge rigged and ordinary above-water faces back-to-front on
        // the inexpensive standard path. Nothing writes rigged depth over
        // scenery awaiting its draw. HUD, underwater and reflection paths
        // retain their separate native ordering.
        self.lists.blend_depth = blend_order::sort(&mut self.blend_tmp, blend_order::rigged_apart() && !self.twilight_unified_alpha);''', '''        // LLDrawPoolAlpha::renderPostDeferred: rigged attachment order first,
        // writing scene depth, then regular alpha back to front. Do not merge
        // these pools: authored clothing/hair layers depend on this order.
        self.lists.blend_depth = blend_order::sort(&mut self.blend_tmp, blend_order::rigged_apart());''')
    edit(viewer + 'app.rs', '\n            self.scene.twilight_unified_alpha = self.settings.twilight_blend_order() == 0;', '')

    path = viewer + 'scene/blend_order.rs'
    source = read(path)
    start = source.index('use std::cmp::Ordering;')
    write(path, '''//! Legacy Viewer alpha composition: LLDrawPoolAlpha::renderPostDeferred /
//! forwardRender, LLPipeline::postSort, LLSpatialGroup::CompareRenderOrder,
//! LLVOAvatar::idleUpdateMisc and LLVolumeGeometryManager::genDrawInfo.
//! Reference: Firestorm_7.2.5, commit 4ac201fdc56127de27de34567286885f4e75d194,
//! indra/newview/{lldrawpoolalpha.cpp,pipeline.cpp,llspatialpartition.h,
//! llvoavatar.cpp,llvovolume.cpp}, originally LGPL 2.1, distributed here GPLv3.
//!
//! Rigged alpha comes first, grouped by avatar identity, in reverse attachment
//! point/insertion order. Faces within a linkset retain their authored order.
//! Those fragments write scene depth at alpha >= 0.004. Ordinary alpha follows
//! back to front without depth writes. HUDs retain their separate +X camera
//! and use pre-water-style blended depth writes with ordinary depth sorting.
//! Optional exact and
//! stochastic modes remain explicit, hardware-gated choices.

''' + source[start:])
    edit(path, '''    /// The local id of its linkset's root: the simulator gives them in
    /// turn, so a later attachment has a greater one.
    pub root: u32,''', '''    /// The root's local insertion serial in its parent's attachment list.
    /// Unlike a simulator local ID or a reused slot, it follows attach order.
    pub root: u64,''')
    edit(path, '''        let (point, root_id) = objects.get(root).map_or((0, 0), |r| (r.attachment_point(), r.key.local_id));''', '''        let (point, root_id) = objects.get(root).map_or((0, 0), |r| (r.attachment_point(), r.parent_order));''')
    before = read(path)
    a = before.index('    /// Drawing order of two rigged meshes of one skeleton:')
    z = before.index('\n}\n\n/// Rigged faces', a)
    write(path, before[:a] + '''    /// LLSpatialGroup::CompareRenderOrder: last point/attachment first.
    /// Facial details follow the same authored order as other attachments.
    fn draw_cmp(&self, other: &RigOrder) -> Ordering {
        other.point.cmp(&self.point)
            .then(other.root.cmp(&self.root))
            .then(self.local.cmp(&other.local))
    }''' + before[z:])
    edit(path, '        _ => Mode::Layers,', '        _ => Mode::Write,')
    edit(path, 'RiggedBlendDepth::Exact if !exact_available => RiggedBlendDepth::Layers,', 'RiggedBlendDepth::Exact if !exact_available => RiggedBlendDepth::Write,')
    source = read(path)
    old = 'assert_eq!(drawable(RiggedBlendDepth::Exact, false), RiggedBlendDepth::Layers);'
    assert source.count(old) == 1
    write(path, source.replace(old, 'assert_eq!(drawable(RiggedBlendDepth::Exact, false), RiggedBlendDepth::Write);'))
    edit(path, '''            .then(b.distance.total_cmp(&a.distance))
            .then(rig_cmp(a.rig, b.rig))''', '''            .then_with(|| {
                if rigged_apart && a.rigged && b.rigged && (a.rig.is_some() || b.rig.is_some()) {
                    // CompareRenderOrder uses avatar identity, never a moving
                    // camera distance, to keep each attachment family together.
                    rig_cmp(a.rig, b.rig)
                } else {
                    b.distance.total_cmp(&a.distance).then(rig_cmp(a.rig, b.rig))
                }
            })''')
    # Update the existing regression cases to the requested reference order.
    edit(path, '''                root,
                local,''', '''                root: u64::from(root),
                local,''')
    edit(path, 'assert_eq!(records(&e), [20, 13, 12, 11, 10, 1]);', 'assert_eq!(records(&e), [13, 12, 11, 10, 20, 1]);')
    edit(path, 'assert_eq!(records(&e), [20, 13, 12, 11, 10]);', 'assert_eq!(records(&e), [13, 12, 11, 10, 20]);')
    edit(path, 'assert_eq!(records(&e), [20, 13, 12, 11, 10, 9]);', 'assert_eq!(records(&e), [13, 12, 11, 10, 20, 9]);')
    edit(path, 'assert_eq!(records(&e), [20, 11, 10, 9]);', 'assert_eq!(records(&e), [11, 10, 20, 9]);')
    edit(path, 'assert_eq!(runs, [1, 4, 5]);', 'assert_eq!(runs, [3, 4, 5]);')
    edit(path, 'assert_eq!(runs, [2, 3, 5]);', 'assert_eq!(runs, [1, 2, 5]);')
    edit(path, 'fn face_details_come_first_in_their_skeleton()', 'fn face_details_follow_the_same_attachment_order()')
    edit(path, 'assert_eq!(records(&e), [21, 20, 11, 13, 12, 10, 14]);', 'assert_eq!(records(&e), [12, 10, 11, 13, 14, 20, 21]);')
    edit(path, 'assert_eq!(quiet, [1, 3, 4]);', 'assert_eq!(quiet, [3, 4, 7]);')
    source = read(path)
    source = source.replace('''    /// Its mesh moves with the face only (`face_detail`): eyelashes,
    /// brows. Drawn before the other rigged meshes of its skeleton, writing
    /// no depth for them (`quiet_runs`), see `draw_cmp`.''', '''    /// Facial-joint classification retained for optional diagnostic modes.
    /// It does not override the compatible attachment drawing order.''')
    source = source.replace('''/// start, are drawn writing depth: the rigged faces, skeleton by skeleton
/// back to front, each in its `RigOrder`, then the others back to front''', '''/// start, are drawn writing depth: rigged faces grouped by skeleton identity,
/// each in its `RigOrder`, then the others back to front''')
    source = source.replace('''    /// distance to its skeleton, retaining attachment order. The comparison''', '''    /// fallback distance without a known skeleton; known rigs use attachment
    /// order independently of distance. The comparison''')
    source = source.replace('''    /// #2121: eyelashes and brows, weighted to the face's joints only, are
    /// drawn before the other rigged meshes of their avatar whatever their
    /// point and attachment order; the others keep the Legacy Viewer's
    /// order, and another avatar's meshes stay apart.''', '''    /// Facial details follow the Legacy Viewer's attachment order too;
    /// neither facial weighting nor camera distance changes that order.''')
    source = source.replace('''    /// By default the rigged faces draw what is half covered, then their
    /// fringes, then the fringes' depth (#1300); the old seconds of `alt`''', '''    /// The compatible default writes alpha depth from 0.004 as drawn.
    /// Optional diagnostic modes remain selectable; old seconds of `alt`''')
    write(path, source)

    path = viewer + 'world/objects.rs'
    edit(path, '    pub full_update_serial: u64,', '''    pub full_update_serial: u64,
    /// Local-only insertion order in the parent's list. Never sent to the grid.
    pub parent_order: u64,''')
    edit(path, '            full_update_serial: 1,', '            full_update_serial: 1,\n            parent_order: 0,')
    edit(path, '    children: FastMap<ObjKey, Vec<usize>>,', '    children: FastMap<ObjKey, Vec<usize>>,\n    parent_serial: u64,')
    edit(path, '''    /// LLVOVolume::isAttachment: a prim worn by an avatar (trees, grass and''', '''    /// A replacement object or a worn-volume point move changes insertion
    /// order. Avatar/tree state bytes have other meanings and must not relink.
    fn attachment_list_changed(&self, update: &ObjectUpdate) -> bool {
        self.full_id != update.full_id
            || (self.state != update.state
                && (self.is_attachment()
                    || (update.pcode == aurora_prim::params::LL_PCODE_VOLUME && update.state != 0)))
    }

    /// LLVOVolume::isAttachment: a prim worn by an avatar (trees, grass and''')
    edit(path, '''        if !v.contains(&idx) {
            v.push(idx);
        }
    }

    fn unlink''', '''        if !v.contains(&idx) {
            v.push(idx);
            // LLViewerJointAttachment::mAttachedObjects is insertion ordered.
            // A persistent local serial survives removals, local-ID changes
            // and slot reuse without rescanning every avatar each frame.
            self.parent_serial = self.parent_serial.saturating_add(1);
            let serial = self.parent_serial;
            if let Some(object) = self.get_mut(idx) {
                object.parent_order = serial;
            }
        }
    }

    fn unlink''')
    # A point move within the same avatar is also a remove/add in the native
    # attachment list, but need not reset its motion smoothing.
    old = '.is_some_and(|o| o.parent_id != u.parent_id || o.parent_region != region);'
    source = read(path)
    assert source.count(old) == 2
    source = source.replace(old, '''.is_some_and(|o| o.parent_id != u.parent_id || o.parent_region != region);
            let attachment_changed = self.get(''' + 'TWILIGHT_INDEX' + ''').is_some_and(|o| o.attachment_list_changed(&u));''')
    source = source.replace('self.get(TWILIGHT_INDEX)', 'self.get(idx)', 1).replace('self.get(TWILIGHT_INDEX)', 'self.get(old)', 1)
    # Restrict this change to the full-update upsert entry point.
    a = source.index('    pub fn upsert_at(')
    z = source.index('    /// Insert a render-only attachment', a)
    body = source[a:z].replace('if parent_changed {', 'if parent_changed || attachment_changed {')
    write(path, source[:a] + body + source[z:])

    path = render + 'renderer.rs'
    edit(path, 'let blend_depth = blend_pipe("blend rigged", true, true, 1.0, wgpu::CompareFunction::Greater);', '''let blend_depth = blend_pipe("blend rigged", true, true, 1.0, wgpu::CompareFunction::GreaterEqual);''')
    edit(path, 'let refl_blend_rigged = pipe(refl_blend_desc("reflection blended rigged", true, wgpu::CompareFunction::Greater));', 'let refl_blend_rigged = pipe(refl_blend_desc("reflection blended rigged", true, wgpu::CompareFunction::GreaterEqual));')
    edit(path, '''        let hud_desc = |label, blend, depth_write| PipeDesc {
            format:''', '''        let hud_desc = |label, blend, depth_write| PipeDesc {
            // GL_LEQUAL translated to reverse Z, also for coplanar HUD layers.
            depth_compare: wgpu::CompareFunction::GreaterEqual,
            format:''')
    edit(path, 'let hud_blend = pipe(hud_desc("HUD blended", Some(wgpu::BlendState::ALPHA_BLENDING), false));', '''// HUDs execute only POOL_ALPHA_PRE_WATER in the Legacy Viewer.
        // forwardRender therefore writes depth for blended HUD pixels too;
        // fs_hud discards transparent holes before any depth is written.
        let hud_blend = pipe(hud_desc("HUD blended", Some(wgpu::BlendState::ALPHA_BLENDING), true));''')
    # Pre-water alpha writes depth while drawing, as forwardRender's explicit
    # POOL_ALPHA_PRE_WATER rule; do not defer it to a separate threshold pass.
    edit(path, 'let blend_under = blend_pipe("blend under water", true, false, 2.0, static_compare);', 'let blend_under = blend_pipe("blend under water", true, true, 2.0, static_compare);')
    edit(path, 'begin_scene_b(&mut encoder, &self.targets, "blend under water", false, false)', 'begin_scene_b(&mut encoder, &self.targets, "blend under water", false, true)')
    # MSAA needs the same minimum alpha in its single-sample water-depth copy.
    edit(path, '''                constants: &[("WATER_CLIP", 2.0)],
                ..base(label, "vs_main", "fs_opaque")''', '''                constants: &[("WATER_CLIP", 2.0), ("DEPTH_CONTACT_ALPHA", 0.004)],
                ..base(label, "vs_main", "fs_opaque")''')
    # The colour pass now writes its actual depth attachment. Keep only the
    # single-sample copy MSAA water sampling needs, avoiding duplicate work.
    edit(path, '    blend_under_depth_msaa: Option<SidedPipelines>,\n', '')
    edit(path, '        let blend_under_depth_msaa = (samples > 1).then(|| under_depth("blend under water msaa depth", samples));\n', '')
    edit(path, '            blend_under_depth_msaa: blend_under_depth_msaa.resolve(&mut done),\n', '')
    edit(path, '''            match (&self.targets.depth_msaa, &self.pipelines.blend_under_depth_msaa) {
                (Some(view), Some(pipes)) => under_depth(&mut encoder, "blend under water msaa depth", view, pipes),
                _ => under_depth(
                    &mut encoder,
                    "blend under water depth",
                    &self.targets.depth_ss,
                    &self.pipelines.blend_under_depth_ss,
                ),
            }
''', '')
    source = read(path)
    a = source.index('        // POOL_ALPHA_PRE_WATER:')
    z = source.index('        let blend_under =', a)
    source = source[:a] + '''        // LLDrawPoolAlpha::forwardRender: pre-water alpha writes depth at
        // the same time as colour, with the usual minimum alpha (0.004).
''' + source[z:]
    a = source.index('        // the depth of the blended faces under the water, drawn after their')
    z = source.index('        let under_depth = |label:', a)
    source = source[:a] + '''        // Single-sample depth for MSAA water/refraction uses the same 0.004
        // threshold as the compatible colour/depth pass.
''' + source[z:]
    a = source.index('        // colour writes no depth, so that none hides another whatever their')
    z = source.index('        let (_, n_under)', a)
    source = source[:a] + '''        // colour writes depth as in POOL_ALPHA_PRE_WATER. With MSAA, a
        // separate single-sample depth copy is kept for water sampling.
''' + source[z:]
    source = source.replace('''    /// their colour, which writes no depth, then their depth into the
    /// single-sampled scene depth and, with MSAA, the multisampled one.''', '''    /// their colour with depth writes, plus a single-sampled depth copy
    /// for water sampling when MSAA is enabled.''')
    write(path, source)

    old = '''The standard above-water alpha list uses the existing unified CPU sort,
with zero rigged-depth prefix. This follows AYAstorm's group-merge principle
without its OpenGL implementation or new render targets; underwater, HUD,
reflections and exact/stochastic paths retain their own ordering. Correct
composition at every intersecting pixel still requires order-independent
transparency, so the cheap sort is not presented as a universal alpha fix.'''
    edit('ARCHITECTURE.md', old, '''The standard alpha path follows the Legacy Viewer's two pools: avatar-grouped
rigged attachments in reverse attachment order, writing scene depth at alpha
0.004, then ordinary faces back to front without depth writes. Local parent
insertion serials preserve attachment order despite local-ID/slot reuse.
Facial details have no special priority. Main, reflection and HUD alpha accept
equal depth (GL_LEQUAL under reverse Z); pre-water alpha writes depth as drawn.
HUD blending remains separate and depth sorted, writing depth at alpha 0.004,
as the native HUD-only POOL_ALPHA_PRE_WATER pass. Transparent holes discard
before depth writes; attachment arrival order is not a HUD layering input. The
earlier unified AYA-inspired merge is removed. Exact/stochastic alternatives
remain explicit and hardware gated. Human live-world comparison is pending.''')
    write('TASKS.md', read('TASKS.md') + '''

## Twilight alpha layering reference
- [x] Replace the unified alpha merge with the Legacy Viewer's rigged-first
  depth-writing order; use native attachment ordering without facial priority.
- [x] Track local parent insertion order rather than guessing from local IDs.
- [x] Accept equal alpha/HUD depths and apply the pre-water depth-write rule.
- [x] Match the HUD-only pre-water pass: blended HUD pixels write depth;
  transparent texels discard before depth writes.
- [ ] Human compare hair, lashes, clothing, glass and HUD texture layers in-world.
''')
