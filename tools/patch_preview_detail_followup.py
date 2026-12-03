"""Bound previews and recover late blocked-asset metadata without frame stalls."""
def apply(root,read,write,edit):
    b='crates/aurora-viewer/src/'
    write(b+'blocked_lookup.rs',(root/'overlay/blocked_lookup.rs').read_text())
    write(b+'app/twilight_blocked_links.rs',(root/'overlay/blocked_links.rs').read_text())
    edit(b+'main.rs','mod twilight_asset_preview;','mod twilight_asset_preview;\nmod blocked_lookup;')
    edit(b+'app.rs','mod twilight_blocked_details;','mod twilight_blocked_details;\nmod twilight_blocked_links;')
    edit(b+'world/objects.rs','    pub fn len(&self) -> usize {','''    /// Slot extent, including holes: bounded background readers index get().
    pub(crate) fn twilight_slot_count(&self)->usize {self.slots.len()}
    pub fn len(&self) -> usize {''')
    edit(b+'app/area_search.rs','impl Feed {','''impl Feed {
    pub(super) fn twilight_property(&self,id:&Uuid)->Option<&ObjectProps> {self.props.get(id)}''')
    # Geometry may have been refused before any GPU face or texture record
    # exists. Resolve references gradually only when the details are opened.
    p=b+'app/twilight_safety.rs';s=read(p)
    a=s.index('            let asset = uuid::Uuid::from_u128(flag.id);')
    z=s.index('            if self.twilight_safety_records.len()',a)
    s=s[:a]+'            let objects = Vec::new();\n'+s[z:]
    anchor='                                ui.small(aurora_i18n::tr!("twilight-block-retry-help"));'
    if s.count(anchor)!=1:raise ValueError('Safety retry control anchor changed')
    s=s.replace(anchor,'''                                if ui.button(aurora_i18n::tr!("twilight-block-refresh-details")).on_hover_text(aurora_i18n::tr!("twilight-block-refresh-help")).clicked(){ctx.data_mut(|d|d.insert_temp(egui::Id::unique("twilight-refresh-block-details"),(r.kind,r.id)));}
'''+anchor,1);write(p,s)
    write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'''

### Twilight preview and metadata follow-up
Inventory model admission now validates finite camera bounds, skin/material
uniforms, index data and RGBA dimensions before the preview GPU receives them.
Unchanged failed snapshots are cached until their supplied data revision changes.
The world's rendering, maximum LOD and global asset safety limits are unchanged.
`blocked_lookup.rs` prioritises full native ObjectProperties across Build,
interaction and Area Search caches. Missing reads retry after 30 seconds, at
most eight per second, with fresh rows before old retries. A manual refresh
uses the same queue and preserves existing editing/Inspect selections.
Missing source references are searched from authoritative TE/mesh data and
GPU references, in at most 1,024 slots or 2 ms per frame. Sparse store slots
are counted separately from live object count. Lookup state is pruned when
records leave the active list. Asset-ID and RLVa display/export rules still apply.
''')
    write('TASKS.md',read('TASKS.md')+'''

## Twilight preview/details follow-up
- [x] Reject non-finite and extreme preview camera/material/skin data before upload.
- [x] Retain unchanged preview errors instead of decoding them every 650 ms.
- [x] Recover blocked-item source references before GPU faces exist, in bounded slices.
- [x] Prefer complete metadata and retry missing replies through bounded native reads.
- [ ] Human check refreshed names and preview rendering in-world.
''')
