// Local copies of an already worn inventory object's supplied appearance.
// No simulator writes, inventory mutations or geometry export.
pub(crate) struct InventoryPreviewInput { input: Input, prims: TwilightPrims, pub(crate) key:u64 }
impl InventoryPreviewInput {
    pub(crate) fn capture(world:&World,scene:&Scene,root:usize)->Option<Self> {
        if world.rlva_studio_refused() || world.concealed(root) {return None;}
        let mut input=Input {textures:HashMap::new(),body:HashMap::new(),hidden_bakes:u64::MAX,meshes:Vec::new(),pose:scene.preview_pose(&world.agent_id),key:0,parts:[0;3],ignored:[0;2]};
        let mut hash=std::collections::hash_map::DefaultHasher::new();
        let mut stack=vec![root];let mut seen=HashSet::new();
        let avatar=world.objects.index_of_uuid(&world.agent_id)?;
        while let Some(index)=stack.pop() {
            if seen.len()>=128 {return None;}
            if !seen.insert(index) || world.concealed(index) {continue;}
            let object=world.objects.get(index)?;
            stack.extend(world.objects.children_of(&object.key));
            object.full_id.hash(&mut hash);
            if !object.visual_volume().is_mesh() {continue;}
            let asset=object.visual_volume().sculpt?.texture;
            let data=scene.meshes.view(&asset);let skin=data.as_ref().and_then(|d|d.skin.clone());
            skin.is_some().hash(&mut hash);
            asset.hash(&mut hash);data.as_ref().map(|d|d.lod_section(3).map(|b|b.len())).hash(&mut hash);
            let rigid=if skin.is_none(){Rigid::capture_mode(world,index,true)}else{None};
            if let Some(r)=&rigid {for f in r.local.to_cols_array(){f.to_bits().hash(&mut hash);}}
            let appearance:Vec<_>=(0..MAX_MESH_FACES).map(|face|Face::capture(world,scene,object,face,avatar)).collect();
            for face in &appearance {
                face.hash(&mut hash);face.hash_look(&mut hash);
                for id in face.textures {if !id.is_nil(){let source=scene.textures.preview_source(&id);source.image_revision().hash(&mut hash);input.textures.insert(id,source);}}
            }
            input.meshes.push(RawMesh{source:index,asset,data,skin,rigid,appearance});
        }
        let prims=TwilightPrims::capture_root(world,scene,root);prims.key.hash(&mut hash);
        Some(Self{input,prims,key:hash.finish()})
    }
    pub(crate) fn prepare(self,lib:&AvatarLibrary,values:&[u8])->Result<Arc<Model>,&'static str> {
        if self.input.textures.len()>64 {return Err("twilight-asset-too-complex");}
        let mut textures=HashMap::new();let mut revisions=HashMap::new();
        for (id,source) in self.input.textures {
            revisions.insert(id,source.image_revision());
            if let Some(image)=source.image(id).and_then(crate::twilight_asset_preview::limited_image){textures.insert(id,image);}
        }
        let(mut vertices,mut indices)=(0usize,0usize);let mut meshes=Vec::new();
        for mesh in self.input.meshes {
            let Some(bytes)=mesh.data.as_ref().and_then(|d|d.lod_section(3)) else {continue;};
            let faces=aurora_assets::decode_mesh_lod(bytes).map_err(|_|"twilight-asset-invalid")?;
            vertices+=faces.iter().map(|f|f.positions.len()).sum::<usize>();indices+=faces.iter().map(|f|f.indices.len()).sum::<usize>();
            if vertices>crate::twilight_asset_preview::MAX_VERTICES || indices>crate::twilight_asset_preview::MAX_INDICES {return Err("twilight-asset-too-complex");}
            meshes.push(Mesh{asset:mesh.asset,geometry:Arc::new(faces.iter().map(geometry).collect()),faces:Arc::new(faces),skin:mesh.skin,rigid:mesh.rigid,appearance:mesh.appearance});
        }
        let snapshot=Snapshot{textures,revisions,body:HashMap::new(),hidden_bakes:u64::MAX,meshes,pose:self.input.pose};
        let base=snapshot.model(lib,values,&Default::default(),0,0.0);let joints=snapshot.twilight_joint_world(lib,values);
        let mut parts=base.parts.clone();parts.extend(self.prims.prepare_mode(lib,&joints,true)?);
        crate::twilight_asset_preview::fit_parts(parts)
    }
}
