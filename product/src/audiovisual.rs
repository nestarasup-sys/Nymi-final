//! Shared Full HD overlays and bounded media references, independent of the UI.
use crate::*;
use std::sync::atomic::{AtomicBool,Ordering};
use ab_glyph::{Font,FontArc,PxScale,ScaleFont,point};
pub const INDEX:&str="nymi-av-v1";
pub const WIDTH:u32=1920;
pub const HEIGHT:u32=1080;
pub const MAX_ACTIVE_CLIPS:usize=4;
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Caption{pub start:u32,pub end:u32,pub kind:String,pub pt:String,pub en:String,pub rect:[u32;4]}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clip{pub start:u32,pub end:u32,pub source_start:u32,pub digest:String,pub size:u64,pub extension:String,pub rect:[u32;4],pub audio:bool}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaceCue{pub start:u32,pub end:u32,pub replacement:Part,#[serde(default,skip_serializing_if="is_false")]pub blink:bool,#[serde(default,skip_serializing_if="Option::is_none")]pub mouth_cycle_frames:Option<u32>}
fn is_false(v:&bool)->bool{!*v}
fn part_category(id:&str,category:&str)->bool{id==format!("equipment-{category}")||id.ends_with(&format!("-equipment-{category}"))}
pub fn eye_part(id:&str)->bool{["olhos","eye-left","eye-right","pupil-left","pupil-right"].iter().any(|cat|part_category(id,cat))}
/// Three discrete samples, from pinned editorV6Export.ts, on a document-local clock.
pub fn mouth_scale(frame:u32,cycle:u32)->f64{
    if cycle==0{return 1.;}
    let phase=f64::from(frame%cycle)/f64::from(cycle);
    let travel=if phase<=0.5{phase*2.}else{(1.-phase)*2.};
    [1.,1.08,1.1325][(travel*2.).round()as usize]
}
/// Port of the pinned deterministic project blink scheduler; native IDs are ASCII.
pub fn blink_events(project_id:&str,duration:u32)->Vec<(u32,u32,f64)>{
    let mut state=2166136261u32;for c in project_id.bytes(){state=(state^u32::from(c)).wrapping_mul(16777619);}
    let mut random=||{state=state.wrapping_add(0x6d2b79f5);let mut v=state;v=(v^(v>>15)).wrapping_mul(v|1);v^=v.wrapping_add((v^(v>>7)).wrapping_mul(v|61));f64::from(v^(v>>14))/4294967296.};
    let mut start=0;let mut events=vec![];
    let duration=duration.min(MAX_FRAMES);
    loop{start+=75+(random()*31.).floor()as u32;let roll=random();if start>=duration{break;}events.push((start,(start+4).min(duration),roll));}events
}
/// Periodic texture sequence, using the existing part geometry and its local frame clock.
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssetCycle{pub part_id:String,pub frames:Vec<String>}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize,Default)]
#[serde(deny_unknown_fields)]
pub struct Plan{pub captions:Vec<Caption>,pub clips:Vec<Clip>,pub english:bool,#[serde(default)]pub face_cues:Vec<FaceCue>,#[serde(default,skip_serializing_if="Vec::is_empty")]pub asset_cycles:Vec<AssetCycle>}
fn rect(r:[u32;4])->bool{r[2]>0&&r[3]>0&&r[0].checked_add(r[2]).is_some_and(|x|x<=WIDTH)&&r[1].checked_add(r[3]).is_some_and(|y|y<=HEIGHT)}
impl Plan{
    pub fn validate(&self,duration:u32)->Result<()>{
        if self.captions.len()>10000||self.clips.len()>500||self.face_cues.len()>20000{return Err(bad("AV item limits"));}
        for c in &self.captions{if c.start>=c.end||c.end>duration||!rect(c.rect)||!matches!(c.kind.as_str(),"fala"|"pensamento"|"narrador")||c.pt.len()>10000||c.en.len()>10000{return Err(bad("caption range/geometry"));}}
        // The vector order is composition order, last active clip on top.
        // End events sort before start events at the same frame (half-open).
        let mut events=vec![];
        for (i,c) in self.clips.iter().enumerate(){if self.clips[..i].contains(c){return Err(bad("duplicate video clip"));}if c.start>=c.end||c.end>duration||c.source_start.checked_add(c.end-c.start).is_none_or(|f|f>MAX_FRAMES)||!valid_hash(&c.digest)||!matches!(c.extension.as_str(),"mp4"|"webm"|"mov"|"m4v")||c.size==0||c.size>16*1024*1024*1024||!rect(c.rect){return Err(bad("media clip range/geometry"));}events.push((c.start,1i32));events.push((c.end,-1i32));}
        events.sort();let mut active=0i32;for(_,delta)in events{active+=delta;if active>MAX_ACTIVE_CLIPS as i32{return Err(bad("active video decoder budget"));}}
        let mut cycles=BTreeSet::new();
        if self.asset_cycles.len()>128{return Err(bad("asset cycle limit"));}
        for cycle in &self.asset_cycles{if !valid_id(&cycle.part_id)||!cycles.insert(cycle.part_id.as_str())||cycle.frames.len()<2||cycle.frames.len()>120||cycle.frames.iter().any(|h|!valid_hash(h)){return Err(bad("asset cycle shape"));}}
        let mut times:BTreeMap<(&str,bool),Vec<(u32,u32)>>=BTreeMap::new();
        for c in &self.face_cues{let p=&c.replacement;if c.start>=c.end||c.end>duration||!valid_id(&p.id)||!valid_hash(&p.asset)||p.mask.as_ref().is_some_and(|h|!valid_hash(h))||p.parent.is_none()||p.keys.len()!=1||p.keys[0].frame!=0||p.rect.iter().any(|x|!x.is_finite()||x.abs()>8192.)||p.rect[2]<=0.||p.rect[3]<=0.{return Err(bad("face cue geometry/range"));}
            let k=&p.keys[0];if [k.x,k.y,k.rotation,k.sx,k.sy].iter().any(|x|!x.is_finite()||x.abs()>8192.)||k.sx.abs()<0.01||k.sy.abs()<0.01||k.sx.abs()>16.||k.sy.abs()>16.{return Err(bad("face cue transform"));}
            if c.blink&&(!eye_part(&p.id)||c.mouth_cycle_frames.is_some())||c.mouth_cycle_frames.is_some_and(|n|!matches!(n,30|60|90|180)||!part_category(&p.id,"mouth")){return Err(bad("face cue animation mode"));}
            times.entry((p.id.as_str(),c.blink)).or_default().push((c.start,c.end));}
        for t in times.values_mut(){t.sort();if t.windows(2).any(|p|p[0].1>p[1].0){return Err(bad("overlapping face cues"));}}Ok(())
    }
    pub fn active_clips(&self,frame:u32)->impl Iterator<Item=(usize,&Clip)>{
        self.clips.iter().enumerate().filter(move|(_,c)|c.start<=frame&&frame<c.end)
    }
    pub fn validate_document(&self,d:&Document)->Result<()>{
        self.validate(d.duration)?;let parts=d.parts.iter().map(|p|(p.id.as_str(),p)).collect::<BTreeMap<_,_>>();
        for cycle in &self.asset_cycles{let base=parts.get(cycle.part_id.as_str()).ok_or_else(||bad("asset cycle target missing"))?;if base.mask.is_some()||d.parts.iter().any(|p|p.parent.as_deref()==Some(cycle.part_id.as_str()))||self.face_cues.iter().any(|cue|cue.replacement.id==cycle.part_id)||cycle.frames.first()!=Some(&base.asset){return Err(bad("asset cycle requires compatible unmasked leaf and initial asset"));}}
        for cue in &self.face_cues{let p=&cue.replacement;let base=parts.get(p.id.as_str()).ok_or_else(||bad("face cue target missing"))?;
            if base.parent!=p.parent||base.track!=p.track||d.parts.iter().any(|x|x.parent.as_deref()==Some(p.id.as_str()))||cue.start<base.start||cue.end>base.end{return Err(bad("face cue requires compatible leaf and interval"));}}
        Ok(())
    }
    pub fn from_doc(d:&Document,s:&Store)->Result<Self>{let p=if let Some(h)=d.legacy_assets.get(INDEX){serde_json::from_slice(&s.asset(h)?)?}else{Self::default()};p.validate_document(d)?;Ok(p)}
    pub fn attach(&self,d:&mut Document,s:&Store)->Result<()>{self.validate_document(d)?;d.legacy_assets.insert(INDEX.into(),s.put(&serde_json::to_vec(self)?)?);Ok(())}
    pub fn verify_media(&self,s:&Store)->Result<()>{self.verify_media_cancelable(s,&AtomicBool::new(false))}
    pub fn verify_media_cancelable(&self,s:&Store,cancel:&AtomicBool)->Result<()> {let mut seen_assets=BTreeSet::new();for c in &self.face_cues{for h in std::iter::once(&c.replacement.asset).chain(c.replacement.mask.iter()){if cancel.load(Ordering::Relaxed){return Err(bad("media verification cancelled"));}if seen_assets.insert(h){s.asset(h)?;}}}for cycle in &self.asset_cycles{for h in &cycle.frames{if cancel.load(Ordering::Relaxed){return Err(bad("media verification cancelled"));}if seen_assets.insert(h){s.asset(h)?;}}}let mut seen=BTreeSet::new();for c in &self.clips{if seen.insert((&c.digest,&c.extension)){let path=media_path(s,c)?;let(n,h)=digest_file_cancelable(&path,cancel)?;if n!=c.size||h!=c.digest{return Err(bad("media integrity"));}}}Ok(())}
}
pub fn media_path(s:&Store,c:&Clip)->Result<PathBuf>{
    if !valid_hash(&c.digest)||!matches!(c.extension.as_str(),"mp4"|"webm"|"mov"|"m4v"){return Err(bad("media path"));}
    let p=s.root.join("av-media").join(format!("{}.{}",c.digest,c.extension));let m=fs::symlink_metadata(&p)?;if !m.is_file()||m.file_type().is_symlink()||m.len()!=c.size{return Err(bad("media unavailable"));}Ok(p)
}
pub fn digest_file(p:&Path)->Result<(u64,String)>{digest_file_cancelable(p,&AtomicBool::new(false))}
pub fn digest_file_cancelable(p:&Path,cancel:&AtomicBool)->Result<(u64,String)>{
    let m=fs::symlink_metadata(p)?;if !m.is_file()||m.file_type().is_symlink(){return Err(bad("regular media file required"));}
    let mut f=File::open(p)?;let mut h=Sha256::new();let mut b=vec![0;1024*1024];let mut total=0u64;
    loop{if cancel.load(Ordering::Relaxed){return Err(bad("media digest cancelled"));}let n=f.read(&mut b)?;if n==0{break;}total=total.checked_add(n as u64).ok_or_else(||bad("media size"))?;if total>16*1024*1024*1024{return Err(bad("media size"));}h.update(&b[..n]);}
    if total!=m.len(){return Err(bad("media changed"));}Ok((total,format!("{:x}",h.finalize())))
}
pub fn copy_media(path:&Path,target:&Store,start:u32,end:u32,source_start:u32,rect:[u32;4],audio:bool)->Result<Clip>{
    let extension=path.extension().and_then(|x|x.to_str()).unwrap_or("").to_ascii_lowercase();
    if !matches!(extension.as_str(),"mp4"|"webm"|"mov"|"m4v"){return Err(bad("media extension"));}
    let(size,digest)=digest_file(path)?;if size==0{return Err(bad("empty media"));}
    let dir=target.root.join("av-media");fs::create_dir_all(&dir)?;
    let dst=dir.join(format!("{digest}.{extension}"));
    if !dst.exists(){let mut i=0;let(tmp,mut f)=loop{let p=dir.join(format!(".copy-{}-{i}",std::process::id()));match OpenOptions::new().write(true).create_new(true).open(&p){Ok(f)=>break(p,f),Err(e)if e.kind()==io::ErrorKind::AlreadyExists=>i+=1,Err(e)=>return Err(e.into())}};
        let r=(||->Result<()>{let n=io::copy(&mut File::open(path)?.take(size+1),&mut f)?;f.sync_all()?;drop(f);if n!=size||digest_file(&tmp)?!=(size,digest.clone()){return Err(bad("media changed during copy"));}if let Err(e)=fs::hard_link(&tmp,&dst){if !dst.exists(){return Err(e.into());}}Ok(())})();let _=fs::remove_file(tmp);r?;
    }
    if digest_file(&dst)?!=(size,digest.clone()){return Err(bad("media collision"));}
    Ok(Clip{start,end,source_start,digest,size,extension,rect,audio})
}
pub fn source_frame(first:u32,index:u32,fps:u32)->Result<u32>{
    if !matches!(fps,24|30){return Err(bad("output FPS"));}first.checked_add((u64::from(index)*30/u64::from(fps))as u32).ok_or_else(||bad("frame overflow"))
}
pub fn output_count(first:u32,end:u32,fps:u32)->Result<u32>{
    if first>=end||end>MAX_FRAMES||!matches!(fps,24|30){return Err(bad("export range/FPS"));}Ok((u64::from(end-first)*u64::from(fps)).div_ceil(30)as u32)
}
pub fn audio_samples(frames:u32,fps:u32)->Result<u64>{if !matches!(fps,24|30){return Err(bad("output FPS"));}Ok(u64::from(frames)*48000/u64::from(fps))}
pub fn windows_font()->Result<FontArc>{
    let root=std::env::var_os("WINDIR").ok_or_else(||bad("Windows font directory unavailable"))?;
    let path=PathBuf::from(root).join("Fonts").join("segoeui.ttf");
    FontArc::try_from_vec(read_bounded(&path,16*1024*1024)?).map_err(|_|bad("Segoe UI font unavailable"))
}
fn blend(dst:&mut u32,rgba:[u8;4]){
    let a=u32::from(rgba[3]);if a==0{return;}let d=dst.to_le_bytes();let mut r=[0;4];
    for k in 0..3{r[k]=((u32::from(rgba[k])*a+u32::from(d[k])*(255-a)+127)/255).min(255)as u8;}
    r[3]=(a+(u32::from(d[3])*(255-a)+127)/255).min(255)as u8;*dst=u32::from_le_bytes(r);
}
#[derive(Clone)]
struct Tile{w:u32,h:u32,pixels:Vec<u32>}
fn caption_tile(c:&Caption,font:&FontArc,english:bool)->Result<Tile>{
    let [_,_,w,h]=c.rect;let text=if english&&!c.en.is_empty(){&c.en}else{&c.pt};
    let mut out=Tile{w,h,pixels:vec![0;(w*h)as usize]};
    if text.is_empty(){return Ok(out);}
    let radius=18i64.min(i64::from(w.min(h))/2);for y in 0..h{for x in 0..w{
        let dx=(radius-i64::from(x).min(i64::from(w-1-x))).max(0);let dy=(radius-i64::from(y).min(i64::from(h-1-y))).max(0);
        if dx*dx+dy*dy<=radius*radius{let border=dx*dx+dy*dy>(radius-2).max(0).pow(2)||x<2||y<2||x+2>=w||y+2>=h;out.pixels[(y*w+x)as usize]=u32::from_le_bytes(if border{[42,34,48,255]}else if c.kind=="pensamento"{[244,240,255,255]}else{[255,255,255,255]});}
    }}
    let pad=16f32;let width=w as f32-pad*2.;let height=h as f32-pad*2.;if width<10.||height<10.{return Err(bad("caption too small"));}
    let mut chosen=None;
    for size in (14..=44).rev(){let scaled=font.as_scaled(PxScale::from(size as f32));let mut lines=vec![String::new()];let mut x=0.;let mut previous=None;
        for ch in text.chars(){if ch=='\r'{continue;}if ch=='\n'{lines.push(String::new());x=0.;previous=None;continue;}
            let id=scaled.glyph_id(ch);if id.0==0&&!ch.is_whitespace(){return Err(bad("font missing caption glyph"));}
            let advance=scaled.h_advance(id)+previous.map_or(0.,|p|scaled.kern(p,id));if x+advance>width&&!lines.last().unwrap().is_empty(){lines.push(String::new());x=0.;previous=None;}
            x+=scaled.h_advance(id)+previous.map_or(0.,|p|scaled.kern(p,id));lines.last_mut().unwrap().push(ch);previous=Some(id);
        }
        let step=scaled.height()+scaled.line_gap().max(0.);if step*lines.len()as f32<=height{chosen=Some((size,lines,step));break;}
    }
    let(size,lines,step)=chosen.ok_or_else(||bad("caption does not fit; enlarge or shorten"))?;let scaled=font.as_scaled(PxScale::from(size as f32));
    let base=pad+(height-step*lines.len()as f32)/2.+scaled.ascent();
    for (row,line) in lines.iter().enumerate(){let mut total=0.;let mut prev=None;for ch in line.chars(){let id=scaled.glyph_id(ch);total+=scaled.h_advance(id)+prev.map_or(0.,|p|scaled.kern(p,id));prev=Some(id);}
        let mut x=(w as f32-total)/2.;let mut prev=None;for ch in line.chars(){let id=scaled.glyph_id(ch);x+=prev.map_or(0.,|p|scaled.kern(p,id));let g=id.with_scale_and_position(PxScale::from(size as f32),point(x,base+row as f32*step));
            if let Some(g)=font.outline_glyph(g){let b=g.px_bounds();g.draw(|gx,gy,v|{let xx=b.min.x as i32+gx as i32;let yy=b.min.y as i32+gy as i32;if xx>=0&&yy>=0&&xx<w as i32&&yy<h as i32{blend(&mut out.pixels[(yy as u32*w+xx as u32)as usize],[34,27,40,(v*255.).round()as u8]);}});}
            x+=scaled.h_advance(id);prev=Some(id);
        }
    }Ok(out)
}
pub struct Overlay{font:Option<FontArc>,tiles:BTreeMap<usize,Tile>,last:Vec<usize>}
impl Overlay{
    pub fn new()->Self{Self{font:None,tiles:BTreeMap::new(),last:vec![]}}
    pub fn draw(&mut self,p:&Plan,frame:u32,out:&mut[u32])->Result<()>{
        if out.len()!=(WIDTH*HEIGHT)as usize{return Err(bad("canvas size"));}
        let active=p.captions.iter().enumerate().filter(|(_,c)|c.start<=frame&&frame<c.end).map(|(i,_)|i).collect::<Vec<_>>();
        if active.len()>8{return Err(bad("simultaneous caption limit"));}
        if active!=self.last{self.tiles.retain(|i,_|active.contains(i));self.last=active.clone();}
        for i in active{let c=&p.captions[i];if !self.tiles.contains_key(&i){if self.font.is_none(){self.font=Some(windows_font()?);}self.tiles.insert(i,caption_tile(c,self.font.as_ref().unwrap(),p.english)?);}
            let tile=&self.tiles[&i];let [x,y,_,_]=c.rect;
            for yy in 0..tile.h{for xx in 0..tile.w{let pix=tile.pixels[(yy*tile.w+xx)as usize];if pix>>24==255{out[((y+yy)*WIDTH+x+xx)as usize]=pix;}else if pix>>24!=0{blend(&mut out[((y+yy)*WIDTH+x+xx)as usize],pix.to_le_bytes());}}}
        }Ok(())
    }
}
pub fn blit_video(r:[u32;4],bytes:&[u8],out:&mut[u32])->Result<()>{
    if !rect(r)||bytes.len()!=r[2]as usize*r[3]as usize*4||out.len()!=(WIDTH*HEIGHT)as usize{return Err(bad("video frame dimensions"));}
    let[x,y,w,h]=r;for row in 0..h{let start=(row*w*4)as usize;let dest=((y+row)*WIDTH+x)as usize;for (i,p) in bytes[start..start+(w*4)as usize].chunks_exact(4).enumerate(){out[dest+i]=u32::from_le_bytes([p[0],p[1],p[2],255]);}}Ok(())
}
pub fn studio_plan(captions:&[crate::ecosystem::Caption],duration:u32)->Result<Plan>{
    let mut p=Plan::default();for c in captions{let w=c.width.round().clamp(1.,1920.)as u32;let h=c.height.round().clamp(1.,1080.)as u32;let x=(c.x-f64::from(w)/2.).round().clamp(0.,f64::from(WIDTH-w))as u32;let y=(c.y-f64::from(h)/2.).round().clamp(0.,f64::from(HEIGHT-h))as u32;
        p.captions.push(Caption{start:0,end:duration,kind:c.kind.clone(),pt:c.text.clone(),en:c.english.clone(),rect:[x,y,w,h]});}
    p.validate(duration)?;Ok(p)
}
