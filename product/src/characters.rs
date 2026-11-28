//! Independent catalog and character library. A temporal Document is only an adapter.
use crate::*;
use base64::Engine;
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transform{pub x:f64,pub y:f64,pub rotation:f64,pub sx:f64,pub sy:f64}
impl Default for Transform{fn default()->Self{Self{x:0.,y:0.,rotation:0.,sx:1.,sy:1.}}}
impl Transform{fn key(&self,frame:u32)->Key{Key{frame,x:self.x,y:self.y,rotation:self.rotation,sx:self.sx,sy:self.sy}}}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct Bone{pub id:String,pub name:String,pub parent:Option<String>,pub layer:i32,pub rect:[f64;4],pub image:String,pub transform:Transform,pub hidden:bool}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct Pose{pub name:String,pub transforms:BTreeMap<String,Transform>,#[serde(default)] pub bones:Option<Vec<Bone>>,#[serde(default)] pub source:Option<String>}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct MaleTorso{pub bone:String,pub image:String,pub ratio:[f64;2],pub offset:[f64;2],pub rotation:f64}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct Model{pub name:String,pub slot:u8,pub bones:Vec<Bone>,pub poses:BTreeMap<u8,Pose>,pub source:Option<String>,#[serde(default)] pub source_assets:BTreeMap<String,String>,#[serde(default,skip_serializing_if="Option::is_none")] pub male_torso:Option<MaleTorso>,pub warnings:Vec<String>}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct Component{pub name:String,pub category:String,pub model:String,pub bone:String,pub image:String,pub rect:[f64;4],pub layer:i32,pub transform:Transform}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct WardrobePiece{pub id:String,pub name:String,pub category:String,pub bone:String,pub image:String,pub center:[f64;2],pub ratios:[f64;2],pub rotation:f64}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct Wardrobe{pub name:String,pub model:String,pub pieces:Vec<WardrobePiece>,pub source:String}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct Override{pub transform:Option<Transform>,pub opacity:u8,pub hidden:bool}
impl Default for Override{fn default()->Self{Self{transform:None,opacity:255,hidden:false}}}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct FacePreset{pub name:String,pub model:String,pub components:BTreeMap<String,String>}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct MotionKey{pub frame:u32,pub transform:Transform}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct Motion{pub frames:u32,pub channels:BTreeMap<String,Vec<MotionKey>>}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct Character{pub id:String,pub name:String,pub gender:String,pub model:String,pub pose:Option<u8>,pub revision:u64,
 pub equipped:BTreeMap<String,String>,#[serde(default)] pub wardrobe:Option<String>,#[serde(default)] pub image_overrides:BTreeMap<String,String>,pub overrides:BTreeMap<String,Override>,pub proportions:[u16;6],pub motion:Option<Motion>,#[serde(default)] pub face_presets:BTreeMap<String,String>,#[serde(default)] pub face_mode:Option<String>,#[serde(default)] pub hair_settings:Option<crate::hair_motion::Settings>,#[serde(default,skip_serializing_if="Option::is_none")] pub legacy_source:Option<String>,pub archived:bool}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct Library{pub version:u32,pub revision:u64,pub models:BTreeMap<String,Model>,pub slots:BTreeMap<u8,String>,
pub components:BTreeMap<String,Component>,#[serde(default)] pub wardrobe:BTreeMap<String,Wardrobe>,#[serde(default)] pub face_presets:BTreeMap<String,FacePreset>,pub characters:BTreeMap<String,Character>,pub selected:Option<String>,pub next_id:u64}
impl Default for Library{fn default()->Self{Self{version:1,revision:0,models:BTreeMap::new(),slots:BTreeMap::new(),components:BTreeMap::new(),wardrobe:BTreeMap::new(),face_presets:BTreeMap::new(),characters:BTreeMap::new(),selected:None,next_id:1}}}
fn digest_value<T:Serialize>(v:&T)->Result<String>{Ok(hash(&serde_json::to_vec(v)?))}
fn name_ok(s:&str)->bool{!s.trim().is_empty()&&s.len()<=320}
const FACE:&[&str]=&["olhos","rosto","eye-left","eye-right","pupil-left","pupil-right","brow-left","brow-right","nose","mouth","blush","facial-shadow"];
pub fn is_face_part(id:&str)->bool{id.strip_prefix("equipment-").is_some_and(|c|FACE.contains(&c))}
const CATEGORIES:&[&str]=&["roupa","olhos","rosto","extras","backHair","rearHair","ponytail","frontHair","ahoge","eye-left","eye-right","pupil-left","pupil-right","brow-left","brow-right","nose","mouth","blush","facial-shadow"];
impl Library{
    pub fn publish_model(&mut self,m:Model)->Result<String>{
        if !(1..=10).contains(&m.slot)||!name_ok(&m.name)||m.bones.is_empty()||m.bones.len()>128||m.poses.len()>12{return Err(bad("model limits"));}
        let h=digest_value(&m)?;self.slots.insert(m.slot,h.clone());self.models.insert(h.clone(),m);Ok(h)
    }
    pub fn publish_component(&mut self,c:Component)->Result<String>{
        if !CATEGORIES.contains(&c.category.as_str())||!name_ok(&c.name)||!self.models.get(&c.model).is_some_and(|m|m.bones.iter().any(|b|b.id==c.bone)){return Err(bad("component category/model/anchor"));}
        let h=digest_value(&c)?;self.components.insert(h.clone(),c);Ok(h)
    }
    pub fn publish_face(&mut self,p:FacePreset)->Result<String>{
        if !name_ok(&p.name)||!self.models.contains_key(&p.model)||p.components.iter().any(|(category,h)|!FACE.contains(&category.as_str())||!self.components.get(h).is_some_and(|c|c.model==p.model&&c.category==*category)){return Err(bad("face preset references"));}
        let h=digest_value(&p)?;self.face_presets.insert(h.clone(),p);Ok(h)
    }
    fn validate_wardrobe_bindings(&self,w:&Wardrobe)->Result<()>{
        let m=self.models.get(&w.model).ok_or_else(||bad("wardrobe model"))?;
        if !name_ok(&w.name)||w.pieces.is_empty()||w.pieces.len()>64||!valid_hash(&w.source){return Err(bad("wardrobe shape"));}
        let mut ids=BTreeSet::new();
        for p in &w.pieces{
            if !valid_id(&p.id)||!ids.insert(&p.id)||!name_ok(&p.name)||!valid_hash(&p.image)||!m.bones.iter().any(|b|b.id==p.bone)||p.center.iter().chain(p.ratios.iter()).chain(std::iter::once(&p.rotation)).any(|v|!v.is_finite()||v.abs()>8192.)||p.ratios.iter().any(|v|*v<=0.||*v>16.){return Err(bad("wardrobe binding"));}
        }
        Ok(())
    }
    pub fn publish_wardrobe(&mut self,w:Wardrobe)->Result<String>{self.validate_wardrobe_bindings(&w)?;let h=digest_value(&w)?;self.wardrobe.insert(h.clone(),w);Ok(h)}
    /// Publish an edited set as a new content-addressed revision. Existing users keep the old set.
    pub fn revise_wardrobe(&mut self,source:&str,candidate:Wardrobe)->Result<String>{
        let original=self.wardrobe.get(source).ok_or_else(||bad("wardrobe revision missing"))?;
        if candidate.model!=original.model||candidate.source!=original.source{return Err(bad("wardrobe source/model immutable"));}
        self.publish_wardrobe(candidate)
    }
    pub fn create(&mut self,name:String,model:String,gender:String)->Result<String>{
        if !name_ok(&name)||!self.models.contains_key(&model)||!matches!(gender.as_str(),"female"|"male"){return Err(bad("character name/model/gender"));}
        let id=format!("character-{}",self.next_id);self.next_id=self.next_id.checked_add(1).ok_or_else(||bad("ID overflow"))?;
        if self.characters.contains_key(&id){return Err(bad("ID collision"));}
        self.characters.insert(id.clone(),Character{id:id.clone(),name,gender,model,pose:None,revision:0,equipped:BTreeMap::new(),wardrobe:None,image_overrides:BTreeMap::new(),overrides:BTreeMap::new(),proportions:[100;6],motion:None,face_presets:BTreeMap::new(),face_mode:None,hair_settings:None,legacy_source:None,archived:false});self.selected=Some(id.clone());Ok(id)
    }
    pub fn edit(&mut self,id:&str,expected:u64,f:impl FnOnce(&mut Character))->Result<bool>{
        let old=self.characters.get(id).ok_or_else(||bad("character missing"))?;
        if old.revision!=expected||old.archived{return Ok(false);}
        let mut next=old.clone();f(&mut next);
        if next.id!=id||next.model!=old.model||next.revision!=old.revision{return Err(bad("immutable ID/model revision"));}
        if next==*old{return Ok(true);}
        next.revision=expected.checked_add(1).ok_or_else(||bad("revision overflow"))?;
        self.resolve(&next,0)?;self.characters.insert(id.into(),next);Ok(true)
    }
    /// Duplicate appearance into a new identity, preserving pinned catalog revisions.
    /// Narrative and scene references remain attached to the original character.
    pub fn duplicate_character(&mut self,source:&str,expected:u64,name:String)->Result<String>{
        let old=self.characters.get(source).ok_or_else(||bad("character missing"))?;
        if old.archived||old.revision!=expected{return Err(bad("character archived or stale"));}
        if !name_ok(&name)||self.characters.len()>=10000{return Err(bad("character name/library limit"));}
        let id=format!("character-{}",self.next_id);
        let next_id=self.next_id.checked_add(1).ok_or_else(||bad("ID overflow"))?;
        if self.characters.contains_key(&id){return Err(bad("ID collision"));}
        let mut copy=old.clone();copy.id=id.clone();copy.name=name;copy.revision=0;
        self.resolve(&copy,0)?;
        self.characters.insert(id.clone(),copy);self.next_id=next_id;self.selected=Some(id.clone());Ok(id)
    }
    pub fn duplicate_model(&mut self,source:&str,slot:u8)->Result<String>{
        if self.slots.contains_key(&slot){return Err(bad("destination slot occupied"));}
        let mut m=self.models.get(source).ok_or_else(||bad("source model"))?.clone();m.slot=slot;
        m.name=format!("{} (cópia)",m.name);self.publish_model(m)
    }
    pub fn change_model(&mut self,id:&str,expected:u64,model:String)->Result<bool>{
        let old=self.characters.get(id).ok_or_else(||bad("character missing"))?;
        if old.revision!=expected||old.archived{return Ok(false);}
        if model==old.model{return Ok(true);}
        if !self.models.contains_key(&model){return Err(bad("unknown model revision"));}
        let mut next=old.clone();next.model=model;next.revision=expected.checked_add(1).ok_or_else(||bad("revision overflow"))?;
        // No silent detachment of poses, parts, clothes or presets. Incompatible migrations fail.
        self.resolve(&next,0)?;self.characters.insert(id.into(),next);Ok(true)
    }
    pub fn restore(&mut self,id:&str)->Result<()>{
        let mut c=self.characters.get(id).ok_or_else(||bad("character missing"))?.clone();
        if !c.archived{return Ok(());}c.archived=false;c.revision=c.revision.checked_add(1).ok_or_else(||bad("revision overflow"))?;
        self.resolve(&c,0)?;self.characters.insert(id.into(),c);self.selected=Some(id.into());Ok(())
    }
    pub fn archive(&mut self,id:&str)->Result<()>{
        let rev=self.characters.get(id).ok_or_else(||bad("character missing"))?.revision;
        if !self.edit(id,rev,|c|c.archived=true)?{return Err(bad("character already archived"));}
        if self.selected.as_deref()==Some(id){self.selected=self.characters.values().find(|c|!c.archived).map(|c|c.id.clone());}Ok(())
    }
    pub fn resolve(&self,c:&Character,frame:u32)->Result<Document>{
        let m=self.models.get(&c.model).ok_or_else(||bad("missing model revision"))?;
        if !name_ok(&c.name)||!valid_id(&c.id)||!matches!(c.gender.as_str(),"female"|"male"){return Err(bad("character metadata"));}
        for (v,(a,b)) in c.proportions.iter().zip([(50,150),(60,150),(60,140),(60,140),(60,140),(60,140)]){if *v<a||*v>b{return Err(bad("proportions"));}}
        if let Some(s)=&c.hair_settings{s.validate()?;}
        let pose=c.pose.map(|p|m.poses.get(&p).ok_or_else(||bad("pose missing"))).transpose()?;
        let bones=pose.and_then(|p|p.bones.as_ref()).unwrap_or(&m.bones);
        let ids=bones.iter().map(|b|b.id.as_str()).collect::<BTreeSet<_>>();
        if c.image_overrides.iter().any(|(id,h)|!ids.contains(id.as_str())||!valid_hash(h))||c.overrides.keys().any(|k|!ids.contains(k.as_str())){return Err(bad("unknown override"));}
        if let Some(motion)=&c.motion{
            if motion.frames==0||motion.frames>MAX_FRAMES{return Err(bad("motion duration"));}
            for (id,keys) in &motion.channels{if !ids.contains(id.as_str())||keys.is_empty()||keys.len()>10000||keys[0].frame!=0||keys.last().unwrap().frame>=motion.frames||keys.windows(2).any(|k|k[0].frame>=k[1].frame||k[0].transform.sx.signum()!=k[1].transform.sx.signum()||k[0].transform.sy.signum()!=k[1].transform.sy.signum()){return Err(bad("motion channel"));}
                for k in keys{if !transform_ok(&k.transform){return Err(bad("motion transform"));}}
            }
        }
        let mut parts=vec![];let mut tracks=vec![];
        let mut add=|id:String,name:String,parent:Option<String>,layer:i32,rect:[f64;4],image:String,t:Transform,hidden:bool,opacity:u8|{
            let track=format!("t-{}",id);tracks.push(Track{id:track.clone(),name:name.clone(),hidden,locked:false,muted:false});
            parts.push(Part{id,name,parent,track,layer,start:0,end:1,rect,asset:image,mask:None,opacity,keys:vec![t.key(0)]});
        };
        for b in bones{
            let mut rect=b.rect;let mut image=b.image.clone();let mut t=pose.and_then(|p|p.transforms.get(&b.id)).unwrap_or(&b.transform).clone();
            if let Some(motion)=&c.motion{if let Some(keys)=motion.channels.get(&b.id){t=sample_motion(keys,frame%motion.frames);}}
            let o=c.overrides.get(&b.id);if let Some(v)=o.and_then(|o|o.transform.as_ref()){t=v.clone();}
            // Root width/height and scale; head-local dimensions are independent.
            if b.parent.is_none(){t.sx*=f64::from(c.proportions[0])*f64::from(c.proportions[4])/10000.;t.sy*=f64::from(c.proportions[0])*f64::from(c.proportions[5])/10000.;}
            if b.name.to_lowercase().contains("head")||b.name.to_lowercase().contains("cabeça"){t.sx*=f64::from(c.proportions[1])*f64::from(c.proportions[2])/10000.;t.sy*=f64::from(c.proportions[1])*f64::from(c.proportions[3])/10000.;}
            if c.gender=="male"{if let Some(male)=m.male_torso.as_ref().filter(|v|v.bone==b.id){let w=rect[2]*male.ratio[0];let h=rect[3]*male.ratio[1];rect=[rect[0]+male.offset[0],rect[1]+male.offset[1],w,h];t.rotation+=male.rotation;image=male.image.clone();}}
            add(b.id.clone(),b.name.clone(),b.parent.clone(),b.layer,rect,c.image_overrides.get(&b.id).unwrap_or(&image).clone(),t,false,if b.hidden||o.is_some_and(|o|o.hidden){0}else{o.map_or(255,|o|o.opacity)});
        }
        if c.equipped.iter().any(|(cat,h)|!self.components.get(h).is_some_and(|a|a.category==*cat&&a.model==c.model&&ids.contains(a.bone.as_str()))){return Err(bad("base equipment references"));}
        let mut equipped=c.equipped.clone();
        for (mode,h) in &c.face_presets{if !matches!(mode.as_str(),"idle"|"blink"|"talk")||!self.face_presets.get(h).is_some_and(|p|p.model==c.model){return Err(bad("face preset mode/model"));}}
        if let Some(mode)=&c.face_mode{
            if !matches!(mode.as_str(),"idle"|"blink"|"talk"){return Err(bad("face mode"));}
            if let Some(h)=c.face_presets.get(mode){let p=&self.face_presets[h];for category in FACE{equipped.remove(*category);}equipped.extend(p.components.clone());}
        }
        for (category,h) in &equipped{
            let a=self.components.get(h).ok_or_else(||bad("component missing"))?;
            if &a.category!=category||a.model!=c.model||!ids.contains(a.bone.as_str()){return Err(bad("incompatible component"));}
            add(format!("equipment-{category}"),a.name.clone(),Some(a.bone.clone()),a.layer,a.rect,a.image.clone(),a.transform.clone(),false,255);
        }
        if let Some(h)=&c.wardrobe{
            let w=self.wardrobe.get(h).ok_or_else(||bad("wardrobe missing"))?;if w.model!=c.model{return Err(bad("wardrobe revision mismatch"));}
            for (i,p) in w.pieces.iter().enumerate(){
                let b=bones.iter().find(|b|b.id==p.bone).ok_or_else(||bad("wardrobe anchor unavailable in pose"))?;
                let [x,y,bw,bh]=b.rect;let width=bw*p.ratios[0];let height=bh*p.ratios[1];
                let t=Transform{x:x+bw*(0.5+p.center[0]),y:y+bh*(0.5+p.center[1]),rotation:p.rotation,..Default::default()};
                add(format!("garment-{i:03}"),p.name.clone(),Some(b.id.clone()),b.layer.saturating_add(1),[-width/2.,-height/2.,width,height],p.image.clone(),t,false,255);
            }
        }
        let doc=Document{version:1,id:c.id.clone(),title:c.name.clone(),revision:c.revision,duration:1,background:0,tracks,parts,legacy_source:None,legacy_assets:BTreeMap::new(),unsupported:if c.legacy_source.is_some(){let mut w=m.warnings.clone();w.push("Personagem legado importado parcialmente; recursos/overrides não convertidos preservados no manifesto".into());w}else{m.warnings.clone()}};
        doc.validate()?;Ok(doc)
    }
    pub fn validate(&self,store:&Store)->Result<()>{
        if self.version!=1||self.characters.len()>10000||self.models.len()>2000||self.components.len()>10000||self.wardrobe.len()>2000||self.face_presets.len()>5000||self.next_id==0{return Err(bad("library limits"));}
        for (h,m) in &self.models{
            if digest_value(m)?!=*h||!(1..=10).contains(&m.slot)||!name_ok(&m.name)||m.bones.is_empty()||m.bones.len()>128||m.poses.len()>12{return Err(bad("model integrity"));}
            if let Some(src)=&m.source{store.asset(src)?;}if let Some(v)=&m.male_torso{if !m.bones.iter().any(|b|b.id==v.bone)||v.ratio.iter().any(|x|!x.is_finite()||*x<=0.||*x>16.)||v.offset.iter().any(|x|!x.is_finite()||x.abs()>8192.)||!v.rotation.is_finite(){return Err(bad("male torso"));}store.asset(&v.image)?;}for h in m.source_assets.values(){store.asset(h)?;}
            for b in &m.bones{store.asset(&b.image)?;if !transform_ok(&b.transform){return Err(bad("bone transform"));}}
            let mut c=Character{id:"validation".into(),name:"Model".into(),gender:"female".into(),model:h.clone(),pose:None,revision:0,equipped:BTreeMap::new(),wardrobe:None,image_overrides:BTreeMap::new(),overrides:BTreeMap::new(),proportions:[100;6],motion:None,face_presets:BTreeMap::new(),face_mode:None,hair_settings:None,legacy_source:None,archived:false};
            self.resolve(&c,0)?;
            for (slot,p) in &m.poses{if !(1..=12).contains(slot)||!name_ok(&p.name)||p.transforms.iter().any(|(id,t)|!m.bones.iter().any(|b|&b.id==id)||!transform_ok(t)){return Err(bad("pose integrity"));}if let Some(src)=&p.source{store.asset(src)?;}if let Some(bones)=&p.bones{if bones.len()>128||bones.iter().any(|b|!m.bones.iter().any(|base|base.id==b.id)){return Err(bad("pose parts"));}for b in bones{store.asset(&b.image)?;}}c.pose=Some(*slot);self.resolve(&c,0)?;}
        }
        for (slot,h) in &self.slots{if !self.models.get(h).is_some_and(|m|m.slot==*slot){return Err(bad("slot index"));}}
        for (h,c) in &self.components{if digest_value(c)?!=*h||!CATEGORIES.contains(&c.category.as_str())||!name_ok(&c.name)||!self.models.get(&c.model).is_some_and(|m|m.bones.iter().any(|b|b.id==c.bone))||!transform_ok(&c.transform)||c.rect.iter().any(|x|!x.is_finite()||x.abs()>8192.)||c.rect[2]<=0.||c.rect[3]<=0.{return Err(bad("component integrity"));}store.asset(&c.image)?;}
        for(h,p)in &self.face_presets{if digest_value(p)?!=*h||!name_ok(&p.name)||!self.models.contains_key(&p.model)||p.components.iter().any(|(category,h)|!FACE.contains(&category.as_str())||!self.components.get(h).is_some_and(|c|c.model==p.model&&c.category==*category)){return Err(bad("face preset integrity"));}}
        for(h,w)in &self.wardrobe{
            if digest_value(w)?!=*h{return Err(bad("wardrobe integrity"));}
            self.validate_wardrobe_bindings(w)?;store.asset(&w.source)?;
            for p in &w.pieces{store.asset(&p.image)?;}
        }
        for(id,c)in &self.characters{if id!=&c.id{return Err(bad("character index"));}self.resolve(c,0)?;if let Some(src)=&c.legacy_source{store.asset(src)?;}for h in c.image_overrides.values(){store.asset(h)?;}if let Some(m)=&c.motion{for keys in m.channels.values(){for k in keys{if !transform_ok(&k.transform){return Err(bad("motion transform"));}}}}}
        if self.selected.as_ref().is_some_and(|id|!self.characters.get(id).is_some_and(|c|!c.archived)){return Err(bad("selection"));}
        Ok(())
    }
}
fn transform_ok(t:&Transform)->bool{[t.x,t.y,t.rotation,t.sx,t.sy].iter().all(|x|x.is_finite()&&x.abs()<=8192.)&&t.sx.abs()>=0.01&&t.sy.abs()>=0.01&&t.sx.abs()<=16.&&t.sy.abs()<=16.}
pub fn sample_motion(keys:&[MotionKey],f:u32)->Transform{
    let i=keys.partition_point(|k|k.frame<=f).saturating_sub(1);let a=&keys[i];let Some(b)=keys.get(i+1)else{return a.transform.clone()};
    let t=f.saturating_sub(a.frame)as f64/(b.frame-a.frame)as f64;let t=t*t*(3.-2.*t);let l=|a:f64,b:f64|a+(b-a)*t;let a=&a.transform;let b=&b.transform;
    Transform{x:l(a.x,b.x),y:l(a.y,b.y),rotation:a.rotation+((b.rotation-a.rotation+180.).rem_euclid(360.)-180.)*t,sx:l(a.sx,b.sx),sy:l(a.sy,b.sy)}
}
pub struct LibraryStore{pub assets:Store,dir:PathBuf}
impl LibraryStore{
    pub fn open(root:PathBuf)->Result<Self>{let assets=Store::new(root)?;let dir=assets.root.join("library-generations");fs::create_dir_all(&dir)?;Ok(Self{assets,dir})}
    fn files(&self)->Result<Vec<PathBuf>>{let mut p=fs::read_dir(&self.dir)?.filter_map(|e|e.ok()).map(|e|e.path()).filter(|p|p.file_name().and_then(|n|n.to_str()).is_some_and(|n|n.len()==90&&n.ends_with(".json")&&n.get(..20).and_then(|s|s.parse::<u64>().ok()).is_some()&&n.get(20..21)==Some("-")&&n.get(21..85).is_some_and(valid_hash))).collect::<Vec<_>>();p.sort();p.reverse();Ok(p)}
    pub fn load(&self)->Result<(Library,Option<String>,usize)>{
        let p=self.files()?;let head=p.first().and_then(|p|p.file_name()).map(|n|n.to_string_lossy().into_owned());
        if p.is_empty(){return Ok((Library::default(),None,0));}
        for(i,path)in p.iter().enumerate(){let result=(||->Result<Library>{let bytes=read_bounded(path,MAX_JSON)?;let l:Library=serde_json::from_slice(&bytes)?;if path.file_name().and_then(|n|n.to_str())!=Some(format!("{:020}-{}.json",l.revision,hash(&bytes)).as_str()){return Err(bad("library hash"));}l.validate(&self.assets)?;Ok(l)})();if let Ok(l)=result{return Ok((l,head,i));}}
        Err(bad("no valid library generation"))
    }
    pub fn save(&self,l:&mut Library,expected:Option<&str>)->Result<String>{
        let lock=self.dir.join(".publish.lock");let f=OpenOptions::new().write(true).create_new(true).open(&lock).map_err(|_|bad("library locked; inspect stale lock"))?;
        struct Guard(PathBuf);impl Drop for Guard{fn drop(&mut self){let _=fs::remove_file(&self.0);}}drop(f);let _guard=Guard(lock);
        let head=self.files()?.first().and_then(|p|p.file_name()).map(|n|n.to_string_lossy().into_owned());
        if head.as_deref()!=expected{return Err(bad("library changed; reopen before saving"));}
        l.validate(&self.assets)?;
        let mut next=l.clone();next.revision=head.as_deref().and_then(|n|n.get(..20)).and_then(|v|v.parse::<u64>().ok()).unwrap_or(l.revision).max(l.revision).checked_add(1).ok_or_else(||bad("library revision"))?;
        let b=serde_json::to_vec(&next)?;if b.len()as u64>MAX_JSON{return Err(bad("library size"));}
        let name=format!("{:020}-{}.json",next.revision,hash(&b));self.assets.publish(&self.dir,&name,&b)?;*l=next;Ok(name)
    }
}
/// Inline legacy FabricatorProject subset; original raw JSON retained, no writes to source.
fn sidecar(manifest:&Path,rel:&Path)->Result<Vec<u8>>{
    let root=manifest.parent().ok_or_else(||bad("manifest folder"))?.canonicalize()?;
    let p=root.join(rel).canonicalize()?;if !p.starts_with(&root){return Err(bad("sidecar escapes source"));}
    read_bounded(&p,MAX_ASSET)
}
/// Model or pose manifest with inline images or legacy parts/*.png sidecars.
pub fn import_model(path:&Path,store:&Store)->Result<Model>{
    let raw=read_bounded(path,MAX_ASSET)?;let v:Value=serde_json::from_slice(&raw)?;
    if v["schemaVersion"]!=1{return Err(bad("Fabricator schemaVersion"));}
    let slot=u8::try_from(v["slot"].as_u64().ok_or_else(||bad("slot"))?)?;
    let name=v["name"].as_str().ok_or_else(||bad("name"))?.to_owned();
    let number=|v:&Value,k:&str|v[k].as_f64().filter(|n|n.is_finite()).ok_or_else(||bad("model geometry"));
    let width=number(&v,"width")?;let height=number(&v,"height")?;
    if width<=0.||height<=0.||width>8192.||height>8192.{return Err(bad("model dimensions"));}
    let scale=(800./height).min(1500./width);
    let parts=v["parts"].as_array().ok_or_else(||bad("parts"))?;if parts.len()>128{return Err(bad("model parts"));}
    let order=v["layerOrder"].as_array().map(|a|a.iter().filter_map(Value::as_str).collect::<Vec<_>>()).unwrap_or_default();
    let mut source_assets=BTreeMap::new();
    if let Some(file)=v["sourceFile"].as_str().or_else(||v["sourceAssetName"].as_str()){if v["sourceDataUrl"].is_null(){if !file.starts_with("source-")||!file.bytes().all(|x|x.is_ascii_alphanumeric()||matches!(x,b'-'|b'.')){return Err(bad("source filename"));}let b=sidecar(path,Path::new(file))?;source_assets.insert("source-image".into(),store.put(&b)?);}}
    let mut bones=vec![];for(i,p)in parts.iter().enumerate(){
        let id=p["id"].as_str().ok_or_else(||bad("part ID"))?.to_owned();let name=p["name"].as_str().ok_or_else(||bad("part name"))?.to_owned();
        let (x,y,w,h,r)=(number(p,"x")?,number(p,"y")?,number(p,"width")?,number(p,"height")?,number(p,"rotation")?);
        if !valid_id(&id){return Err(bad("invalid part ID"));}
        let bytes=if let Some(url)=p["dataUrl"].as_str(){
            let (prefix,b64)=url.split_once(',').ok_or_else(||bad("data URL"))?;if !matches!(prefix,"data:image/png;base64"|"data:image/jpeg;base64"|"data:image/webp;base64"){return Err(bad("image type"));}
            base64::engine::general_purpose::STANDARD.decode(b64)?
        }else{sidecar(path,&PathBuf::from("parts").join(format!("{id}.png")))?};
        decode(&bytes)?;let image=store.put(&bytes)?;
        if p["chromaBaseSaved"]==true{let b=sidecar(path,&PathBuf::from("parts").join(format!("{id}.base.png")))?;source_assets.insert(format!("chroma-{id}"),store.put(&b)?);}

        let hidden=v["hiddenPartIds"].as_array().is_some_and(|a|a.iter().any(|x|x.as_str()==Some(&id)));
        let layer=order.iter().position(|s|*s==id).unwrap_or(order.len()+i) as i32;
        bones.push(Bone{id,name,parent:None,layer,rect:[-w*scale/2.,-h*scale/2.,w*scale,h*scale],image,transform:Transform{x:960.+(x+w/2.-width/2.)*scale,y:540.+(y+h/2.-height/2.)*scale,rotation:r,..Default::default()},hidden});
    }
    // Convert source canvas pivots to local parent transforms while retaining the assembled pose.
    let mut parents=BTreeMap::<String,String>::new();let mut anchors=BTreeMap::<String,(f64,f64)>::new();
    if let Some(joints)=v["joints"].as_array(){for j in joints{
        let parent=j["parentPartId"].as_str().ok_or_else(||bad("joint parent"))?;
        let child=j["childPartId"].as_str().ok_or_else(||bad("joint child"))?;
        if !bones.iter().any(|b|b.id==parent)||!bones.iter().any(|b|b.id==child)||parent==child||parents.insert(child.into(),parent.into()).is_some(){return Err(bad("ambiguous joint hierarchy"));}
        for(id,k)in[(parent,"parentAnchor"),(child,"childAnchor")]{
            let p=&j[k];anchors.entry(id.into()).or_insert((number(p,"x")?,number(p,"y")?));
        }
    }}
    for p in parts{if p["jointAnchor"].is_object(){let id=p["id"].as_str().unwrap();anchors.insert(id.into(),(number(&p["jointAnchor"],"x")?,number(&p["jointAnchor"],"y")?));}}
    for b in &mut bones{if let Some((x,y))=anchors.get(&b.id){
        let(px,py)=(960.+(*x-width/2.)*scale,540.+(*y-height/2.)*scale);
        let(s,c)=(-b.transform.rotation).to_radians().sin_cos();let(dx,dy)=(b.transform.x-px,b.transform.y-py);
        b.rect[0]+=c*dx-s*dy;b.rect[1]+=s*dx+c*dy;b.transform.x=px;b.transform.y=py;
    }}
    let world=bones.iter().map(|b|(b.id.clone(),b.transform.clone())).collect::<BTreeMap<_,_>>();
    for b in &mut bones{if let Some(parent)=parents.get(&b.id){
        let p=&world[parent];let(s,c)=(-p.rotation).to_radians().sin_cos();let(dx,dy)=(b.transform.x-p.x,b.transform.y-p.y);
        b.transform.x=c*dx-s*dy;b.transform.y=s*dx+c*dy;b.transform.rotation-=p.rotation;b.parent=Some(parent.clone());
    }}
    let mut warnings=vec!["Importação parcial: geometria normalizada para preview; campos originais preservados".into()];
    if !parents.is_empty(){warnings.push("Hierarquia de juntas convertida; regras de encaixe fixo, ponte de pele e deformação ainda não validadas".into());}
    let male_torso=if let Some(p)=v.get("maleTorso").filter(|x|x.is_object()){
        let base=parts.iter().find(|p|p["name"].as_str().is_some_and(|n|["tronco","corpo","torso","body"].iter().any(|k|n.to_lowercase().contains(k)))).ok_or_else(||bad("male torso source body"))?;
        let bone=base["id"].as_str().ok_or_else(||bad("torso ID"))?.to_owned();
        let bytes=if let Some(url)=p["dataUrl"].as_str(){let(pre,b64)=url.split_once(',').ok_or_else(||bad("male torso data URL"))?;if pre!="data:image/png;base64"{return Err(bad("male torso image type"));}base64::engine::general_purpose::STANDARD.decode(b64)?}else{sidecar(path,&PathBuf::from("parts").join("male-torso.png"))?};
        decode(&bytes)?;let x=number(p,"x")?-number(base,"x")?;let y=number(p,"y")?-number(base,"y")?;
        let(s,c)=(-number(base,"rotation")?).to_radians().sin_cos();let rw=number(p,"width")?/number(base,"width")?;let rh=number(p,"height")?/number(base,"height")?;
        warnings.push("Variante de torso importada; geometria e contornos de pele ainda requerem comparação".into());
        Some(MaleTorso{bone,image:store.put(&bytes)?,ratio:[rw,rh],offset:[(c*x-s*y)*scale,(s*x+c*y)*scale],rotation:number(p,"rotation")?-number(base,"rotation")?})
    }else{None};
    Ok(Model{name,slot,bones,poses:BTreeMap::new(),source:Some(store.put(&raw)?),source_assets,male_torso,warnings})
}
pub fn demo_model(store:&Store)->Result<Model>{
    let mut bones=vec![];
    for (id,name,parent,x,y,w,h,color,layer) in [
        ("body","Corpo",None,960.,620.,200.,250.,[168,168,168,255],1),
        ("head","Cabeça",Some("body"),0.,-220.,300.,260.,[244,191,155,255],3),
        ("arm","Braço",Some("body"),110.,-90.,70.,200.,[244,191,155,255],2),
        ("leg-l","Perna E",Some("body"),-55.,120.,75.,190.,[83,90,130,255],0),
        ("leg-r","Perna D",Some("body"),55.,120.,75.,190.,[83,90,130,255],0)]{
        let image=solid(store,color)?;
        bones.push(Bone{id:id.into(),name:name.into(),parent:parent.map(str::to_owned),layer,rect:if id=="arm"{[-w/2.,0.,w,h]}else{[-w/2.,-h/2.,w,h]},image,transform:Transform{x,y,..Default::default()},hidden:false});
    }
    let mut transforms=BTreeMap::new();transforms.insert("arm".into(),Transform{x:110.,y:-90.,rotation:-65.,..Default::default()});
    Ok(Model{name:"Modelo sintético".into(),slot:1,bones,poses:BTreeMap::from([(1,Pose{name:"Acenar".into(),transforms,bones:None,source:None})]),source:None,source_assets:BTreeMap::new(),male_torso:None,warnings:vec![]})
}
pub fn solid(store:&Store,color:[u8;4])->Result<String>{
    let im=image::RgbaImage::from_pixel(8,8,image::Rgba(color));let mut b=std::io::Cursor::new(Vec::new());image::DynamicImage::ImageRgba8(im).write_to(&mut b,image::ImageFormat::Png)?;store.put(&b.into_inner())
}
/// Exact fixed-palette substitution; alpha preserved. Not the full legacy recolor algorithm.
pub fn recolor(store:&Store,asset:&str,from:[u8;3],to:[u8;3])->Result<String>{
    let r=decode(&store.asset(asset)?)?;let mut bytes=Vec::with_capacity(r.rgba.len()*4);
    for &p in r.rgba.iter(){let mut p=p.to_le_bytes();if p[..3]==from{p[..3].copy_from_slice(&to);}bytes.extend_from_slice(&p);}
    let im=image::RgbaImage::from_raw(r.w,r.h,bytes).ok_or_else(||bad("recolor size"))?;let mut b=std::io::Cursor::new(Vec::new());image::DynamicImage::ImageRgba8(im).write_to(&mut b,image::ImageFormat::Png)?;store.put(&b.into_inner())
}

/// Identity contract for Studio/Editor and future Roteiros cast. A snapshot never edits the source.
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct CharacterLink{pub character_id:String,pub character_revision:u64,pub model_revision:String}
pub fn scene_snapshot(l:&Library,id:&str,source:&Store,target:&Store,frame:u32)->Result<Document>{
    let c=l.characters.get(id).ok_or_else(||bad("character missing"))?;
    if c.archived{return Err(bad("archived character"));}
    let mut d=l.resolve(c,frame)?;if let Some(s)=&c.hair_settings{crate::hair_motion::persist(&mut d,source,s,frame)?;}
    for p in &d.parts{target.put(&source.asset(&p.asset)?)?;}
    let link=CharacterLink{character_id:c.id.clone(),character_revision:c.revision,model_revision:c.model.clone()};
    // Store separate immutable link; no claim of live synchronization.
    target.publish(&target.root,"character-source.json",&serde_json::to_vec_pretty(&link)?)?;
    d.duration=300;d.revision=0;d.background=0xfff4eef8;for p in &mut d.parts{p.end=300;}
    d.validate()?;Ok(d)
}

pub fn import_pose(path:&Path,store:&Store,model:&mut Model)->Result<u8>{
    let v:Value=serde_json::from_slice(&read_bounded(path,MAX_ASSET)?)?;
    if v["sourceModelSlot"].as_u64()!=Some(u64::from(model.slot)){return Err(bad("pose source slot differs"));}
    let imported=import_model(path,store)?;let slot=imported.slot;
    if !(1..=12).contains(&slot)||imported.bones.iter().any(|b|!model.bones.iter().any(|m|m.id==b.id)){return Err(bad("pose IDs/slot incompatible"));}
    for (id,h) in imported.source_assets{model.source_assets.insert(format!("pose-{slot}-{id}"),h);}
    model.poses.insert(slot,Pose{name:imported.name,transforms:BTreeMap::new(),bones:Some(imported.bones),source:imported.source});
    model.warnings.push("Pose importada como snapshot de partes; continuidade de roupas e juntas ainda requer oracle".into());
    Ok(slot)
}

/// Explicit target anchor; same local geometry and image (legacy shoe copy policy).
/// This is an independent piece, not yet the legacy pair metadata or deformation glue.
pub fn copy_wardrobe_piece(w:&mut Wardrobe,source:&str,target:&str,new_id:&str)->Result<()>{
    if !valid_id(new_id)||w.pieces.len()>=64||w.pieces.iter().any(|p|p.id==new_id){return Err(bad("wardrobe copy ID/limit"));}
    let mut p=w.pieces.iter().find(|p|p.id==source).ok_or_else(||bad("wardrobe piece"))?.clone();
    if p.bone==target||!valid_id(target){return Err(bad("choose a different anchor"));}
    p.id=new_id.into();p.bone=target.into();w.pieces.push(p);Ok(())
}
/// Non-destructive horizontal cut in source pixels, keeping the two pieces in the same
/// bone-local coordinate system. No automatic joint inference or deformation.
pub fn cut_wardrobe_piece(w:&mut Wardrobe,store:&Store,source:&str,new_id:&str,row:u32)->Result<()>{
    if !valid_id(new_id)||w.pieces.len()>=64||w.pieces.iter().any(|p|p.id==new_id){return Err(bad("wardrobe cut ID/limit"));}
    let i=w.pieces.iter().position(|p|p.id==source).ok_or_else(||bad("wardrobe piece"))?;
    let old=w.pieces[i].clone();
    // A rotated piece needs the bone aspect ratio to convert its center offset.
    if old.rotation.abs()>1e-9{return Err(bad("cut requires zero relative rotation"));}
    let r=decode(&store.asset(&old.image)?)?;
    if row==0||row>=r.h{return Err(bad("cut outside image"));}
    let width=r.w;let height=r.h;let fraction=f64::from(row)/f64::from(height);
    let encode=|top:u32,bottom:u32|->Result<String>{
        let mut bytes=Vec::with_capacity((width*(bottom-top)*4)as usize);
        for v in &r.rgba[(top*width)as usize..(bottom*width)as usize]{bytes.extend(v.to_le_bytes());}
        let im=image::RgbaImage::from_raw(width,bottom-top,bytes).ok_or_else(||bad("cut image"))?;
        let mut b=std::io::Cursor::new(Vec::new());image::DynamicImage::ImageRgba8(im).write_to(&mut b,image::ImageFormat::Png)?;store.put(&b.into_inner())
    };
    let mut upper=old.clone();let mut lower=old.clone();lower.id=new_id.into();
    upper.image=encode(0,row)?;lower.image=encode(row,height)?;
    upper.ratios[1]=old.ratios[1]*fraction;lower.ratios[1]=old.ratios[1]*(1.-fraction);
    upper.center[1]=old.center[1]-old.ratios[1]*(1.-fraction)/2.;
    lower.center[1]=old.center[1]+old.ratios[1]*fraction/2.;
    w.pieces[i]=upper;w.pieces.insert(i+1,lower);Ok(())
}
pub fn import_wardrobe(path:&Path,store:&Store,model_hash:&str,model:&Model)->Result<Wardrobe>{
    let raw=read_bounded(path,MAX_ASSET)?;let v:Value=serde_json::from_slice(&raw)?;
    if v["schemaVersion"]!=1||v["modelSlot"].as_u64()!=Some(u64::from(model.slot)){return Err(bad("wardrobe schema/model slot"));}
    let name=v["name"].as_str().ok_or_else(||bad("wardrobe name"))?.to_owned();let a=v["components"].as_array().ok_or_else(||bad("wardrobe pieces"))?;
    if a.is_empty()||a.len()>64{return Err(bad("wardrobe count"));}
    let mut pieces=vec![];
    for p in a{
        let string=|k:&str|p[k].as_str().map(str::to_owned).ok_or_else(||bad("wardrobe metadata"));
        let id=string("id")?;let bone=string("attachedPartId")?;if !valid_id(&id)||!model.bones.iter().any(|b|b.id==bone){return Err(bad("wardrobe IDs"));}
        let b=&p["binding"];if b["version"]!=1||b["boneId"].as_str()!=Some(bone.as_str()){return Err(bad("explicit legacy binding required"));}
        let number=|k:&str|b[k].as_f64().filter(|v|v.is_finite()).ok_or_else(||bad("wardrobe ratio"));
        let png=sidecar(path,&PathBuf::from("parts").join(format!("{id}.png")))?;decode(&png)?;
        pieces.push(WardrobePiece{id,name:string("name")?,category:string("category")?,bone,image:store.put(&png)?,center:[number("localCenterX")?,number("localCenterY")?],ratios:[number("widthRatio")?,number("heightRatio")?],rotation:number("relativeRotation")?});
    }
    Ok(Wardrobe{name,model:model_hash.into(),pieces,source:store.put(&raw)?})
}

/// Read-only import of the real CustomizerCharacter[] manifest; preserve IDs and raw record bytes.
/// Only model/pose/gender/proportions are resolved here; appearance fields are retained for later conversion.
pub fn import_roster(path:&Path,store:&Store,l:&mut Library)->Result<usize>{
    let raw=read_bounded(path,MAX_ASSET)?;let v:Value=serde_json::from_slice(&raw)?;let a=v.as_array().ok_or_else(||bad("character manifest array"))?;
    if a.len()>500{return Err(bad("roster limit"));}let mut candidate=l.clone();
    for v in a{
        let id=v["id"].as_str().filter(|id|valid_id(id)).ok_or_else(||bad("character ID"))?.to_owned();
        if candidate.characters.contains_key(&id){return Err(bad("character ID already exists"));}
        let name=v["name"].as_str().filter(|n|name_ok(n)).ok_or_else(||bad("character name"))?.to_owned();let custom=v["customization"].as_object().ok_or_else(||bad("customization"))?;
        let slot=custom.get("modelSlot").and_then(Value::as_u64).unwrap_or(1);let slot=u8::try_from(slot)?;
        let model=candidate.slots.get(&slot).cloned().ok_or_else(||bad("import the referenced model first"))?;
        let pose=custom.get("poseSlot").and_then(Value::as_u64).map(u8::try_from).transpose()?;
        let gender=custom.get("gender").and_then(Value::as_str).unwrap_or("female").to_owned();
        let mut proportions=[100u16;6];
        if let Some(p)=custom.get("proportions"){for(i,(key,min,max))in [("scale",50.,150.),("head",60.,150.),("headWidth",60.,140.),("headHeight",60.,140.),("width",60.,140.),("height",60.,140.)].into_iter().enumerate(){if let Some(n)=p[key].as_f64(){proportions[i]=n.clamp(min,max).round()as u16;}}}
        let c=Character{id:id.clone(),name,gender,model,pose,revision:0,equipped:BTreeMap::new(),wardrobe:None,image_overrides:BTreeMap::new(),overrides:BTreeMap::new(),proportions,motion:None,face_presets:BTreeMap::new(),face_mode:None,hair_settings:None,legacy_source:Some(store.put(&serde_json::to_vec(v)?)?),archived:false};
        candidate.resolve(&c,0)?;candidate.characters.insert(id.clone(),c);candidate.selected=Some(id);
    }
    candidate.validate(store)?;*l=candidate;Ok(a.len())
}
