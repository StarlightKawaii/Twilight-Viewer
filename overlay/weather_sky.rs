//! Regional daylight filtered through the same cloud volume drawn by Twilight.
use glam::{Vec2, Vec3};

fn smooth(lo: f32, hi: f32, x: f32) -> f32 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
// Match pcg3 and gradient_noise in env.wgsl for the one lighting sample per frame.
fn gradient(p: Vec3) -> Vec3 {
    let mut v = (p.as_ivec3() + glam::IVec3::splat(4096)).to_array().map(|n| (n as u32).wrapping_mul(1664525).wrapping_add(1013904223));
    for pass in 0..2 {
        v[0]=v[0].wrapping_add(v[1].wrapping_mul(v[2]));
        v[1]=v[1].wrapping_add(v[2].wrapping_mul(v[0]));
        v[2]=v[2].wrapping_add(v[0].wrapping_mul(v[1]));
        if pass==0 { v=v.map(|x| x^(x>>16)); }
    }
    Vec3::from_array(v.map(|x| (x & 65535) as f32 / 32767.5 - 1.0 + 0.0001)).normalize()
}
fn noise(p: Vec3) -> f32 {
    let i=p.floor(); let f=p-i; let u=f*f*f*(f*(f*6.0-15.0)+10.0);
    let mut value=0.0;
    for z in [0.0,1.0] { for y in [0.0,1.0] { for x in [0.0,1.0] {
        let o=Vec3::new(x,y,z);
        let weights=Vec3::ONE-u+o*(2.0*u-Vec3::ONE);
        value+=gradient(i+o).dot(f-o)*weights.x*weights.y*weights.z;
    }}}
    (0.5+0.75*value).clamp(0.0,1.0)
}
/// The direct beam gets a small diffuse floor. Ambient light changes more gently.
pub fn transmission(layer: [f32;3], eye: Vec3, light: Vec3, drift: Vec2) -> (f32,f32) {
    let [bottom,top,cover]=layer;
    if cover<=0.0 || eye.z>=top || top<=bottom {return (1.0,1.0);}
    let ambient=1.0-0.42*cover*cover*((top-eye.z)/(top-bottom)).clamp(0.0,1.0);
    if light.z<=0.0 {return (1.0,ambient);}
    let start=((bottom-eye.z)/light.z).max(0.0);
    let stop=((top-eye.z)/light.z).min(18000.0);
    if start>=stop {return (1.0,ambient);}
    let step=(stop-start).min(4500.0)/6.0;
    let mut optical=0.0;
    for k in 0..6 {
        let p=eye+light*(start+(k as f32+0.5)*step);
        let xy=p.truncate()-drift*0.15;
        let h=(p.z-bottom)/(top-bottom);
        let shape=smooth(0.0,0.22,h)*(1.0-smooth(0.62,1.0,h));
        let broad=noise((xy/740.0).extend(1.3+h*0.23));
        let detail=noise((xy/176.0).extend(4.2+h*0.64));
        let threshold=0.76-0.56*cover;
        let density=smooth(threshold-0.09,threshold+0.18,0.74*broad+0.26*detail);
        optical+=density*shape*step*(0.004+0.013*cover);
    }
    let shade=(1.0-(-optical).exp())*(1.0-smooth(12000.0,18000.0,start));
    (1.0-0.90*shade,ambient)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clear_above_broken_and_overcast() {
        let eye=Vec3::new(45.,55.,25.);
        assert_eq!(transmission([420.,620.,0.],eye,Vec3::Z,Vec2::ZERO),(1.,1.));
        assert_eq!(transmission([420.,620.,1.],Vec3::Z*700.,Vec3::Z,Vec2::ZERO),(1.,1.));
        let (direct,ambient)=transmission([420.,620.,0.98],eye,Vec3::Z,Vec2::ZERO);
        assert!(direct<0.5 && ambient>direct && ambient<1.);
        let (mut min,mut max)=(1.0_f32,0.0_f32);
        for x in 0..64 {let (d,_)=transmission([420.,620.,0.5],Vec3::new(x as f32*50.,0.,25.),Vec3::Z,Vec2::ZERO);min=min.min(d);max=max.max(d);}
        assert!(max-min>0.15);
    }
}

