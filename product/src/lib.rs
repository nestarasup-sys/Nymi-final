#![forbid(unsafe_code)]
use serde::{Serialize,Deserialize};
use serde_json::Value;
use std::{collections::{BTreeMap,BTreeSet},fs::{self,File,OpenOptions},io::{self,Read,Write},path::{Path,PathBuf},sync::Arc};
use sha2::{Sha256,Digest};
pub mod legacy;
pub mod scene;
pub mod characters;
pub mod hair_motion;
pub mod ecosystem;
pub mod wardrobe_grid;
pub mod media_probe;
pub mod audiovisual;
pub mod export;
pub mod backup;
pub const FPS:u32=30;
pub const SAMPLES_PER_FRAME:u64=1600;
pub const MAX_FRAMES:u32=1_000_000;
pub const MAX_JSON:u64=128*1024*1024;
pub const MAX_ASSET:u64=32*1024*1024;
pub type Result<T>=std::result::Result<T,Box<dyn std::error::Error+Send+Sync>>;
pub fn bad(s:&str)->Box<dyn std::error::Error+Send+Sync>{io::Error::new(io::ErrorKind::InvalidData,s).into()}
pub fn hash(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
pub fn read_bounded(p:&Path,max:u64)->Result<Vec<u8>>{
    let mut f=File::open(p)?;if !f.metadata()?.is_file(){return Err(bad("regular file required"));}
    let mut b=Vec::new();(&mut f).take(max+1).read_to_end(&mut b)?;
    if b.len() as u64>max{return Err(bad("file exceeds limit"));}Ok(b)
}
fn valid_hash(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
fn valid_id(s:&str)->bool{!s.is_empty()&&s.len()<=120&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-'||b==b'_')}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Key{pub frame:u32,pub x:f64,pub y:f64,pub rotation:f64,pub sx:f64,pub sy:f64}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part{pub id:String,pub name:String,pub parent:Option<String>,pub track:String,pub layer:i32,pub start:u32,pub end:u32,
pub rect:[f64;4],pub asset:String,pub mask:Option<String>,pub opacity:u8,pub keys:Vec<Key>}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Track{pub id:String,pub name:String,pub hidden:bool,pub locked:bool,pub muted:bool}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document{pub version:u32,pub id:String,pub title:String,pub revision:u64,pub duration:u32,pub background:u32,
pub tracks:Vec<Track>,pub parts:Vec<Part>,pub legacy_source:Option<String>,#[serde(default)] pub legacy_assets:BTreeMap<String,String>,pub unsupported:Vec<String>}
impl Document{
    pub fn validate(&self)->Result<()>{
        if self.version!=1||!valid_id(&self.id)||self.title.trim().is_empty()||self.title.len()>400||!(1..=MAX_FRAMES).contains(&self.duration)||self.tracks.len()>200||self.parts.len()>256{return Err(bad("document version/limits"));}
        if self.legacy_source.as_ref().is_some_and(|s|!valid_hash(s)){return Err(bad("legacy hash"));}
        if self.legacy_assets.len()>5000||self.legacy_assets.iter().any(|(id,h)|!valid_id(id)||!valid_hash(h)){return Err(bad("legacy asset index"));}
        let mut tracks=BTreeSet::new();for t in &self.tracks{if !valid_id(&t.id)||!tracks.insert(&t.id)||t.name.len()>320{return Err(bad("track ID/name"));}}
        let mut parts=BTreeMap::new();for p in &self.parts{
            if !valid_id(&p.id)||parts.insert(&p.id,p).is_some()||!tracks.contains(&p.track)||!valid_hash(&p.asset)||p.mask.as_ref().is_some_and(|s|!valid_hash(s))||p.start>=p.end||p.end>self.duration||p.keys.is_empty()||p.keys.len()>10000||p.keys[0].frame!=p.start||p.name.len()>320{return Err(bad("part references/limits"));}
            if p.rect.iter().any(|x|!x.is_finite()||x.abs()>8192.)||p.rect[2]<=0.||p.rect[3]<=0.{return Err(bad("rect"));}
            let mut previous=None;
            for k in &p.keys{
                if k.frame<p.start||k.frame>=p.end||previous.is_some_and(|f|f>=k.frame)||[k.x,k.y,k.rotation,k.sx,k.sy].iter().any(|x|!x.is_finite()||x.abs()>8192.)||k.sx.abs()<0.01||k.sy.abs()<0.01||k.sx.abs()>16.||k.sy.abs()>16.{return Err(bad("keyframe"));}
                previous=Some(k.frame);
            }
        }
        for p in &self.parts{let mut seen=BTreeSet::new();let mut next=Some(p);while let Some(n)=next{
            if !seen.insert(&n.id)||seen.len()>32{return Err(bad("parent cycle/depth"));}
            next=match &n.parent{Some(id)=>Some(*parts.get(id).ok_or_else(||bad("missing parent"))?),None=>None};
        }}
        Ok(())
    }
}
/// Immutable content-addressed assets and document generations. No in-place overwrite of source.
#[derive(Clone)]
pub struct Store{pub root:PathBuf}
impl Store{
    pub fn new(root:PathBuf)->Result<Self>{fs::create_dir_all(&root)?;for d in ["assets","revisions"]{fs::create_dir_all(root.join(d))?;}Ok(Self{root})}
    fn publish(&self,dir:&Path,name:&str,bytes:&[u8])->Result<()>{
        let dst=dir.join(name);
        if dst.exists(){if read_bounded(&dst,MAX_JSON)?==bytes{return Ok(());}return Err(bad("immutable file conflict"));}
        let mut i=0u32;let (tmp,mut f)=loop{
            let p=dir.join(format!(".pending-{}-{}",std::process::id(),i));
            match OpenOptions::new().write(true).create_new(true).open(&p){Ok(f)=>break(p,f),Err(e) if e.kind()==io::ErrorKind::AlreadyExists=>{i=i.checked_add(1).ok_or_else(||bad("temp names"))?;},Err(e)=>return Err(e.into())}
        };
        let result=(||->Result<()>{f.write_all(bytes)?;f.sync_all()?;drop(f);fs::hard_link(&tmp,&dst)?;Ok(())})();
        let _=fs::remove_file(tmp);result
    }
    pub fn put(&self,b:&[u8])->Result<String>{if b.len() as u64>MAX_ASSET{return Err(bad("asset limit"));}let h=hash(b);self.publish(&self.root.join("assets"),&h,b)?;Ok(h)}
    pub fn asset(&self,h:&str)->Result<Vec<u8>>{if !valid_hash(h){return Err(bad("invalid hash path"));}let b=read_bounded(&self.root.join("assets").join(h),MAX_ASSET)?;if hash(&b)!=h{return Err(bad("asset integrity"));}Ok(b)}
    pub fn head(&self)->Result<Option<String>>{
        let mut latest=None;
        for e in fs::read_dir(self.root.join("revisions"))?{
            let name=e?.file_name().to_string_lossy().into_owned();
            if name.len()!=90||name.get(..20).and_then(|s|s.parse::<u64>().ok()).is_none()||name.get(20..21)!=Some("-")||!name.ends_with(".json")||!name.get(21..85).is_some_and(valid_hash){continue;}
            if latest.as_ref().is_none_or(|n:&String|n<&name){latest=Some(name);}
        }
        Ok(latest)
    }
    pub fn save(&self,d:&Document)->Result<PathBuf>{let head=self.head()?;self.save_against(d,head.as_deref())}
    /// Caller supplies the generation observed when the project was opened/saved.
    pub fn save_against(&self,d:&Document,expected_head:Option<&str>)->Result<PathBuf>{
        d.validate()?;
        // Exclusive short publication lock; stale lock after crash must be explicitly resolved.
        let lock=self.root.join(".publish.lock");
        let _file=OpenOptions::new().write(true).create_new(true).open(&lock).map_err(|_|bad("project publication locked; inspect before removing stale lock"))?;
        struct Guard(PathBuf);impl Drop for Guard{fn drop(&mut self){let _=fs::remove_file(&self.0);}}
        // Windows must close the handle before removing the lock.
        drop(_file);let _guard=Guard(lock);
        if self.head()?.as_deref()!=expected_head{return Err(bad("project changed in another session; reload before saving"));}
        let dir=self.root.join("revisions");
        let b=serde_json::to_vec(d)?;
        let name=format!("{:020}-{}.json",d.revision,hash(&b));
        for item in fs::read_dir(&dir)?{
            let item=item?;let n=item.file_name();let n=n.to_string_lossy();
            if n.ends_with(".json"){
                if let Some(rev)=n.get(..20).and_then(|v|v.parse::<u64>().ok()){if rev>d.revision||(rev==d.revision&&n!=name){return Err(bad("stale or conflicting project revision"));}}
            }
        }
        for p in &d.parts{self.asset(&p.asset)?;if let Some(m)=&p.mask{self.asset(m)?;}}
        if let Some(h)=&d.legacy_source{self.asset(h)?;}for h in d.legacy_assets.values(){self.asset(h)?;}
        audiovisual::Plan::from_doc(d,self)?.verify_media(self)?;
        if b.len() as u64>MAX_JSON{return Err(bad("document size"));}
        self.publish(&self.root.join("revisions"),&name,&b)?;
        Ok(self.root.join("revisions").join(name))
    }
    pub fn recover(&self)->Result<(Document,usize)>{
        let mut paths=fs::read_dir(self.root.join("revisions"))?.filter_map(|e|e.ok()).map(|e|e.path()).filter(|p|p.extension().is_some_and(|x|x=="json")).collect::<Vec<_>>();
        paths.sort();paths.reverse();let mut skipped=0;
        for p in paths{let parsed=(||->Result<Document>{
            let b=read_bounded(&p,MAX_JSON)?;let d:Document=serde_json::from_slice(&b)?;d.validate()?;
            if p.file_name().and_then(|x|x.to_str())!=Some(format!("{:020}-{}.json",d.revision,hash(&b)).as_str()){return Err(bad("generation integrity"));}
            for part in &d.parts{self.asset(&part.asset)?;if let Some(m)=&part.mask{self.asset(m)?;}}if let Some(h)=&d.legacy_source{self.asset(h)?;}for h in d.legacy_assets.values(){self.asset(h)?;}let av=audiovisual::Plan::from_doc(&d,self)?;for c in &av.clips{audiovisual::media_path(self,c)?;}Ok(d)
        })();match parsed{Ok(d)=>return Ok((d,skipped)),Err(_)=>skipped+=1}}
        Err(bad("no valid project generation"))
    }
}
enum History{Part(Part),Structure(Vec<Part>,Vec<Track>)}
pub struct Editor{pub doc:Document,undo:Vec<History>,redo:Vec<History>,pub dirty:bool}
impl Editor{
    pub fn new(doc:Document)->Result<Self>{doc.validate()?;Ok(Self{doc,undo:vec![],redo:vec![],dirty:false})}
    fn bump(&mut self)->Result<()> {self.doc.revision=self.doc.revision.checked_add(1).ok_or_else(||bad("revision overflow"))?;self.dirty=true;Ok(())}
    pub fn edit(&mut self,id:&str,change:impl FnOnce(&mut Part))->Result<()>{
        let i=self.doc.parts.iter().position(|p|p.id==id).ok_or_else(||bad("unknown part"))?;
        if self.doc.tracks.iter().any(|t|t.id==self.doc.parts[i].track&&t.locked){return Err(bad("locked track"));}
        let old=self.doc.parts[i].clone();let mut next=old.clone();change(&mut next);if next.id!=old.id{return Err(bad("ID immutable"));}if next==old{return Ok(());}
        self.doc.parts[i]=next;
        if let Err(e)=self.doc.validate(){self.doc.parts[i]=old;return Err(e);}
        if let Err(e)=self.bump(){self.doc.parts[i]=old;return Err(e);}
        self.undo.push(History::Part(old));if self.undo.len()>256{self.undo.remove(0);}self.redo.clear();Ok(())
    }
    fn restore(&mut self,redo:bool)->Result<bool>{
        let source=if redo{&mut self.redo}else{&mut self.undo};if source.is_empty(){return Ok(false);}
        let rev=self.doc.revision.checked_add(1).ok_or_else(||bad("revision overflow"))?;
        let item=source.pop().unwrap();
        let previous=match item{
            History::Part(p)=>{let i=self.doc.parts.iter().position(|x|x.id==p.id).ok_or_else(||bad("history part"))?;History::Part(std::mem::replace(&mut self.doc.parts[i],p))}
            History::Structure(parts,tracks)=>History::Structure(std::mem::replace(&mut self.doc.parts,parts),std::mem::replace(&mut self.doc.tracks,tracks))
        };
        self.doc.revision=rev;self.dirty=true;if redo{self.undo.push(previous);}else{self.redo.push(previous);}Ok(true)
    }
    fn structural(&mut self,change:impl FnOnce(&mut Document)->Result<()>)->Result<()>{
        let mut next=self.doc.clone();change(&mut next)?;next.validate()?;
        next.revision=self.doc.revision.checked_add(1).ok_or_else(||bad("revision overflow"))?;
        let old=std::mem::replace(&mut self.doc,next);
        self.undo.push(History::Structure(old.parts,old.tracks));self.redo.clear();
        // Bound expensive structural snapshots separately; retain more lightweight edits.
        while self.undo.iter().filter(|h|matches!(h,History::Structure(..))).count()>8{self.undo.remove(0);}
        if self.undo.len()>256{self.undo.remove(0);}self.dirty=true;Ok(())
    }
    fn editable_leaf(&self,id:&str)->Result<Part>{
        let p=self.doc.parts.iter().find(|p|p.id==id).ok_or_else(||bad("part missing"))?;
        if self.doc.tracks.iter().any(|t|t.id==p.track&&t.locked)||p.parent.is_some()||self.doc.parts.iter().any(|c|c.parent.as_deref()==Some(id)){return Err(bad("locked or linked hierarchy; group command required"));}Ok(p.clone())
    }
    fn fresh_id(&self)->Result<String>{let mut i=self.doc.revision;loop{let id=format!("block-{i}");if !self.doc.parts.iter().any(|p|p.id==id){return Ok(id);}i=i.checked_add(1).ok_or_else(||bad("ID overflow"))?;}}
    pub fn split(&mut self,id:&str,frame:u32)->Result<String>{
        let p=self.editable_leaf(id)?;if frame<=p.start||frame>=p.end{return Err(bad("split outside interior"));}
        let new=self.fresh_id()?;let mut left=p.clone();let mut right=p.clone();left.end=frame;right.id=new.clone();right.start=frame;
        left.keys.retain(|k|k.frame<frame);right.keys.retain(|k|k.frame>=frame);
        // Smoothstep is not invariant under reparameterization. Preserve all integer samples in
        // the segment crossing the split, bounded by the document key budget.
        let prev=p.keys.iter().rev().find(|k|k.frame<frame).unwrap().frame;
        if let Some(next)=p.keys.iter().find(|k|k.frame>=frame).map(|k|k.frame){
            if (next-prev) as usize+left.keys.len()+right.keys.len()>10000{return Err(bad("split curve exceeds bounded key budget"));}
            for f in prev+1..frame{left.keys.push(scene::sample(&p,f));}
            let mut tail=(frame..next).map(|f|scene::sample(&p,f)).collect::<Vec<_>>();tail.append(&mut right.keys);right.keys=tail;
        }else{right.keys.insert(0,scene::sample(&p,frame));}
        self.structural(|d|{*d.parts.iter_mut().find(|p|p.id==id).unwrap()=left;d.parts.push(right);Ok(())})?;Ok(new)
    }
    pub fn duplicate(&mut self,id:&str)->Result<String>{
        let mut p=self.editable_leaf(id)?;let new=self.fresh_id()?;let len=p.end-p.start;let end=p.end.checked_add(len).ok_or_else(||bad("duplicate range"))?;if end>self.doc.duration{return Err(bad("duplicate beyond project"));}
        p.id=new.clone();for k in &mut p.keys{k.frame+=len;}p.start=p.end;p.end=end;
        self.structural(|d|{d.parts.push(p);Ok(())})?;Ok(new)
    }
    pub fn delete(&mut self,id:&str)->Result<()>{self.editable_leaf(id)?;self.structural(|d|{d.parts.retain(|p|p.id!=id);Ok(())})}
    pub fn track_state(&mut self,id:&str,hidden:bool,locked:bool,muted:bool)->Result<()>{self.structural(|d|{let t=d.tracks.iter_mut().find(|t|t.id==id).ok_or_else(||bad("track missing"))?;t.hidden=hidden;t.locked=locked;t.muted=muted;Ok(())})}
    pub fn undo(&mut self)->Result<bool>{self.restore(false)}
    pub fn redo(&mut self)->Result<bool>{self.restore(true)}
    pub fn set_key(&mut self,id:&str,key:Key)->Result<()>{
        self.edit(id,|p|match p.keys.binary_search_by_key(&key.frame,|k|k.frame){Ok(i)=>p.keys[i]=key,Err(i)=>p.keys.insert(i,key)})
    }
    pub fn move_part(&mut self,id:&str,start:u32)->Result<()>{
        let p=self.doc.parts.iter().find(|p|p.id==id).ok_or_else(||bad("part ID"))?;
        let duration=p.end-p.start;let end=start.checked_add(duration).ok_or_else(||bad("part interval"))?;
        if end>self.doc.duration{return Err(bad("part outside timeline"));}
        self.edit(id,|p|{for k in &mut p.keys{k.frame=start+(k.frame-p.start);}p.start=start;p.end=end;})
    }
    pub fn trim_end(&mut self,id:&str,end:u32)->Result<()>{
        let p=self.doc.parts.iter().find(|p|p.id==id).ok_or_else(||bad("part ID"))?;
        if end<=p.start||end>self.doc.duration{return Err(bad("invalid trim interval"));}
        self.edit(id,|p|{p.end=end;p.keys.retain(|k|k.frame<end);})
    }
    pub fn apply_bake(&mut self,expected:u64,id:&str,asset:String)->Result<bool>{
        if self.doc.revision!=expected{return Ok(false);}self.edit(id,|p|p.asset=asset)?;Ok(true)
    }
}
#[derive(Clone)]
pub struct Raster{pub w:u32,pub h:u32,pub rgba:Arc<Vec<u32>>}
pub fn decode(bytes:&[u8])->Result<Raster>{
    let mut reader=image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()?;
    let mut limits=image::Limits::default();limits.max_image_width=Some(4096);limits.max_image_height=Some(4096);limits.max_alloc=Some(96*1024*1024);reader.limits(limits);
    let im=reader.decode()?.to_rgba8();let(w,h)=im.dimensions();
    if w==0||h==0||u64::from(w)*u64::from(h)>8_388_608{return Err(bad("image pixel budget"));}
    Ok(Raster{w,h,rgba:Arc::new(im.as_raw().chunks_exact(4).map(|b|u32::from_le_bytes(b.try_into().unwrap())).collect())})
}
pub fn demo(store:&Store)->Result<Document>{
    let mut parts=vec![];let mut tracks=vec![];
    for(i,(name,color,x,y,w,h))in [("Fundo",[39,55,85,255],0.,0.,1920.,1080.),("Corpo",[65,155,215,255],960.,620.,220.,300.),("Cabeça",[244,191,155,255],960.,360.,280.,250.),("Braço",[244,191,155,255],1120.,600.,80.,240.)].into_iter().enumerate(){
        let im=image::RgbaImage::from_pixel(8,8,image::Rgba(color));let mut b=std::io::Cursor::new(Vec::new());image::DynamicImage::ImageRgba8(im).write_to(&mut b,image::ImageFormat::Png)?;
        let id=format!("part-{i}");let tr=format!("track-{i}");tracks.push(Track{id:tr.clone(),name:name.into(),hidden:false,locked:false,muted:false});
        parts.push(Part{id,name:name.into(),parent:None,track:tr,layer:i as i32,start:0,end:6000,rect:if i==0{[0.,0.,w,h]}else{[-w/2.,-h/2.,w,h]},asset:store.put(&b.into_inner())?,mask:None,opacity:255,keys:vec![Key{frame:0,x,y,rotation:0.,sx:1.,sy:1.},Key{frame:30,x:x+if i==3{40.}else{0.},y,rotation:if i==3{45.}else{0.},sx:1.,sy:1.}]});
    }
    let d=Document{version:1,id:"demo".into(),title:"Nymi Alpha 01 — cena sintética".into(),revision:0,duration:6000,background:0xff302018,tracks,parts,legacy_source:None,legacy_assets:BTreeMap::new(),unsupported:vec![]};d.validate()?;Ok(d)
}

pub fn write_rgba_png(path:&Path,w:u32,h:u32,pixels:&[u32])->Result<()>{
    if u64::from(w)*u64::from(h)!=pixels.len()as u64{return Err(bad("PNG dimensions"));}
    let mut bytes=Vec::with_capacity(pixels.len()*4);
    for &p in pixels{let mut v=p.to_le_bytes();let a=u32::from(v[3]);if a>0&&a<255{for k in 0..3{v[k]=((u32::from(v[k])*255+a/2)/a).min(255)as u8;}}bytes.extend(v);}
    let im=image::RgbaImage::from_raw(w,h,bytes).ok_or_else(||bad("PNG size"))?;let mut b=std::io::Cursor::new(Vec::new());image::DynamicImage::ImageRgba8(im).write_to(&mut b,image::ImageFormat::Png)?;
    let mut f=OpenOptions::new().create_new(true).write(true).open(path)?;f.write_all(&b.into_inner())?;f.sync_all()?;Ok(())
}
