
// Ordinary prim and sculpt attachments join the mesh/body preview. These
// are local render copies of already supplied objects; no export or writes.
struct TwilightPrim {
    volume:aurora_prim::VolumeParams,
    rigid:Rigid,
    appearance:Vec<Face>,
    sculpt:Option<crate::scene::textures::PreviewSource>,
}
pub(crate) struct TwilightPrims {
    prims:Vec<TwilightPrim>,
    textures:HashMap<Uuid,crate::scene::textures::PreviewSource>,
    pub(crate) key:u64,
}
impl TwilightPrims {
    pub(crate) fn capture(world:&World,scene:&Scene)->Self {
        let Some(root)=world.objects.index_of_uuid(&world.agent_id) else {return Self{prims:Vec::new(),textures:HashMap::new(),key:0};};
        Self::capture_root(world,scene,root)
    }
    pub(crate) fn capture_root(world:&World,scene:&Scene,root:usize)->Self {
        let mut out=Self{prims:Vec::new(),textures:HashMap::new(),key:0};
        let mut stack=vec![(root,0)];let mut seen=HashSet::new();let mut hash=std::collections::hash_map::DefaultHasher::new();
        while let Some((index,depth))=stack.pop() {
            if depth>16 || seen.len()>20_000 || !seen.insert(index) {continue;}
            let Some(object)=world.objects.get(index) else {continue;};
            if object.is_avatar() {
                if index==root {stack.extend(world.objects.children_of(&object.key).iter().map(|i|(*i,depth+1)));}
                continue;
            }
            let Some(rigid)=Rigid::capture_mode(world,index,!world.objects.get(root).is_some_and(|o|o.is_avatar())) else {continue;};
            stack.extend(world.objects.children_of(&object.key).iter().map(|i|(*i,depth+1)));
            if object.visual_volume().is_mesh() {continue;}
            let volume=object.visual_volume().clone();
            format!("{volume:?}").hash(&mut hash);object.full_id.hash(&mut hash);
            for v in rigid.local.to_cols_array().into_iter().chain(rigid.point.to_array()).chain(rigid.rotation.to_array()) {v.to_bits().hash(&mut hash);}
            let appearance:Vec<_>=(0..32).map(|face|Face::capture(world,scene,object,face,root)).collect();
            for face in &appearance {
                face.hash(&mut hash);face.hash_look(&mut hash);
                for id in face.textures {if !id.is_nil() {let source=scene.textures.preview_source(&id);source.image_revision().hash(&mut hash);out.textures.insert(id,source);}}
            }
            let sculpt=volume.sculpt.map(|s|{let source=scene.textures.preview_source(&s.texture);source.image_revision().hash(&mut hash);source});
            out.prims.push(TwilightPrim{volume,rigid,appearance,sculpt});
        }
        out.key=hash.finish();out
    }
    pub(crate) fn prepare(self,lib:&AvatarLibrary,joints:&[Mat4])->Vec<Part> { self.prepare_mode(lib,joints,false).unwrap_or_default() }
    fn prepare_mode(self,lib:&AvatarLibrary,joints:&[Mat4],bounded:bool)->Result<Vec<Part>, &'static str> {
        if bounded && (self.prims.len()>128 || self.textures.len()>64) {return Err("twilight-asset-too-complex");}
        let textures:HashMap<_,_>=self.textures.into_iter().filter_map(|(id,source)|source.image(id).and_then(|image|if bounded {crate::twilight_asset_preview::limited_image(image)} else {Some(image)}).map(|image|(id,image))).collect();
        let mut parts=Vec::new();
        let(mut vertices_count,mut indices_count)=(0usize,0usize);
        for prim in self.prims {
            let mesh=if let Some(sculpt)=prim.volume.sculpt {
                let Some(image)=prim.sculpt.and_then(|source|source.image(sculpt.texture)) else {continue;};
                aurora_prim::sculpt::generate_sculpt(&prim.volume,3.0,image.size[0],image.size[1],4,&image.rgba)
            } else {aurora_prim::generate_volume(&prim.volume,3.0)};
            vertices_count+=mesh.faces.iter().map(|f|f.positions.len()).sum::<usize>();
            indices_count+=mesh.faces.iter().map(|f|f.indices.len()).sum::<usize>();
            if bounded && (vertices_count>crate::twilight_asset_preview::MAX_VERTICES || indices_count>crate::twilight_asset_preview::MAX_INDICES) {return Err("twilight-asset-too-complex");}
            let transform=prim.rigid.transform(joints,lib.pelvis);
            let normal=glam::Mat3::from_mat4(transform).inverse().transpose();
            for (i,face) in mesh.faces.iter().enumerate() {
                let Some(look)=prim.appearance.get(i).or_else(||prim.appearance.first()) else {continue;};
                if look.textures[0]==IMG_INVISIBLE || look.material.color[3]<0.004 {continue;}
                let vertices=face.positions.iter().enumerate().map(|(i,pos)|Vertex::new(transform.transform_point3(Vec3::from_array(*pos)).to_array(),(normal*Vec3::from_array(face.normals[i])).normalize_or(Vec3::Z).to_array(),face.uvs[i])).collect::<Vec<_>>().into();
                let maps=look.textures.map(|id|textures.get(&id).cloned());
                let blend=look.material.color[3]<1.0 || maps[0].as_ref().is_some_and(|image|image.rgba.iter().skip(3).step_by(4).any(|a|*a!=0 && *a!=255));
                let material=Material{alpha_mode:if look.alpha_explicit {look.material.alpha_mode} else if blend {1} else {2},..look.material};
                parts.push(Part{diagnostic:false,vertices,indices:face.indices.iter().map(|i|u32::from(*i)).collect::<Vec<_>>().into(),textures:maps,material,skin:None});
            }
        }
        Ok(parts)
    }
}

// Match Snapshot::model exactly: one frozen pose and the worn meshes' joint
// overrides. A small mesh body must not leave prims on a default-sized rig.
impl Snapshot {
    pub(crate) fn twilight_joint_world(&self,lib:&AvatarLibrary,values:&[u8])->Vec<Mat4> {
        let weights=lib.shape_params.weights_with(values,&BTreeMap::new());
        let mut shape=lib.shape_params.shape_weights(weights,&lib.rig);
        let mut overrides=crate::scene::joint_overrides::JointOverrides::new(&lib.rig);
        for mesh in &self.meshes {if let Some(skin)=&mesh.skin {overrides.add(&lib.rig,mesh.asset,skin);}}
        overrides.apply(&lib.rig,&mut shape.local_pos,&mut shape.scale);
        for (pos,delta) in shape.local_pos.iter_mut().zip(&self.pose.1) {*pos+=*delta;}
        let rotation=if self.pose.0.len()==lib.rig.len() {&self.pose.0} else {&lib.rig.local_rot};
        lib.rig.world_with(rotation,Vec3::ZERO,&shape.local_pos,&shape.scale)
    }
}
