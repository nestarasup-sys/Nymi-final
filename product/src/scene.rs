//! One frame at a time, shared CPU oracle and NMP2 draw contract. No full-duration frame allocation.
use crate::*;
use nymi_render_lab::{rig::{RigPlan,Command},premul};
type Mat=[f64;6];
const ID:Mat=[1.,0.,0.,1.,0.,0.];
fn mul(p:Mat,q:Mat)->Mat{let[a,b,c,d,x,y]=p;let[e,f,g,h,u,v]=q;[a*e+b*g,a*f+b*h,c*e+d*g,c*f+d*h,a*u+b*v+x,c*u+d*v+y]}
pub fn sample(p:&Part,f:u32)->Key{
    let f=f.clamp(p.start,p.end-1);
    let i=p.keys.partition_point(|k|k.frame<=f).saturating_sub(1);let a=&p.keys[i];let Some(b)=p.keys.get(i+1)else{let mut key=a.clone();key.frame=f;return key};
    let t=f.saturating_sub(a.frame) as f64/(b.frame-a.frame) as f64;let t=t*t*(3.-2.*t);
    let l=|a:f64,b:f64|a+(b-a)*t;
    Key{frame:f,x:l(a.x,b.x),y:l(a.y,b.y),rotation:a.rotation+((b.rotation-a.rotation+180.).rem_euclid(360.)-180.)*t,sx:l(a.sx,b.sx),sy:l(a.sy,b.sy)}
}
fn matrix(k:Key)->Mat{let(s,c)=k.rotation.to_radians().sin_cos();[c*k.sx,-s*k.sy,s*k.sx,c*k.sy,k.x,k.y]}
fn cmd(m:Mat,r:[f64;4],atlas:[u32;4],tex:u32,mask:u32,opacity:u8,w:u32,h:u32)->Result<Command>{
    let[x,y,rw,rh]=r;let[a,b,c,d,tx,ty]=mul(m,[rw,0.,0.,rh,x,y]);
    let det=a*d-b*c;if det.abs()<1e-9{return Err(bad("singular transform"));}
    let xs=[tx,a+tx,b+tx,a+b+tx];let ys=[ty,c+ty,d+ty,c+d+ty];
    let edge=|v:[f64;4],max:u32,hi:bool|{let z=if hi{v.into_iter().fold(f64::NEG_INFINITY,f64::max).ceil()}else{v.into_iter().fold(f64::INFINITY,f64::min).floor()};z.clamp(0.,max as f64) as u32};
    let(ia,ib,ic,idd)=(d/det,-b/det,-c/det,a/det);let raw=[ia,ib,ic,idd,ia*(0.5-tx)+ib*(0.5-ty),ic*(0.5-tx)+idd*(0.5-ty)];
    let mut inv=[0;6];for(i,v)in raw.into_iter().enumerate(){let v=(v*65536.).round_ties_even();if !v.is_finite()||v<i32::MIN as f64||v>i32::MAX as f64{return Err(bad("fixed-point range"));}inv[i]=v as i32;}
    Ok(Command{bounds:[edge(xs,w,false),edge(ys,h,false),edge(xs,w,true),edge(ys,h,true)],inverse:inv,rect:atlas,texture:tex,mask,opacity:u32::from(opacity)})
}
/// Uniform atlas pages allocated once per loaded scene. Explicit bounded lab packing, not production atlas.
pub struct Scene{pub plan:RigPlan,assets:BTreeMap<String,(u32,[u32;4])>,face_cues:Vec<crate::audiovisual::FaceCue>,asset_cycles:BTreeMap<String,Vec<String>>}
impl Scene{
    pub fn load(d:&Document,store:&Store)->Result<Self>{Self::load_rasters(d,store,&BTreeMap::new())}
    pub fn load_rasters(d:&Document,store:&Store,overrides:&BTreeMap<String,Raster>)->Result<Self>{
        d.validate()?;let av=crate::audiovisual::Plan::from_doc(d,store)?;let mut imgs=BTreeMap::new();let mut total=0u64;
        for h in d.parts.iter().chain(av.face_cues.iter().map(|c|&c.replacement)).flat_map(|p|std::iter::once(&p.asset).chain(p.mask.iter())).chain(av.asset_cycles.iter().flat_map(|c|c.frames.iter())){
            if !imgs.contains_key(h){let r=if let Some(r)=overrides.get(h){r.clone()}else{decode(&store.asset(h)?)?};total+=u64::from(r.w)*u64::from(r.h);if total>8_388_608{return Err(bad("decoded asset budget"));}imgs.insert(h.clone(),r);}
        }
        for cycle in &av.asset_cycles{
            let first=imgs.get(&cycle.frames[0]).ok_or_else(||bad("asset cycle missing"))?;
            if cycle.frames.iter().any(|h|imgs.get(h).is_none_or(|r|r.w!=first.w||r.h!=first.h)){return Err(bad("asset cycle dimensions"));}
        }
        let masked=d.parts.iter().chain(av.face_cues.iter().map(|c|&c.replacement)).any(|p|p.mask.is_some());
        let (aw,ah,mut pixels,assets)=if masked{
            // Masks share the original rectangle in another page; keep that contract.
            let aw=imgs.values().map(|r|r.w).max().unwrap_or(1);let ah=imgs.values().map(|r|r.h).max().unwrap_or(1);
            if u64::from(aw)*u64::from(ah)*imgs.len() as u64>8_388_608{return Err(bad("masked atlas budget"));}
            let mut pixels=vec![];let mut assets=BTreeMap::new();
            for(h,r)in imgs{let page=assets.len() as u32;assets.insert(h,(page,[0,0,r.w,r.h]));for y in 0..ah{for x in 0..aw{pixels.push(if x<r.w&&y<r.h{premul(r.rgba[(y*r.w+x)as usize])}else{0});}}}
            (aw,ah,pixels,assets)
        }else{
            // Deterministic shelf packing; choose the smallest valid padded area.
            let mut order=imgs.iter().collect::<Vec<_>>();
            order.sort_by(|a,b|b.1.h.cmp(&a.1.h).then_with(||b.1.w.cmp(&a.1.w)).then_with(||a.0.cmp(b.0)));
            let mut best:Option<(u32,u32,BTreeMap<String,(u32,[u32;4])>)>=None;
            for w in [256u32,512,1024,2048,4096]{
                let(mut x,mut y,mut row)=(0u32,0u32,0u32);let mut pos=BTreeMap::new();let mut ok=true;
                for(h,r)in &order{
                    if r.w>w{ok=false;break;}
                    if x+r.w>w{y+=row;x=0;row=0;}
                    if y+r.h>4096{ok=false;break;}
                    pos.insert((*h).clone(),(0,[x,y,r.w,r.h]));x+=r.w;row=row.max(r.h);
                }
                let hh=(y+row).max(1);let area=u64::from(w)*u64::from(hh);
                if ok&&area<=8_388_608&&best.as_ref().is_none_or(|(a,b,_)|area<u64::from(*a)*u64::from(*b)){best=Some((w,hh,pos));}
            }
            let(w,h,assets)=best.ok_or_else(||bad("packed atlas budget"))?;
            let mut pixels=vec![0;(w*h)as usize];
            for(key,r)in &imgs{let(_,rect)=assets[key];for y in 0..r.h{for x in 0..r.w{pixels[((rect[1]+y)*w+rect[0]+x)as usize]=premul(r.rgba[(y*r.w+x)as usize]);}}}
            (w,h,pixels,assets)
        };
        if pixels.is_empty(){pixels.push(0);}
        Ok(Self{plan:RigPlan{width:1920,height:1080,background:premul(d.background),atlas_width:aw,atlas_height:ah,pixels,frames:vec![vec![]]},assets,face_cues:av.face_cues,asset_cycles:av.asset_cycles.into_iter().map(|c|(c.part_id,c.frames)).collect()})
    }
    pub fn evaluate(&mut self,d:&Document,f:u32)->Result<()>{
        if f>=d.duration{return Err(bad("frame outside project"));}
        let nodes:BTreeMap<_,_>=d.parts.iter().map(|p|(p.id.as_str(),p)).collect();
        let tracks:BTreeMap<_,_>=d.tracks.iter().map(|t|(t.id.as_str(),t)).collect();
        fn world<'a>(p:&'a Part,f:u32,nodes:&BTreeMap<&str,&'a Part>,tracks:&BTreeMap<&str,&Track>,cache:&mut BTreeMap<String,Option<Mat>>,depth:u8)->Result<Option<Mat>>{
            if depth>32{return Err(bad("hierarchy depth"));}
            if let Some(m)=cache.get(&p.id){return Ok(*m);}
            let t=tracks.get(p.track.as_str()).ok_or_else(||bad("track"))?;
            let m=if f<p.start||f>=p.end||t.hidden||t.muted{None}else{
                let parent=if let Some(id)=&p.parent{world(nodes.get(id.as_str()).ok_or_else(||bad("parent"))?,f,nodes,tracks,cache,depth+1)?}else{Some(ID)};
                parent.map(|m|mul(m,matrix(sample(p,f))))
            };cache.insert(p.id.clone(),m);Ok(m)
        }
        let mut cache=BTreeMap::new();let mut draw=vec![];
        let active=self.face_cues.iter().filter(|c|!c.blink&&c.start<=f&&f<c.end).chain(self.face_cues.iter().filter(|c|c.blink&&c.start<=f&&f<c.end)).map(|c|(c.replacement.id.as_str(),c)).collect::<BTreeMap<_,_>>();
        for base in &d.parts{if let Some(mut m)=world(base,f,&nodes,&tracks,&mut cache,0)?{
            let mut mouth_scale=1.;
            let p=if let Some(cue)=active.get(base.id.as_str()){
                let v=&cue.replacement;
                if let Some(cycle)=cue.mouth_cycle_frames{mouth_scale=crate::audiovisual::mouth_scale(f,cycle);}
                let parent=v.parent.as_deref().and_then(|id|nodes.get(id)).ok_or_else(||bad("face cue parent"))?;
                let Some(parent_m)=world(parent,f,&nodes,&tracks,&mut cache,0)? else{continue};
                m=mul(parent_m,matrix(v.keys[0].clone()));v
            }else{base};
            let asset=self.asset_cycles.get(&base.id).map(|frames|&frames[((f-base.start)as usize)%frames.len()]).unwrap_or(&p.asset);
            let(tex,r)=*self.assets.get(asset).ok_or_else(||bad("asset cache stale"))?;
            let mask=if let Some(h)=&p.mask{let(i,mr)=*self.assets.get(h).ok_or_else(||bad("mask cache stale"))?;if mr!=r{return Err(bad("mask dimensions"));}i}else{u32::MAX};
            let [x,y,w,h]=p.rect;let rect=[x-w*(mouth_scale-1.)/2.,y-h*(mouth_scale-1.)/2.,w*mouth_scale,h*mouth_scale];
            draw.push((p.layer,&p.id,cmd(m,rect,r,tex,mask,p.opacity,1920,1080)?));
        }}
        draw.sort_by(|a,b|(a.0,a.1).cmp(&(b.0,b.1)));self.plan.background=premul(d.background);self.plan.frames[0]=draw.into_iter().map(|x|x.2).collect();Ok(())
    }
    pub fn render(&mut self,d:&Document,f:u32,out:&mut[u32])->Result<()>{self.evaluate(d,f)?;self.plan.render(0,out)?;Ok(())}
}
