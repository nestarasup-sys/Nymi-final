//! NMP1 validation and CPU oracle candidate. No unsafe code.
#![forbid(unsafe_code)]
pub mod rig;
pub mod target;
#[cfg(feature="gpu")] pub mod adapter;
#[cfg(feature="gpu")] pub mod rig_gpu;
pub mod revision;
use std::io::{self, Read};

pub const MAX_PLAN_BYTES: u64 = 32 * 1024 * 1024;
fn invalid(message: &str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, message) }
fn word(r: &mut impl Read) -> io::Result<u32> {
    let mut b = [0; 4]; r.read_exact(&mut b)?; Ok(u32::from_le_bytes(b))
}
pub fn words_bytes(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}
/// Write little-endian words using fixed scratch space instead of a full-frame allocation.
pub fn write_words(out: &mut impl io::Write, words: &[u32]) -> io::Result<()> {
    let mut bytes = [0u8; 64 * 1024];
    for chunk in words.chunks(bytes.len()/4) {
        for (dst, word) in bytes.chunks_exact_mut(4).zip(chunk) {
            dst.copy_from_slice(&word.to_le_bytes());
        }
        out.write_all(&bytes[..chunk.len()*4])?;
    }
    Ok(())
}
pub const TILE: u32 = 32;
/// Flat offsets followed by ordered sprite indices. Each tile owns a half-open range.
pub fn tile_lists(width:u32,height:u32, sprites:&[Sprite])->Vec<u32> {
    let cols=width.div_ceil(TILE);
    let rows=height.div_ceil(TILE);
    let n=(cols*rows) as usize;
    let mut lists=vec![Vec::<u32>::new();n];
    for (i,s) in sprites.iter().enumerate() {
        let x0=s.x.max(0); let y0=s.y.max(0);
        let x1=(s.x+s.w as i32).min(width as i32);
        let y1=(s.y+s.h as i32).min(height as i32);
        if x1<=x0 || y1<=y0 { continue; }
        for ty in y0 as u32/TILE..=(y1 as u32-1)/TILE {
            for tx in x0 as u32/TILE..=(x1 as u32-1)/TILE {
                lists[(ty*cols+tx) as usize].push(i as u32);
            }
        }
    }
    let mut result=Vec::with_capacity(n+1+lists.iter().map(Vec::len).sum::<usize>());
    let mut offset=(n+1) as u32;
    for list in &lists { result.push(offset); offset+=list.len() as u32; }
    result.push(offset);
    for list in lists { result.extend(list); }
    result
}
pub fn premul(p: u32) -> u32 {
    let a = p >> 24;
    let channel = |shift: u32| (((p >> shift) & 255) * a + 127) / 255;
    channel(0) | channel(8) << 8 | channel(16) << 16 | a << 24
}
pub fn over(src: u32, dst: u32) -> u32 {
    let k = 255 - (src >> 24);
    let c = |shift: u32| ((src >> shift) & 255) + ((((dst >> shift) & 255) * k + 127) / 255);
    c(0) | c(8) << 8 | c(16) << 16 | c(24) << 24
}
#[derive(Clone, Copy, Debug)]
pub struct Sprite { pub x: i32, pub y: i32, pub w: u32, pub h: u32, pub tex: u32, pub flip: u32 }
impl Sprite {
    pub fn words(self) -> [u32;6] { [self.x as u32,self.y as u32,self.w,self.h,self.tex,self.flip] }
}
pub struct Plan {
    pub width: u32, pub height: u32, pub tw: u32, pub th: u32,
    pub background: u32, pub textures: Vec<u32>, pub frames: Vec<Vec<Sprite>>,
}
impl Plan {
    pub fn read(mut r: impl Read) -> io::Result<Self> {
        if word(&mut r)? != 0x31504d4e { return Err(invalid("NMP1 magic")); }
        let w=word(&mut r)?; let h=word(&mut r)?; let n=word(&mut r)?;
        let tw=word(&mut r)?; let th=word(&mut r)?; let tc=word(&mut r)?;
        let background=premul(word(&mut r)?);
        if !(1..=4096).contains(&w) || !(1..=4096).contains(&h) || !(1..=600).contains(&n)
           || !(1..=512).contains(&tw) || !(1..=512).contains(&th) || !(1..=64).contains(&tc)
           || u64::from(tw)*u64::from(th)*u64::from(tc)>4_194_304 { return Err(invalid("plan limits")); }
        let mut textures=Vec::with_capacity((tw*th*tc) as usize);
        for _ in 0..tw*th*tc { textures.push(premul(word(&mut r)?)); }
        let mut frames=Vec::with_capacity(n as usize);
        for _ in 0..n {
            let count=word(&mut r)?;
            if count>256 {return Err(invalid("sprite count"));}
            let mut frame=Vec::with_capacity(count as usize);
            for _ in 0..count {
                let s=Sprite { x:word(&mut r)? as i32, y:word(&mut r)? as i32, w:word(&mut r)?, h:word(&mut r)?,tex:word(&mut r)?,flip:word(&mut r)? };
                if !(-32768..=32768).contains(&s.x) || !(-32768..=32768).contains(&s.y)
                   || !(1..=16384).contains(&s.w) || !(1..=16384).contains(&s.h) || s.tex>=tc || s.flip>1 {return Err(invalid("sprite limits"));}
                frame.push(s);
            }
            frames.push(frame);
        }
        if r.read(&mut [0])?!=0 { return Err(invalid("trailing bytes")); }
        Ok(Self {width:w,height:h,tw,th,background,textures,frames})
    }
    pub fn cpu_frame(&self, frame: &[Sprite], out: &mut [u32]) {
        assert_eq!(out.len(), (self.width*self.height) as usize);
        out.fill(self.background);
        for &s in frame {
            let x0=s.x.max(0); let y0=s.y.max(0);
            let x1=(s.x+s.w as i32).min(self.width as i32); let y1=(s.y+s.h as i32).min(self.height as i32);
            for y in y0..y1 {
                let sy=(y-s.y) as u32*self.th/s.h;
                for x in x0..x1 {
                    let mut sx=(x-s.x) as u32*self.tw/s.w;
                    if s.flip!=0 {sx=self.tw-1-sx;}
                    let src=self.textures[(s.tex*self.tw*self.th+sy*self.tw+sx) as usize];
                    let dst=&mut out[(y as u32*self.width+x as u32) as usize];
                    *dst=over(src,*dst);
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn small() -> Vec<u8> {
        words_bytes(&[0x31504d4e,2,1,1,1,1,1,0xffff0000,0x800000ff,1,0,0,1,1,0,0])
    }
    #[test] fn compositing() {
        let p=Plan::read(&small()[..]).unwrap();
        let mut out=[0;2];p.cpu_frame(&p.frames[0],&mut out);
        assert_eq!(out,[0xff7f0080,0xffff0000]);
        assert_eq!(premul(0x800064ff),0x80003280);
    }
    #[test] fn bounded_writer_and_ordered_tiles() {
        let words:Vec<u32>=(0..40001).map(|n|n*17).collect();
        let mut bytes=Vec::new();write_words(&mut bytes,&words).unwrap();
        assert_eq!(bytes,words_bytes(&words));
        let sprites=[Sprite{x:-1,y:0,w:33,h:32,tex:0,flip:0},Sprite{x:31,y:31,w:2,h:2,tex:0,flip:0},Sprite{x:-8,y:-8,w:2,h:2,tex:0,flip:0}];
        let lists=tile_lists(64,64,&sprites);
        assert_eq!(lists,vec![5,7,8,9,10,0,1,1,1,1]);
        assert_eq!(tile_lists(1,1,&[]),vec![2,2]);
    }
    #[test] fn rejects_bad_input() {
        let mut b=small(); b.pop(); assert!(Plan::read(&b[..]).is_err());
        let mut b=small(); b.push(0); assert!(Plan::read(&b[..]).is_err());
        let mut b=small(); b[4..8].copy_from_slice(&4097u32.to_le_bytes()); assert!(Plan::read(&b[..]).is_err());
        let mut b=small(); let n=b.len(); b[n-8..n-4].copy_from_slice(&1u32.to_le_bytes()); assert!(Plan::read(&b[..]).is_err());
    }
}
