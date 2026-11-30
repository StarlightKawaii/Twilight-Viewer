//! Read-only, on-demand avatar models. Heavy work stays off the frame thread.
use std::{sync::{Arc,mpsc},time::{Instant,Duration},hash::{Hash,Hasher}};
use aurora_render::preview::Model;
use crate::{world::World,scene::Scene,shape_editor::preview::{Input,Snapshot,TwilightPrims}};
const MODEL:&str="twilight-dressing-model";
pub(crate) struct Dressing {
    tx:mpsc::Sender<(u64,u64,Arc<Snapshot>,Arc<Model>)>,
    rx:mpsc::Receiver<(u64,u64,Arc<Snapshot>,Arc<Model>)>,
    snapshot:Option<Arc<Snapshot>>,
    pending:bool,
    key:Option<u64>,
    checked:Instant,
    active:bool,
    epoch:u64,
}
impl Default for Dressing {
    fn default()->Self {let (tx,rx)=mpsc::channel();Self{tx,rx,snapshot:None,pending:false,key:None,checked:Instant::now()-Duration::from_secs(2),active:false,epoch:0}}
}
impl Dressing {
    pub(crate) fn update(&mut self,world:&World,scene:&mut Scene,ctx:&egui::Context,active:bool) {
        let active=active && !world.rlva_studio_refused();
        if !active && self.active {
            self.epoch+=1;self.key=None;self.snapshot=None;
            ctx.data_mut(|d|d.remove::<Arc<Model>>(egui::Id::unique(MODEL)));
        }
        if active && !self.active {self.checked=Instant::now()-Duration::from_secs(2);}
        self.active=active;
        while let Ok((epoch,key,snapshot,model))=self.rx.try_recv() {
            self.pending=false;
            if active && epoch==self.epoch {
                self.key=Some(key);self.snapshot=Some(snapshot);
                ctx.data_mut(|d|d.insert_temp(egui::Id::unique(MODEL),model));
            }
        }
        if !active || self.pending || self.checked.elapsed()<Duration::from_millis(650) {return;}
        self.checked=Instant::now();
        if world.objects.index_of_uuid(&world.agent_id).is_none() {return;}
        let input=Input::capture(world,scene);
        let prims=TwilightPrims::capture(world,scene);
        let values=world.server_visual_params().to_vec();
        let mut h=std::collections::hash_map::DefaultHasher::new();
        input.key.hash(&mut h);input.ignored.hash(&mut h);values.hash(&mut h);prims.key.hash(&mut h);
        let key=h.finish();
        if self.key==Some(key) {return;}
        self.pending=true;
        let tx=self.tx.clone();let ctx=ctx.clone();let previous=self.snapshot.clone();let lib=world.avatar_lib.clone();let epoch=self.epoch;
        scene.jobs.run(move || {
            let snapshot=Arc::new(input.prepare(previous));
            let base=snapshot.model(&lib,&values,&Default::default(),0,0.0);
            let joints=snapshot.twilight_joint_world(&lib,&values);
            let mut parts=base.parts.clone();parts.extend(prims.prepare(&lib,&joints));
            let joint=|name:&str|lib.rig.names.get(name).and_then(|i|joints.get(*i)).map(|m|m.w_axis.z);
            let height=joint("mHead").zip(joint("mFootLeft")).map(|(head,foot)|(head-foot).abs()+0.18).unwrap_or(1.8);
            let model=Arc::new(Model{parts,center:base.center,radius:(height*0.55).clamp(0.12,4.0)});
            let _=tx.send((epoch,key,snapshot,model));ctx.request_repaint();
        });
    }
}
pub(crate) fn model(ctx:&egui::Context)->Option<Arc<Model>> {ctx.data(|d|d.get_temp(egui::Id::unique(MODEL)))}
