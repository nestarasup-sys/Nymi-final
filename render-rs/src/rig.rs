//! NMP2 affine draw commands, atlas rectangles, masks and clipping. CPU reference path.
use crate::{premul,over};
use std::io::{self,Read};
const NONE:u32=u32::MAX;
fn bad(s:&str)->io::Error{io::Error::new(io::ErrorKind::InvalidData,s)}
fn word(r:&mut impl Read)->io::Result<u32>{let mut b=[0;4];r.read_exact(&mut b)?;Ok(u32::from_le_bytes(b))}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Command{
    pub bounds:[u32;4], pub inverse:[i32;6], pub rect:[u32;4],
    pub texture:u32,pub mask:u32,pub opacity:u32,
}
#[derive(Clone)]
pub struct RigPlan{
    pub width:u32,pub height:u32,pub background:u32,pub atlas_width:u32,pub atlas_height:u32,
    pub pixels:Vec<u32>,pub frames:Vec<Vec<Command>>,
}
fn four(r:&mut impl Read)->io::Result<[u32;4]>{Ok([word(r)?,word(r)?,word(r)?,word(r)?])}
fn scale(p:u32,a:u32)->u32{
    let c=|s:u32|(((p>>s)&255)*a+127)/255;
    c(0)|c(8)<<8|c(16)<<16|c(24)<<24
}
impl RigPlan{
    pub fn read(mut r:impl Read)->io::Result<Self>{
        if word(&mut r)?!=0x32504d4e{return Err(bad("NMP2 magic"));}
        let width=word(&mut r)?;let height=word(&mut r)?;let n=word(&mut r)?;
        let aw=word(&mut r)?;let ah=word(&mut r)?;let tc=word(&mut r)?;let bg=premul(word(&mut r)?);
        if !(1..=4096).contains(&width)||!(1..=4096).contains(&height)||!(1..=600).contains(&n)
            ||!(1..=2048).contains(&aw)||!(1..=2048).contains(&ah)||!(1..=64).contains(&tc)
            ||u64::from(aw)*u64::from(ah)*u64::from(tc)>4_194_304{return Err(bad("NMP2 budgets"));}
        let mut pixels=Vec::with_capacity((aw*ah*tc) as usize);
        for _ in 0..aw*ah*tc{pixels.push(premul(word(&mut r)?));}
        let mut frames=Vec::with_capacity(n as usize);
        for _ in 0..n{
            let count=word(&mut r)?;if count>256{return Err(bad("command budget"));}
            let mut cmds=Vec::with_capacity(count as usize);
            for _ in 0..count{
                let bounds=four(&mut r)?;
                let mut inverse=[0i32;6];for a in &mut inverse{*a=word(&mut r)? as i32;}
                let rect=four(&mut r)?;let texture=word(&mut r)?;let mask=word(&mut r)?;let opacity=word(&mut r)?;
                let [x0,y0,x1,y1]=bounds;let [x,y,w,h]=rect;
                if x0>x1||y0>y1||x1>width||y1>height||w==0||h==0||u64::from(x)+u64::from(w)>u64::from(aw)
                    ||u64::from(y)+u64::from(h)>u64::from(ah)||texture>=tc||(mask!=NONE&&mask>=tc)||opacity>255{
                    return Err(bad("command bounds/atlas/mask"));
                }
                cmds.push(Command{bounds,inverse,rect,texture,mask,opacity});
            }
            frames.push(cmds);
        }
        if r.read(&mut [0])?!=0{return Err(bad("trailing bytes"));}
        Ok(Self{width,height,background:bg,atlas_width:aw,atlas_height:ah,pixels,frames})
    }
    pub fn render(&self,index:usize,out:&mut [u32])->io::Result<()>{
        let commands=self.frames.get(index).ok_or_else(||bad("frame index"))?;
        if out.len()!=(self.width*self.height) as usize{return Err(bad("output size"));}
        out.fill(self.background);
        for cmd in commands{
            let [x0,y0,x1,y1]=cmd.bounds;let [a,b,c,d,tx,ty]=cmd.inverse.map(i64::from);
            let [rx,ry,rw,rh]=cmd.rect;
            if cmd.opacity==0{continue;}
            for y in y0..y1{
                for x in x0..x1{
                    // Fixed-point inverse maps integer pixel centres into normalized UV.
                    let u=a*i64::from(x)+b*i64::from(y)+tx;
                    let v=c*i64::from(x)+d*i64::from(y)+ty;
                    if !(0..65536).contains(&u)||!(0..65536).contains(&v){continue;}
                    let sx=rx+(u as u32*rw)/65536;let sy=ry+(v as u32*rh)/65536;
                    let local=sy*self.atlas_width+sx;
                    let stride=self.atlas_width*self.atlas_height;
                    let mut src=self.pixels[(cmd.texture*stride+local) as usize];
                    if cmd.mask!=NONE{
                        let alpha=self.pixels[(cmd.mask*stride+local) as usize]>>24;
                        src=scale(src,alpha);
                    }
                    src=scale(src,cmd.opacity);
                    let dst=&mut out[(y*self.width+x) as usize];*dst=over(src,*dst);
                }
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests{
    use super::*;use crate::words_bytes;
    fn sample()->Vec<u32>{vec![0x32504d4e,2,1,1,1,1,2,0xffff0000,0xff0000ff,0x80000000,1,
        0,0,1,1,65536,0,0,65536,0,0,0,0,1,1,0,1,255]}
    #[test]fn mask_clip_and_atlas(){
        let p=RigPlan::read(&words_bytes(&sample())[..]).unwrap();let mut out=[0;2];p.render(0,&mut out).unwrap();
        assert_eq!(out,[0xff7f0080,0xffff0000]);assert!(p.render(1,&mut out).is_err());
    }
    #[test]fn reject_bad(){
        let mut a=sample();a[27]=256;assert!(RigPlan::read(&words_bytes(&a)[..]).is_err());
        let mut a=sample();a.pop();assert!(RigPlan::read(&words_bytes(&a)[..]).is_err());
    }
}
