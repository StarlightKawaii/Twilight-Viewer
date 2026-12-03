"""Reliable Appearance loading, clearer first-person wording and chat padding."""
import re

def apply(root,read,write,edit):
    b='crates/aurora-viewer/src/'
    write(b+'appearance_presence.rs',(root/'overlay/appearance_presence.rs').read_text())
    edit(b+'main.rs','mod twilight_dressing;','mod twilight_dressing;\nmod appearance_presence;')
    p=b+'twilight_dressing.rs';s=read(p)
    s=s.replace('    checked:Instant,','    checked:Instant,\n    retry:Duration,',1)
    s=s.replace('checked:Instant::now()-Duration::from_secs(2),active:false','checked:Instant::now()-Duration::from_secs(2),retry:Duration::from_millis(650),active:false',1)
    s=s.replace('if active && !self.active {self.checked=Instant::now()-Duration::from_secs(2);}','if active && !self.active {self.checked=Instant::now()-Duration::from_secs(3);self.retry=Duration::from_millis(650);}',1)
    s=s.replace('''                self.key=Some(key);self.snapshot=Some(snapshot);
                ctx.data_mut(|d|d.insert_temp(egui::Id::unique(MODEL),model));''','''                self.snapshot=Some(snapshot);
                if crate::appearance_presence::drawable(&model) {
                    self.key=Some(key);self.retry=Duration::from_millis(650);
                    ctx.data_mut(|d|d.insert_temp(egui::Id::unique(MODEL),model));
                } else {
                    // Missing/hidden body parts are not a completed preview.
                    // Keep the previous visible model while assets recover.
                    self.key=None;self.checked=Instant::now();self.retry=Duration::from_secs(2);
                }''',1)
    s=s.replace('self.checked.elapsed()<Duration::from_millis(650)','self.checked.elapsed()<self.retry',1)
    s=s.replace('input.key.hash(&mut h);','(Arc::as_ptr(&world.avatar_lib) as usize).hash(&mut h);input.key.hash(&mut h);',1)
    s=s.replace('Arc::new(input.prepare(previous))','Arc::new(input.prepare(previous).twilight_t_pose())',1)
    s=s.replace('ctx.data(|d|d.get_temp(egui::Id::unique(MODEL)))','ctx.data(|d|d.get_temp::<Arc<Model>>(egui::Id::unique(MODEL))).filter(|model|crate::appearance_presence::drawable(model))',1)
    write(p,s)
    # Reset only the owned preview snapshot. Both skinned meshes and rigid
    # attachment anchors then use the shaped rest skeleton. No live animation
    # controller, avatar pose, network command or shared library is modified.
    p=b+'shape_editor/preview.rs'
    write(p,read(p)+'''
impl Snapshot {
    /// T-pose uses the shaped rest skeleton, like inspection_pose in
    /// scene/avatar_studio.rs (FSPoserAnimator::resetJoint reference).
    /// Empty pose vectors select rig.local_rot and no animation offsets in
    /// both model() and twilight_joint_world(). The live pose stays untouched.
    pub(crate) fn twilight_t_pose(mut self)->Self {
        self.pose.0.clear();
        self.pose.1.clear();
        self
    }
}
''')
    edit('NOTICE.md','`ik_edit/poser/`, `scene/avatar_studio.rs`','`ik_edit/poser/`, `scene/avatar_studio.rs`, `shape_editor/preview.rs`')
    # Use the selected tab as the host even if a native tool toggled a floater
    # flag during this frame. RLVa remains authoritative.
    p=b+'app.rs'
    edit(p,'                let mut open = self.panels.appearance || docked_appearance;','''                let appearance_tab=ui::twilight_screen::enabled(&ctx) && ui::twilight_screen::active(&ctx)==Some(6);
                let mut open = (self.panels.appearance || docked_appearance || appearance_tab) && !self.rlva_refuses_shortcut(Action::Appearance);''')
    # Loading remains visible; an empty late model cannot turn it into a blank pane.
    p=b+'ui/twilight_equipment.rs';s=read(p)
    s=s.replace('"Loading your avatar…",','aurora_i18n::tr!("twilight-appearance-loading"),',1)
    s=s.replace('''            } else if let Some(model) = crate::twilight_dressing::model(ui.ctx()) {
                let preview''','''            } else if let Some(model) = crate::twilight_dressing::model(ui.ctx()) {
                let fit=super::twilight_workflow_controls::avatar_fit_zoom(Vec2::new(center,h));
                st.twilight_view.distance*=fit;
                let preview''',1)
    s=s.replace('''                ui.painter().rect_stroke(
                    preview.rect,''','''                st.twilight_view.distance/=fit;
                if preview.double_clicked() {st.twilight_view.reset_camera();}
                ui.painter().rect_stroke(
                    preview.rect,''',1)
    write(p,s)
    p=b+'camera/settings.rs'
    edit(p,'    pub show_avatar_in_mouselook: bool,','''    pub show_avatar_in_mouselook: bool,
    /// One-time Twilight default; future manual choices are preserved.
    #[serde(default)]
    pub twilight_body_default_applied: bool,''')
    edit(p,'            show_avatar_in_mouselook: false,','            show_avatar_in_mouselook: true,\n            twilight_body_default_applied: true,')
    edit(p,'        assert!(!migrated.show_avatar_in_mouselook);','        assert!(migrated.show_avatar_in_mouselook);')
    edit(p,'fn first_person_options_default_off_and_keep_a_saved_choice()','fn first_person_body_defaults_on_and_keeps_a_saved_choice()')
    from patch_workspace_inventory import function
    source=read(p);before=function(source,'    fn first_person_body_defaults_on_and_keeps_a_saved_choice(')
    after=before.replace('assert!(!migrated.mouselook_follow_eyes);','assert!(migrated.mouselook_follow_eyes);').replace('show_avatar_in_mouselook: true,','show_avatar_in_mouselook: false,').replace('assert!(loaded.show_avatar_in_mouselook);','assert!(!loaded.show_avatar_in_mouselook);')
    edit(p,before,after)
    edit(p,'    /// FirstPersonAvatarVisible (Legacy Viewer), off by default.','    /// FirstPersonAvatarVisible: Twilight defaults to a visible body.')
    p=b+'settings.rs'
    edit(p,'        if s.twilight_profile_version < 6 {','''        crate::appearance_presence::first_person_body_default(&mut s.camera.show_avatar_in_mouselook,&mut s.camera.twilight_body_default_applied);
        if s.twilight_profile_version < 6 {''')
    # Main projection, culling and renderer frame already share camera.near.
    edit(b+'camera/mod.rs','            near: 0.1,','            near: 0.02,')
    p=b+'ui/chat.rs'
    edit(p,'            twilight::show(ui, p, icons, emoji, pics, gestures, world, st, &mut actions, &own_name);','''            super::twilight_workflow_controls::padded(ui,12.0,|ui| {
                ui.spacing_mut().item_spacing=egui::vec2(8.0,8.0);
                twilight::show(ui, p, icons, emoji, pics, gestures, world, st, &mut actions, &own_name);
            });''')
    # Only user-facing values change. Runtime command tokens remain stable.
    values={
        'en':{
            'common-mouselook':'First-person view',
            'ui-options-camera-show-avatar-mouselook':'Show my body in first-person view',
            'ui-options-camera-show-how-to-leave-tip':'Show a short help message at the top of the screen when entering first-person view. It disappears after five seconds.',
            'ui-bars-mouselook-m-chat-enter':'First-person view: V   ·   Chat: Enter',
            'twilight-appearance-loading':'Loading your avatar…',
        },
        'fr':{
            'common-mouselook':'Vue à la première personne',
            'ui-options-camera-show-avatar-mouselook':'Afficher mon corps en vue à la première personne',
            'ui-options-camera-show-how-to-leave-tip':'Affiche une aide en haut de l’écran au début de la vue à la première personne. Elle disparaît après cinq secondes.',
            'ui-bars-mouselook-m-chat-enter':'Vue à la première personne : V   ·   Chat : Entrée',
            'twilight-appearance-loading':'Chargement de votre avatar…',
        },
        'ja':{
            'common-mouselook':'一人称視点',
            'ui-options-camera-show-avatar-mouselook':'一人称視点で自分の体を表示',
            'ui-options-camera-show-how-to-leave-tip':'一人称視点に入ると画面上部に操作案内を表示します。5秒後に消えます。',
            'ui-bars-mouselook-m-chat-enter':'一人称視点：V   ·   チャット：Enter',
            'twilight-appearance-loading':'アバターを読み込み中…',
        },
    }
    for lang,changes in values.items():
        p=f'crates/aurora-i18n/locales/{lang}.ftl';s=read(p)
        # Change text values, including indented continuation lines; avoid
        # the skin-help command catalogue, whose command names must still run.
        lines=[];skip=False
        for line in s.splitlines():
            match=re.match(r'^([\w-]+) =(.*)$',line)
            if match:skip=match.group(1)=='status-aurora-viewer-skin-theme-json-colors'
            if not skip:
                before,sep,text=line.partition(' = ') if match else ('','',line)
                if lang=='en':text=text.replace('Mouselook','First-person view').replace('mouselook','first-person view')
                elif lang=='fr':text=text.replace('Mouselook','Vue à la première personne').replace('mouselook','vue à la première personne')
                elif lang=='ja':text=text.replace('マウスルック','一人称視点')
                line=before+sep+text
            lines.append(line)
        s='\n'.join(lines)+'\n'
        for key,value in changes.items():
            pattern=re.compile(r'^'+re.escape(key)+r' = .*$',re.M)
            if pattern.search(s):s=pattern.sub(key+' = '+value,s,count=1)
            else:s+='\n'+key+' = '+value+'\n'
        write(p,s)
    write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'\n\n### Twilight Appearance presence\nEmpty avatar previews remain loading and retry at a two-second interval instead of caching an empty model as complete. A successful previous model stays visible during a temporary empty refresh. Avatar-library identity invalidates the snapshot key. The selected Appearance tab owns its workspace host; stale native floater flags cannot replace its body. The first-person body defaults on through a one-time CameraSettings migration; subsequent manual choices survive. Main desktop projection and renderer frame share a 2 cm near plane. Chat uses a clipped 12-point content inset without growing its floater.\n')
    write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'\nThe dressing worker resets only its owned Snapshot pose vectors, so body skinning and rigid attachment anchors use the same shaped rest skeleton (T-pose). It never writes live animation or avatar pose state. Appearance camera distance compensates for narrow panes without changing saved relative zoom. The main workspace page is Outfits; Inventory always keeps its independent Appearance pane.\n')
    write('TASKS.md',read('TASKS.md')+'\n\n## Twilight appearance and first-person follow-up\n- [x] Retry empty avatar previews and retain the last visible model.\n- [x] Default first-person body visibility on once; preserve later choices.\n- [x] Pad Chat and reduce the main camera near plane to 2 cm.\n- [x] Show the private Appearance preview in T-pose without changing live animations.\n- [x] Fit outstretched arms inside narrow avatar panes.\n- [x] Open native My Outfits from the main Outfits tab; keep Inventory Appearance separate.\n- [ ] Human verify Outfits, preview T-pose, first-person clipping and Chat in-world.\n')
