//! Deterministic offline woodland. Both demo clients receive identical scene objects.
use super::*;
use std::sync::OnceLock;

pub fn mode() -> Option<&'static str> {
    static VALUE: OnceLock<Option<String>> = OnceLock::new();
    VALUE.get_or_init(|| {
        std::env::var_os("AURORA_DEMO")?;
        std::env::var("TWILIGHT_WOODLAND").ok().filter(|s|matches!(s.as_str(),"observer"|"snow"|"rain"|"setup"|"manual"|"city"|"night"|"flurries"))
    }).as_deref()
}

pub fn objects() -> Vec<ObjectUpdate> {
    let mut forest=Vec::new();
    let mut id=220_000;
    let trunk=shape(LL_PCODE_PATH_LINE, LL_PCODE_PROFILE_CIRCLE,100,0,0);
    let needles=RawShape {path_curve:LL_PCODE_PATH_LINE,profile_curve:LL_PCODE_PROFILE_CIRCLE,path_scale_x:195,path_scale_y:195,..Default::default()}.to_params();
    let crown=shape(LL_PCODE_PATH_CIRCLE,LL_PCODE_PROFILE_CIRCLE_HALF,100,0,0);
    let mut add=|position,rotation,scale,form,colour| {
        forest.push(prim(id,position,rotation,scale,form,te(colour,0,false,0.0),ExtraParams::default(),""));
        id+=1;
    };
    let mut seed=37421u32;
    let mut random=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed>>8) as f32/16777216.0};
    for row in 0..8 {
        for side in [-1.0,1.0] {
            for bank in 0..3 {
                let x=101.0+row as f32*5.4+random()*2.8;
                let y=63.0+side*(3.5+bank as f32*5.6+random()*2.0)+(x*0.13).sin()*1.6;
                let z=height(x,y);
                let h=5.5+random()*6.0;
                let bark=if bank==1 {[0.56,0.50,0.36,1.0]} else {[0.28,0.17,0.10,1.0]};
                add(Vec3::new(x,y,z+h*0.42),Quat::IDENTITY,Vec3::new(h*0.055,h*0.055,h*0.87),trunk,bark);
                if bank==1 {
                    for k in 0..6 {
                        let a=k as f32*2.4+random();
                        let off=Vec3::new(a.cos(),a.sin(),0.0)*h*0.14;
                        let tone=random()*0.1;
                        add(Vec3::new(x,y,z+h*(0.64+random()*0.21))+off,Quat::from_rotation_z(a),
                            Vec3::new(h*0.37,h*0.36,h*0.42),crown,[0.18+tone,0.28+tone,0.09,1.0]);
                    }
                } else {
                    for tier in 0..5 {
                        let t=tier as f32/5.0;let width=h*(0.59-0.38*t);
                        let green=0.16+0.10*t+random()*0.045;
                        add(Vec3::new(x,y,z+h*(0.39+t*0.60)),Quat::from_rotation_z(random()),
                            Vec3::new(width,width*0.92,h*0.44),needles,[0.065,green,green*0.66,1.0]);
                    }
                }
            }
        }
    }
    if mode()==Some("flurries") {
        // Raised, opaque dark patio on the right and open terrain on the left.
        add(Vec3::new(103.0,61.4,height(103.0,61.4)+0.40),Quat::IDENTITY,
            Vec3::new(7.0,3.2,0.50),shape(LL_PCODE_PATH_LINE,LL_PCODE_PROFILE_SQUARE,100,0,0),
            [0.08,0.08,0.10,1.0]);
    }
    forest
}
