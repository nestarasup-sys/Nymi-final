//! Fixed-step spring chain and mesh geometry ported from d7266a28 hairMotionEngine.ts
//! and hairMotionMeshGeometry.ts. Geometry parity is not raster or export parity.
use crate::{Result,bad};
use serde::{Serialize,Deserialize};
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct Settings{pub wind:f64,pub gust:f64,pub stiffness:f64,pub damping:f64,pub responsiveness:f64,pub anchor:f64,pub speed:f64,pub enabled:bool}
impl Default for Settings{fn default()->Self{Self{wind:-50.,gust:28.,stiffness:42.,damping:52.,responsiveness:55.,anchor:14.,speed:100.,enabled:true}}}
impl Settings{pub fn validate(&self)->Result<()>{for(v,a,b)in[(self.wind,-100.,100.),(self.gust,0.,100.),(self.stiffness,0.,100.),(self.damping,0.,100.),(self.responsiveness,0.,100.),(self.anchor,0.,85.),(self.speed,25.,250.)]{if !v.is_finite()||v<a||v>b{return Err(bad("hair settings"));}}Ok(())}}
#[derive(Clone,Debug)]
pub struct State{pub offsets:Vec<f32>,pub velocities:Vec<f32>,pub previous_head:f64,pub time:f64,pub frame:i64}
impl State{
    pub fn new(segments:usize)->Result<Self>{if !(1..=128).contains(&segments){return Err(bad("hair segments"));}Ok(Self{offsets:vec![0.;segments+1],velocities:vec![0.;segments+1],previous_head:0.,time:0.,frame:-1})}
    pub fn reset(&mut self){self.offsets.fill(0.);self.velocities.fill(0.);self.previous_head=0.;self.time=0.;self.frame=-1;}
    pub fn step(&mut self,s:&Settings,dt:f64,head:f64,phase:f64)->Result<()>{
        s.validate()?;if !dt.is_finite()||!head.is_finite()||!phase.is_finite(){return Err(bad("hair input"));}
        let step=(dt*s.speed/100.).clamp(0.,1./30.);if step==0.{return Ok(());}
        if !s.enabled{self.offsets.fill(0.);self.velocities.fill(0.);self.previous_head=head;return Ok(());}
        let speed=((head-self.previous_head)/step).clamp(-4.,4.);self.previous_head=head;self.time+=step;
        self.offsets[0]=0.;self.velocities[0]=0.;
        let stiffness=12.+s.stiffness*0.72;let damping=2.+s.damping*0.16;
        let breeze=s.wind/100.*0.18+(self.time*2.1+phase).sin()*s.gust/100.*0.08+(self.time*4.7+phase*2.).sin()*s.gust/100.*0.025;
        for i in 1..self.offsets.len(){let weight=i as f64/(self.offsets.len()-1)as f64;
            let target=f64::from(self.offsets[i-1])+breeze*weight*0.17;
            let acceleration=(target-f64::from(self.offsets[i]))*stiffness-f64::from(self.velocities[i])*damping-speed*s.responsiveness/100.*weight*2.;
            self.velocities[i]=(f64::from(self.velocities[i])+acceleration*step).clamp(-3.,3.)as f32;
            self.offsets[i]=(f64::from(self.offsets[i])+f64::from(self.velocities[i])*step).clamp(-0.45,0.45)as f32;
        }Ok(())
    }
    pub fn advance(&mut self,s:&Settings,target:u32,head:impl Fn(u32)->f64,phase:f64)->Result<()>{
        if target>crate::MAX_FRAMES{return Err(bad("hair frame bound"));}
        if i64::from(target)<self.frame{self.reset();}
        if self.frame<0{self.previous_head=head(0);self.frame=0;}
        while self.frame<i64::from(target){let f=self.frame as u32;let a=head(f);let b=head(f+1);for step in 1..=4{self.step(s,1./120.,a+(b-a)*f64::from(step)/4.,phase)?;}self.frame+=1;}Ok(())
    }
    pub fn offset(&self,vertical:f64,anchor:f64)->f64{let root=(anchor/100.).clamp(0.,0.95);let amount=((vertical-root)/(1.-root)).clamp(0.,1.);let position=amount*(self.offsets.len()-1)as f64;let i=(position.floor()as usize).min(self.offsets.len()-2);let f=position-i as f64;(f64::from(self.offsets[i])*(1.-f)+f64::from(self.offsets[i+1])*f)*amount}
}
pub const COLS:usize=24;pub const ROWS:usize=32;
pub fn mesh(state:&State,s:&Settings,intensity:f64,phase:f64,out:&mut[f32])->Result<()>{
    s.validate()?;if !intensity.is_finite()||!(0.0..=150.0).contains(&intensity)||!phase.is_finite()||out.len()!=(COLS+1)*(ROWS+1)*2{return Err(bad("mesh parameters"));}
    for row in 0..=ROWS{let v=row as f64/ROWS as f64;let offset=if s.enabled{(state.offset(v,s.anchor)*intensity/100.).clamp(-0.35,0.35)}else{0.};
        let y=1.-((v+0.15-(offset.abs()*0.08).min(0.06))/1.3)*2.;
        for col in 0..=COLS{let u=col as f64/COLS as f64;let i=(row*(COLS+1)+col)*2;let flutter=if s.enabled{(v*5.+u*3.+state.time*3.+phase).sin()*s.gust/100.*0.015*offset.abs()*4.}else{0.};out[i]=(((u+0.4+offset+flutter)/1.8)*2.-1.)as f32;out[i+1]=y as f32;}
    }Ok(())
}
pub fn loop_offsets(s:&Settings,phase:f64,frames:u32)->Result<Vec<Vec<f32>>>{
    if !matches!(frames,90|120){return Err(bad("hair cycle"));}let mut state=State::new(8)?;
    for _ in 0..240{state.step(s,1./120.,0.,phase)?;}
    let mut samples=vec![state.offsets.clone()];for _ in 1..frames{for _ in 0..4{state.step(s,1./120.,0.,phase)?;}samples.push(state.offsets.clone());}
    let first=samples[0].clone();for f in frames-12..frames{let t=f64::from(f-(frames-12))/11.;let blend=t*t*(3.-2.*t);for (p,a) in samples[f as usize].iter_mut().zip(&first){*p=(f64::from(*p)*(1.-blend)+f64::from(*a)*blend)as f32;}}Ok(samples)
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn legacy_oracle(){
        let s=Settings::default();let mut state=State::new(8).unwrap();state.advance(&s,60,|f|f64::from(f)/1000.,0.4).unwrap();
        // Captured with original Node resolver and source fixture, 2026-11-28.
        let expected=[0.,-0.0023456187918782234,-0.006802230607718229,-0.013212651945650578,-0.02147187665104866,-0.03147932514548302,-0.0430733896791935,-0.055975619703531265,-0.06981454789638519];
        for(a,b)in state.offsets.iter().zip(expected){assert!((f64::from(*a)-b).abs()<1e-6);}
        let mut vertices=vec![0.;(COLS+1)*(ROWS+1)*2];mesh(&state,&s,75.,0.4,&mut vertices).unwrap();
        let sample=[vertices[0],vertices[1],vertices[800],vertices[801],vertices[vertices.len()-2],vertices[vertices.len()-1]];
        for(a,b)in sample.into_iter().zip([-0.5555555820465088,0.7692307829856873,-0.5611224174499512,0.0006218704511411488,0.498320609331131,-0.762786328792572]){assert!((f64::from(a)-b).abs()<1e-6);}
        let reference=state.offsets.clone();state.advance(&s,10,|f|f64::from(f)/1000.,0.4).unwrap();state.advance(&s,60,|f|f64::from(f)/1000.,0.4).unwrap();assert_eq!(state.offsets,reference);assert_eq!(state.offset(0.1,14.),0.);
    }
    #[test]fn loop_seam_and_bounds(){let s=Settings::default();let a=loop_offsets(&s,0.,90).unwrap();assert_eq!(a[0],a[89]);assert!(loop_offsets(&s,0.,91).is_err());let mut bad=s;bad.speed=0.;assert!(bad.validate().is_err());}
}
