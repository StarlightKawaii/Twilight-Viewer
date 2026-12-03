"""Device-based graphics ceilings before settings reach allocation paths."""
import json

def apply(root,read,write,edit):
 b='crates/aurora-viewer/src/'
 write(b+'graphics_safety.rs',(root/'overlay/graphics_safety.rs').read_text())
 write(b+'app/twilight_graphics_guard.rs',(root/'overlay/graphics_guard.rs').read_text())
 edit(b+'main.rs','mod graphics_presets;','mod graphics_presets;\nmod graphics_safety;')
 edit(b+'app.rs','mod twilight_safety;','mod twilight_safety;\nmod twilight_graphics_guard;')
 edit(b+'settings.rs','    pub twilight_visual_effects: bool,','    pub twilight_visual_effects: bool,\n    pub twilight_gpu_safe_lock: bool,\n    pub twilight_gpu_safe_adapter: String,')
 edit(b+'settings.rs','            twilight_visual_effects: false,','            twilight_visual_effects: false,\n            twilight_gpu_safe_lock: false,\n            twilight_gpu_safe_adapter: String::new(),')
 path=b+'graphics_presets.rs'
 edit(path,'        let level = if integrated || vram_mb.is_some_and(|v| v < SMALL_VRAM_MB) {','''        let strong_shared = integrated && vram_mb.is_some_and(|v| v >= 8192)
            && system_mb.is_some_and(|m| m >= 32768);
        let level = if (integrated && !strong_shared) || vram_mb.is_some_and(|v| v < SMALL_VRAM_MB) {''')
 text=read(path);start=text.index('    /// The level of a new profile,');end=text.index('    pub fn for_machine(',start)
 write(path,text[:start]+'''    /// Starting quality from the detected memory topology, not a model name.
    /// Shared GPUs with at least 32 GiB RAM and an 8 GiB GPU pool can use High;
    /// modest/unknown shared devices use Medium. Small dedicated devices and
    /// less than 8 GiB system RAM retain the existing lower recommendation.
'''+text[end:])
 path=b+'app.rs'
 edit(path,'let level = crate::graphics_presets::Preset::for_machine(renderer.info.integrated, renderer.info.vram_mb, system_mb);',
      'let level = crate::graphics_presets::Preset::for_machine(renderer.info.integrated, crate::graphics_safety::device_memory_mb(renderer.info.integrated,renderer.info.vram_mb,renderer.info.dedicated_mb,renderer.info.shared_mb), system_mb);')
 path=b+'app/gpu_recovery.rs'
 edit(path,'            renderer.info.integrated, renderer.info.vram_mb, system_mb,',
      '            renderer.info.integrated, crate::graphics_safety::device_memory_mb(renderer.info.integrated,renderer.info.vram_mb,renderer.info.dedicated_mb,renderer.info.shared_mb), system_mb,')
 edit(path,'        log::info!(\n            "renderer ready:','''        use sysinfo::{MemoryRefreshKind,RefreshKind,System};
        let memory=System::new_with_specifics(RefreshKind::nothing().with_memory(MemoryRefreshKind::nothing().with_ram()));
        let ram_mb=memory.total_memory()/1024/1024;
        let video_mb=crate::graphics_safety::device_memory_mb(renderer.info.integrated,
            renderer.info.vram_mb,renderer.info.dedicated_mb,renderer.info.shared_mb);
        let limits=crate::graphics_safety::Limits::for_hardware(
            renderer.info.integrated,video_mb,Some(ram_mb),
            renderer.info.ray_tracing==aurora_render::RayTracingSupport::Ready)
            .with_device_limits(renderer.msaa_supported(),renderer.device.limits().max_texture_dimension_2d);
        log::info!("graphics safety: GPU memory {video_mb:?} MB, RAM {ram_mb} MB, integrated {}, limits {limits:?}",renderer.info.integrated);
        let adapter_key=format!("{}:{}",renderer.info.backend,renderer.info.name);
        if self.settings.twilight_gpu_safe_adapter!=adapter_key {
            self.settings.twilight_gpu_safe_lock=crate::graphics_safety::saved_lock_applies(
                self.settings.twilight_gpu_safe_lock,&self.settings.twilight_gpu_safe_adapter,&adapter_key);
            self.settings.twilight_gpu_safe_adapter=adapter_key.clone();
            self.settings.save();
        }
        crate::graphics_safety::configure_device(limits,&adapter_key);
        if self.settings.twilight_gpu_safe_lock {crate::graphics_safety::lockdown();}
        if !self.settings.new_profile {self.twilight_graphics_guard();}
        log::info!(
            "renderer ready:''')
 edit(path,'        1 => LossStep::Recover,','        1 => LossStep::RecoverSafe,')
 # The existing loss history keeps its three-attempt stop; every recovery is safe.
 text=read(path).replace('LossStep::Recover);','LossStep::RecoverSafe);')
 write(path,text)
 path=b+'app/safe_graphics.rs'
 edit(path,'        if trouble {\n            log::warn!','''        if trouble {
            self.settings.twilight_gpu_safe_lock=true;
            crate::graphics_safety::lockdown();
            self.twilight_graphics_guard();
            log::warn!''')
 edit(path,'    pub(super) fn safe_graphics_after_losses(&mut self) {','''    pub(super) fn safe_graphics_after_losses(&mut self) {
        self.settings.twilight_gpu_safe_lock=true;
        crate::graphics_safety::lockdown();''')
 edit(path,'        if left_by_hand(kept, Preset::matching(&self.settings)) {','        if !self.settings.twilight_gpu_safe_lock && left_by_hand(kept, Preset::matching(&self.settings)) {')
 path=b+'app.rs'
 edit(path,'    fn frame(&mut self, event_loop: &ActiveEventLoop) {','    fn frame(&mut self, event_loop: &ActiveEventLoop) {\n        self.twilight_graphics_guard();')
 edit(path,'        if actions.settings_changed || std::mem::take(&mut self.snapshots.settings_changed) {','''        if actions.settings_changed || std::mem::take(&mut self.snapshots.settings_changed) {
            self.twilight_graphics_guard();''')
 edit(path,'        renderer.apply_settings(self.photo_render_settings());\n        self.note_gpus(&renderer);','''        // Read the earlier crash lock before any user-selected graphics apply.
        self.safe_graphics_at_start();
        self.twilight_graphics_guard();
        renderer.apply_settings(self.photo_render_settings());
        self.note_gpus(&renderer);''')
 edit(path,'        self.login_form.driver_notice = self.driver_notice(&renderer.info);\n        self.safe_graphics_at_start();','        self.login_form.driver_notice = self.driver_notice(&renderer.info);')
 path=b+'settings.rs'
 edit(path,'            return self.texture_budget_mb as u64;','            return crate::graphics_safety::texture_budget(self.texture_budget_mb as u64);')
 edit(path,'        auto_texture_budget(dedicated_mb, shared_mb, integrated)\n    }','        crate::graphics_safety::texture_budget(auto_texture_budget(dedicated_mb, shared_mb, integrated))\n    }')
 edit(path,'        self.twilight_render_effects(aurora_render::RenderSettings {','        crate::graphics_safety::render(self.twilight_render_effects(aurora_render::RenderSettings {')
 edit(path,'        })\n    }\n\n    /// Fraction of the screen resolution','        }))\n    }\n\n    /// Fraction of the screen resolution')
 path=b+'settings/twilight_visual_effects.rs'
 edit(path,'        self.twilight_visual_effects && chosen','        self.twilight_visual_effects && chosen && crate::graphics_safety::effects_allowed()')
 edit(path,'        if self.twilight_visual_effects {\n            self.blend_order','        if self.twilight_visual_effects && crate::graphics_safety::order_allowed(self.blend_order) {\n            self.blend_order')
 path=b+'snapshot/light.rs'
 edit(path,'    out.ssao = ssao;\n    out\n}','    out.ssao = ssao;\n    crate::graphics_safety::render(out)\n}')
 path=b+'app/snapshot.rs'
 edit(path,'    fn photo_quality(&mut self, renderer: &Renderer) {','''    fn photo_quality(&mut self, renderer: &Renderer) {
        if !crate::graphics_safety::current().photo_boost {self.settings.snapshot.quality=false;}''')
 edit(path,'        // the textures in view at full resolution only with the whole boost:','''        self.twilight_graphics_guard();
        // the textures in view at full resolution only with the whole boost:''')
 path=b+'ui/options/pages/graphics.rs'
 edit(path,'fn quality(cx: &mut Cx) {\n    use aurora_i18n::tr;','fn quality(cx: &mut Cx) {\n    use aurora_i18n::tr;\n    cx.note(tr!("twilight-hardware-limits"));')
 edit(path,'        let blocked = card.or((cx.s.shadow_quality == 0)','        let card=card.or_else(||(!crate::graphics_safety::current().rays).then(||tr!("twilight-mode-blocked")));\n        let blocked = card.or((cx.s.shadow_quality == 0)')
 path=b+'ui/options.rs'
 edit(path,'    if combo(ui, &mut method, &methods) {','''    let allowed=crate::graphics_safety::current().enhanced;
    if !allowed {method=BlendMethod::Standard;*order=0;}
    if ui.add_enabled_ui(allowed,|ui|combo(ui, &mut method, &methods)).inner {''')
 edit(path,'    let traced = deluxe_rt_blocked(rt);','    let traced = deluxe_rt_blocked(rt).or_else(||(!crate::graphics_safety::current().rays).then(||aurora_i18n::tr!("twilight-mode-blocked")));')
 for lang,strings in json.loads((root/'overlay/graphics_safety_locales.json').read_text()).items():
  path='crates/aurora-i18n/locales/'+lang+'.ftl';write(path,read(path)+'\n# Twilight graphics safety\n'+'\n'.join(k+' = '+v for k,v in strings.items())+'\n')
 write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'''

### Twilight graphics-mode safety
`graphics_safety.rs` derives conservative limits from the opened GPU and system
RAM. `app/twilight_graphics_guard.rs` sanitizes preferences before application,
including startup, saved presets, photo boosts and restored settings. Final
RenderSettings and texture budgets are gated independently. Unknown active
hardware is conservative. This is separate from FPS tuning and preserves
object LOD. Unsupported/high-memory modes are blocked, not acknowledged by an
"unsafe anyway" button. The first GPU loss now recovers safe; a persistent
adapter-scoped profile lock keeps advanced modes off after GPU trouble on that
adapter. An older unscoped lock is preserved and bound, rather than discarded.
Native repeat-loss
closure remains. No claim is made to prevent every driver or OS hang.
''')
 write('TASKS.md',read('TASKS.md')+'''

- [x] Block graphics requests exceeding conservative hardware limits; bound
  presets/photo overrides and texture budgets before allocation.
- [x] Recover safely on first GPU loss and retain an advanced-mode safety lock.
''')
