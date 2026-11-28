//! Narrative, media and still scene domains; no timeline required for authoring.
use crate::*;
use crate::characters::{Library,CharacterLink};
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize,Default)]
#[serde(rename_all="camelCase")]
pub struct Sheet{pub character_id:String,pub character_name:String,pub personality:String,pub backstory:String,pub fyn_relationship:String,pub speaking_style:String,pub relationships:Vec<Relationship>,pub additional_rules:String,pub updated_at:String}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Relationship{pub id:String,pub target_character_id:String,pub description:String}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Line{pub id:String,pub character_id:String,pub kind:String,pub expression:String,pub text_portuguese:String,pub text_english:String,pub start_at:Option<f64>,#[serde(default)] pub duration_seconds:Option<f64>}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize,Default)]
#[serde(rename_all="camelCase")]
pub struct Section{pub id:String,pub title:String,pub video_title:String,pub video_id:Option<String>,pub blocks:Vec<Line>,pub description:String,pub timeline:String,pub scene_end_seconds:Option<f64>,pub first_group_reaction_seconds:Option<f64>,pub second_group_reaction_seconds:Option<f64>,pub additional_context:String}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Script{pub id:String,pub title:String,pub video_title:String,pub character_ids:Vec<String>,pub background_asset_id:Option<String>,pub ui_gif_asset_id:Option<String>,pub opening:Option<Section>,pub tiktoks:Vec<Section>,pub source:Option<String>,#[serde(default,skip_serializing_if="Option::is_none")]pub portable_source:Option<String>,#[serde(default,skip_serializing_if="Vec::is_empty")]pub portable_warnings:Vec<String>}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Category{pub id:String,pub name:String,pub color:String}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Video{pub id:String,pub name:String,pub file_name:String,pub size:u64,pub duration_frames:Option<u32>,pub video_number:Option<u32>,pub category_id:Option<String>,pub description:String,pub timeline:String,pub scene_end_seconds:Option<f64>,pub first_group_reaction_seconds:Option<f64>,pub second_group_reaction_seconds:Option<f64>,pub additional_context:String}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct ImageAsset{pub id:String,pub name:String,pub kind:String,pub hash:String}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct Actor{pub id:String,pub link:CharacterLink,pub parts:Vec<Part>,pub x:f64,pub y:f64,pub scale:f64,pub flip:bool,#[serde(default)]pub motion_cycle:Option<u32>,#[serde(default)]pub motion_keys:BTreeMap<String,Vec<Key>>,#[serde(default)]pub face_variants:BTreeMap<String,Vec<Part>>,#[serde(default)]pub source_warnings:Vec<String>,#[serde(default,skip_serializing_if="BTreeMap::is_empty")]pub hair_cycles:BTreeMap<String,Vec<String>>}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct Caption{pub id:String,pub kind:String,pub text:String,pub english:String,pub character_id:Option<String>,pub x:f64,pub y:f64,pub width:f64,pub height:f64}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct SceneDoc{pub id:String,pub title:String,pub background:u32,pub background_asset:Option<String>,pub actors:Vec<Actor>,pub objects:Vec<Part>,pub captions:Vec<Caption>}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct TimedLine{pub character_id:String,pub kind:String,pub portuguese:String,pub english:String,pub expression:String,pub start:u32,pub end:u32}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct TimedVideo{pub video_id:String,pub start:u32,pub end:u32}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct Production{pub version:u32,pub script_id:String,pub scene_id:String,pub duration:u32,pub actors:Vec<CharacterLink>,pub lines:Vec<TimedLine>,pub videos:Vec<TimedVideo>,pub warnings:Vec<String>}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct Workspace{pub version:u32,pub revision:u64,pub next_id:u64,pub scripts:BTreeMap<String,Script>,pub sheets:BTreeMap<String,Sheet>,pub categories:BTreeMap<String,Category>,pub videos:BTreeMap<String,Video>,pub images:BTreeMap<String,ImageAsset>,pub scenes:BTreeMap<String,SceneDoc>}
impl Default for Workspace{fn default()->Self{Self{version:1,revision:0,next_id:1,scripts:BTreeMap::new(),sheets:BTreeMap::new(),categories:BTreeMap::new(),videos:BTreeMap::new(),images:BTreeMap::new(),scenes:BTreeMap::new()}}}
fn name(s:&str)->bool{!s.trim().is_empty()&&s.len()<=320}
fn timeline(s:&str)->bool{matches!(s,"unspecified"|"past"|"present"|"future")}
fn seconds(v:Option<f64>)->bool{v.is_none_or(|x|x.is_finite()&&(0.0..=33333.).contains(&x))}
pub fn frames(s:f64)->Result<u32>{if !seconds(Some(s)){return Err(bad("invalid seconds"));}Ok((s*30.-1e-8).ceil().max(0.)as u32)}
impl Workspace{
    pub fn id(&mut self,prefix:&str)->Result<String>{if !valid_id(prefix){return Err(bad("ID prefix"));}let id=format!("{prefix}-{}",self.next_id);self.next_id=self.next_id.checked_add(1).ok_or_else(||bad("ID overflow"))?;Ok(id)}
    pub fn create_script(&mut self,title:String,cast:Vec<String>)->Result<String>{let id=self.id("script")?;self.scripts.insert(id.clone(),Script{id:id.clone(),title,video_title:String::new(),character_ids:cast,background_asset_id:None,ui_gif_asset_id:None,opening:None,tiktoks:vec![],source:None,portable_source:None,portable_warnings:vec![]});Ok(id)}
    pub fn create_scene(&mut self,title:String)->Result<String>{let id=self.id("scene")?;self.scenes.insert(id.clone(),SceneDoc{id:id.clone(),title,background:0xffcdb5d7,background_asset:None,actors:vec![],objects:vec![],captions:vec![]});Ok(id)}
    pub fn add_actor(&mut self,scene:&str,library:&Library,character:&str)->Result<String>{self.add_actor_impl(scene,library,character,None)}
    pub fn add_actor_baked(&mut self,scene:&str,library:&Library,character:&str,store:&Store)->Result<String>{self.add_actor_impl(scene,library,character,Some(store))}
    fn add_actor_impl(&mut self,scene:&str,library:&Library,character:&str,store:Option<&Store>)->Result<String>{
        let c=library.characters.get(character).filter(|c|!c.archived).ok_or_else(||bad("character unavailable"))?;
        let mut doc=library.resolve(c,0)?;let mut hair_cycles=BTreeMap::new();let mut hair_unavailable=false;
        if let Some(s)=c.hair_settings.as_ref().filter(|s|s.enabled){
            if let Some(store)=store{match crate::hair_motion::bake_cycle(&mut doc,store,s)?{Some(cycles)=>hair_cycles=cycles,None=>{crate::hair_motion::persist(&mut doc,store,s,0)?;hair_unavailable=true;}}}else{hair_unavailable=true;}
        }
        let mut motion_keys:BTreeMap<String,Vec<Key>>=BTreeMap::new();
        if let Some(m)=&c.motion{
            let frames=m.channels.values().flat_map(|ks|ks.iter().map(|k|k.frame)).collect::<BTreeSet<_>>();
            if frames.len()>2000{return Err(bad("actor motion snapshot key budget"));}
            for f in frames{let sample=library.resolve(c,f)?;for part in sample.parts{if m.channels.get(&part.id).is_some_and(|ks|ks.iter().any(|k|k.frame==f)){let mut k=part.keys[0].clone();k.frame=f;motion_keys.entry(part.id).or_default().push(k);}}}
        }
        let mut face_variants=BTreeMap::new();
        for (mode,preset) in &c.face_presets{
            let mut v=c.clone();v.face_mode=Some(mode.clone());
            let parts=library.resolve(&v,0)?.parts.into_iter().filter(|p|crate::characters::is_face_part(&p.id)).collect::<Vec<_>>();
            for part in &parts{if !doc.parts.iter().any(|p|p.id==part.id){let mut hidden=part.clone();hidden.opacity=0;doc.parts.push(hidden);}}
            face_variants.insert(mode.clone(),parts.clone());face_variants.insert(preset.clone(),parts);
        }
        let mut source_warnings=doc.unsupported.clone();
        if hair_unavailable{source_warnings.push("Hair motion snapshot is static; temporal hair bake unavailable or exceeds atlas budget".into());}
        let id=self.id("actor")?;
        let s=self.scenes.get_mut(scene).ok_or_else(||bad("scene missing"))?;
        s.actors.push(Actor{id:id.clone(),link:CharacterLink{character_id:c.id.clone(),character_revision:c.revision,model_revision:c.model.clone()},parts:doc.parts,x:0.,y:0.,scale:1.,flip:false,motion_cycle:c.motion.as_ref().map(|m|m.frames),motion_keys,face_variants,source_warnings,hair_cycles});Ok(id)
    }
    pub fn remove_category(&mut self,id:&str){self.categories.remove(id);for v in self.videos.values_mut(){if v.category_id.as_deref()==Some(id){v.category_id=None;}}}
    pub fn remove_video(&mut self,id:&str)->Result<()>{
        if self.scripts.values().flat_map(|s|s.opening.iter().chain(&s.tiktoks)).any(|s|s.video_id.as_deref()==Some(id)){return Err(bad("video referenced by script"));}
        self.videos.remove(id);Ok(())
    }
    pub fn validate(&self,store:&Store,library:&Library)->Result<()>{
        if self.version!=1||self.next_id==0||self.scripts.len()>10000||self.scenes.len()>10000||self.videos.len()>10000||self.images.len()>10000{return Err(bad("workspace limits"));}
        for(id,c)in &self.categories{if id!=&c.id||!valid_id(id)||!name(&c.name){return Err(bad("category"));}}
        let mut numbers=BTreeSet::new();
        for(id,v)in &self.videos{
            if id!=&v.id||!valid_id(id)||!name(&v.name)||v.file_name!=format!("{}.{}",id,v.file_name.rsplit('.').next().unwrap_or(""))||!matches!(v.file_name.rsplit('.').next().unwrap_or(""),"mp4"|"webm"|"mov"|"m4v")||v.duration_frames.is_some_and(|f|f==0||f>MAX_FRAMES)||v.video_number.is_some_and(|n|n==0||n>500||!numbers.insert(n))||v.category_id.as_ref().is_some_and(|c|!self.categories.contains_key(c))||!timeline(&v.timeline)||![v.scene_end_seconds,v.first_group_reaction_seconds,v.second_group_reaction_seconds].into_iter().all(seconds){return Err(bad("video metadata"));}
            let md=fs::metadata(store.root.join("videos").join(&v.file_name))?;if !md.is_file()||md.len()!=v.size{return Err(bad("video unavailable/size mismatch"));}
        }
        for(id,a)in &self.images{if id!=&a.id||!valid_id(id)||!name(&a.name)||!matches!(a.kind.as_str(),"background"|"object"|"gif"){return Err(bad("image metadata"));}store.asset(&a.hash)?;}
        for(id,s)in &self.sheets{if id!=&s.character_id||!library.characters.contains_key(id)||s.relationships.iter().any(|r|!valid_id(&r.id)||!library.characters.contains_key(&r.target_character_id)||r.target_character_id==*id){return Err(bad("sheet references"));}}
        for(id,s)in &self.scripts{
            let cast=s.character_ids.iter().collect::<BTreeSet<_>>();
            if id!=&s.id||!valid_id(id)||!name(&s.title)||cast.len()!=s.character_ids.len()||cast.len()>24||cast.iter().any(|id|!library.characters.contains_key(*id))||s.tiktoks.len()>500{return Err(bad("script metadata/cast"));}
            if let Some(h)=&s.source{store.asset(h)?;}if let Some(h)=&s.portable_source{store.asset(h)?;}if s.portable_warnings.len()>100||s.portable_warnings.iter().any(|w|w.len()>500){return Err(bad("portable warnings"));}for id in s.background_asset_id.iter().chain(s.ui_gif_asset_id.iter()){if !self.images.contains_key(id){return Err(bad("script asset"));}}
            let mut section_ids=BTreeSet::new();let mut line_ids=BTreeSet::new();
            for sec in s.opening.iter().chain(&s.tiktoks){
                if !valid_id(&sec.id)||!section_ids.insert(&sec.id)||!timeline(&sec.timeline)||sec.video_id.as_ref().is_some_and(|id|!self.videos.contains_key(id))||sec.blocks.len()>10000||![sec.scene_end_seconds,sec.first_group_reaction_seconds,sec.second_group_reaction_seconds].into_iter().all(seconds){return Err(bad("script section"));}
                for line in &sec.blocks{if !valid_id(&line.id)||!line_ids.insert(&line.id)||!cast.contains(&line.character_id)||!matches!(line.kind.as_str(),"fala"|"pensamento")||line.text_portuguese.len()>10000||line.text_english.len()>10000||!seconds(line.start_at)||line.duration_seconds.is_some_and(|s|!s.is_finite()||s<=0.||s>120.){return Err(bad("script line"));}}
            }
        }
        for(id,s)in &self.scenes{
            if id!=&s.id||!valid_id(id)||!name(&s.title)||s.actors.len()>24||s.captions.len()>1000||s.background_asset.as_ref().is_some_and(|id|!self.images.contains_key(id)){return Err(bad("scene metadata"));}
            for a in &s.actors{if !library.characters.contains_key(&a.link.character_id)||!library.models.contains_key(&a.link.model_revision)||a.face_variants.len()>12||a.motion_keys.len()>128{return Err(bad("actor source"));}
                if a.hair_cycles.len()>5{return Err(bad("actor hair cycle limit"));}
                for(id,frames)in &a.hair_cycles{
                    let part=a.parts.iter().find(|p|p.id==*id).ok_or_else(||bad("hair cycle part"))?;
                    if frames.len()!=crate::hair_motion::CYCLE_FRAMES as usize||frames.first()!=Some(&part.asset)||part.mask.is_some(){return Err(bad("hair cycle shape"));}
                    for h in frames.iter().collect::<BTreeSet<_>>(){store.asset(h)?;}
                }
                for parts in a.face_variants.values(){if parts.len()>32{return Err(bad("face variant limit"));}for p in parts{if !crate::characters::is_face_part(&p.id)||!a.parts.iter().any(|b|b.id==p.id){return Err(bad("face variant target"));}store.asset(&p.asset)?;if let Some(h)=&p.mask{store.asset(h)?;}}}
                for (id,keys) in &a.motion_keys{if !a.parts.iter().any(|p|p.id==*id)||keys.is_empty()||keys[0].frame!=0||keys.len()>2000||a.motion_cycle.is_none_or(|c|c==0||c>MAX_FRAMES||keys.last().unwrap().frame>=c)||keys.windows(2).any(|w|w[0].frame>=w[1].frame){return Err(bad("actor motion snapshot"));}}
            }
            for c in &s.captions{if !valid_id(&c.id)||!matches!(c.kind.as_str(),"narrador"|"fala"|"pensamento")||c.text.len()>10000||c.english.len()>10000||c.character_id.as_ref().is_some_and(|id|!library.characters.contains_key(id))||[c.x,c.y,c.width,c.height].iter().any(|x|!x.is_finite()||x.abs()>8192.)||c.width<=0.||c.height<=0.{return Err(bad("caption"));}}
            let doc=s.document(self,1)?;for p in &doc.parts{store.asset(&p.asset)?;if let Some(h)=&p.mask{store.asset(h)?;}}
        }Ok(())
    }
    pub fn import_image(&mut self,store:&Store,path:&Path,kind:String)->Result<String>{
        if !matches!(kind.as_str(),"background"|"object"|"gif"){return Err(bad("image kind"));}let b=read_bounded(path,MAX_ASSET)?;decode(&b)?;
        let id=self.id("image")?;self.images.insert(id.clone(),ImageAsset{id:id.clone(),name:path.file_name().and_then(|n|n.to_str()).unwrap_or("Imagem").into(),kind,hash:store.put(&b)?});Ok(id)
    }
    pub fn import_video(&mut self,store:&Store,path:&Path)->Result<String>{
        let ext=path.extension().and_then(|e|e.to_str()).unwrap_or("").to_ascii_lowercase();if !matches!(ext.as_str(),"mp4"|"webm"|"mov"|"m4v"){return Err(bad("video extension"));}
        let mut src=File::open(path)?;let md=src.metadata()?;if !md.is_file()||md.len()==0||md.len()>16*1024*1024*1024{return Err(bad("video size"));}
        let dir=store.root.join("videos");fs::create_dir_all(&dir)?;let (id,file_name,dst)=loop{let id=self.id("video")?;let name=format!("{id}.{ext}");let dst=dir.join(&name);if !dst.exists(){break(id,name,dst);}};
        let mut f=OpenOptions::new().create_new(true).write(true).open(&dst)?;let result=(||->Result<u64>{let n=io::copy(&mut (&mut src).take(md.len()+1),&mut f)?;if n!=md.len(){return Err(bad("video changed while copying"));}f.sync_all()?;Ok(n)})();drop(f);
        let size=match result{Ok(n)=>n,Err(e)=>{let _=fs::remove_file(dst);return Err(e)}};
        self.videos.insert(id.clone(),Video{id:id.clone(),name:path.file_stem().and_then(|s|s.to_str()).unwrap_or("Vídeo").into(),file_name,size,duration_frames:None,video_number:None,category_id:None,description:String::new(),timeline:"unspecified".into(),scene_end_seconds:None,first_group_reaction_seconds:None,second_group_reaction_seconds:None,additional_context:String::new()});Ok(id)
    }
}
impl SceneDoc{
    pub fn document(&self,w:&Workspace,duration:u32)->Result<Document>{
        let mut parts=vec![];let mut tracks=vec![];
        if let Some(id)=&self.background_asset{let a=w.images.get(id).ok_or_else(||bad("background"))?;parts.push(Part{id:"background".into(),name:"Fundo".into(),parent:None,track:"background".into(),layer:-1000,start:0,end:duration,rect:[0.,0.,1920.,1080.],asset:a.hash.clone(),mask:None,opacity:255,keys:vec![Key{frame:0,x:0.,y:0.,rotation:0.,sx:1.,sy:1.}]});}
        let mut actor_ids=BTreeSet::new();
        for(i,a)in self.actors.iter().enumerate(){
            if !valid_id(&a.id)||!actor_ids.insert(&a.id)||!a.x.is_finite()||!a.y.is_finite()||!a.scale.is_finite()||!(0.1..=3.).contains(&a.scale){return Err(bad("actor transform"));}
            for p in &a.parts{let mut p=p.clone();
                if duration>1{if let Some(keys)=a.motion_keys.get(&p.id){let cycle=a.motion_cycle.filter(|c|*c>0&&*c<=MAX_FRAMES).ok_or_else(||bad("motion cycle"))?;
                    if duration>10000||keys.is_empty()||keys[0].frame!=0||keys.last().unwrap().frame>=cycle||keys.windows(2).any(|w|w[0].frame>=w[1].frame){return Err(bad("motion key/cycle budget"));}
                    let mut motion=p.clone();motion.start=0;motion.end=cycle;motion.keys=keys.clone();
                    p.keys=(0..duration).map(|f|{let mut k=crate::scene::sample(&motion,f%cycle);k.frame=f;k}).collect();
                }}
                p.id=format!("{}-{}",a.id,p.id);p.track=p.id.clone();p.layer=p.layer.clamp(-100,100)+i as i32*201;
                if let Some(parent)=&p.parent{p.parent=Some(format!("{}-{parent}",a.id));}else{for k in &mut p.keys{let flip=if a.flip{-1.}else{1.};k.x=960.+a.x+(k.x-960.)*a.scale*flip;k.y=540.+a.y+(k.y-540.)*a.scale;k.sx*=a.scale*flip;k.sy*=a.scale;if a.flip{k.rotation=-k.rotation;}}}
                p.start=0;p.end=duration;if p.keys.is_empty(){return Err(bad("actor transform"));}p.keys[0].frame=0;parts.push(p);
            }
        }
        for p in &self.objects{let mut p=p.clone();p.start=0;p.end=duration;p.keys.truncate(1);if p.keys.is_empty(){return Err(bad("object transform"));}p.keys[0].frame=0;parts.push(p);}
        for p in &parts{tracks.push(Track{id:p.track.clone(),name:p.name.clone(),hidden:false,locked:false,muted:false});}
        let mut unsupported=self.actors.iter().flat_map(|a|a.source_warnings.clone()).collect::<Vec<_>>();if !self.captions.is_empty(){unsupported.push("Text overlays retained separately; raster export not yet integrated".into());}
        let d=Document{version:1,id:self.id.clone(),title:self.title.clone(),revision:0,duration,background:self.background,tracks,parts,legacy_source:None,legacy_assets:BTreeMap::new(),unsupported};d.validate()?;Ok(d)
    }
}
pub fn plan(w:&Workspace,script:&str,scene:&str)->Result<Production>{
    let s=w.scripts.get(script).ok_or_else(||bad("script"))?;
    if !s.portable_warnings.is_empty(){return Err(bad(&format!("Portable source not fully converted: {}",s.portable_warnings.join("; "))));}
    let sc=w.scenes.get(scene).ok_or_else(||bad("scene"))?;
    let cast=sc.actors.iter().map(|a|a.link.character_id.as_str()).collect::<BTreeSet<_>>();if s.character_ids.iter().any(|id|!cast.contains(id.as_str())){return Err(bad("scene missing script cast"));}
    let mut p=Production{version:1,script_id:script.into(),scene_id:scene.into(),duration:1,actors:sc.actors.iter().map(|a|a.link.clone()).collect(),lines:vec![],videos:vec![],warnings:vec!["Timing subset: explicit starts or sequential 3-second lines; video/audio/text playback not integrated".into()]};let mut cursor=0u32;
    for sec in s.opening.iter().chain(&s.tiktoks){
        let base=cursor;let mut end=base;
        if let Some(id)=&sec.video_id{let v=w.videos.get(id).ok_or_else(||bad("video missing"))?;let n=v.duration_frames.ok_or_else(||bad("video duration not confirmed"))?;let stop=base.checked_add(n).ok_or_else(||bad("duration"))?;p.videos.push(TimedVideo{video_id:id.clone(),start:base,end:stop});end=end.max(stop);}
        let mut next=base;
        for l in &sec.blocks{let start=if let Some(t)=l.start_at{base.checked_add(frames(t)?).ok_or_else(||bad("time"))?}else{next};let length=frames(l.duration_seconds.unwrap_or(3.))?.max(1);let stop=start.checked_add(length).ok_or_else(||bad("time"))?;next=stop;end=end.max(stop);p.lines.push(TimedLine{character_id:l.character_id.clone(),kind:l.kind.clone(),portuguese:l.text_portuguese.clone(),english:l.text_english.clone(),expression:l.expression.clone(),start,end:stop});}
        if let Some(t)=sec.scene_end_seconds{end=end.max(base.checked_add(frames(t)?).ok_or_else(||bad("time"))?);}cursor=end;if cursor>MAX_FRAMES{return Err(bad("production duration"));}
    }p.duration=cursor.max(1);Ok(p)
}
pub struct WorkspaceStore{pub assets:Store,dir:PathBuf}
impl WorkspaceStore{
    pub fn open(root:PathBuf)->Result<Self>{let assets=Store::new(root)?;let dir=assets.root.join("workspace-generations");fs::create_dir_all(&dir)?;Ok(Self{assets,dir})}
    fn files(&self)->Result<Vec<PathBuf>>{let mut v=fs::read_dir(&self.dir)?.filter_map(|e|e.ok()).map(|e|e.path()).filter(|p|p.file_name().and_then(|s|s.to_str()).is_some_and(|n|n.len()==90&&n.ends_with(".json")&&n.get(..20).and_then(|s|s.parse::<u64>().ok()).is_some()&&n.get(20..21)==Some("-")&&n.get(21..85).is_some_and(valid_hash))).collect::<Vec<_>>();v.sort();v.reverse();Ok(v)}
    pub fn load(&self,l:&Library)->Result<(Workspace,Option<String>,usize)>{let v=self.files()?;let head=v.first().and_then(|p|p.file_name()).map(|s|s.to_string_lossy().into_owned());if v.is_empty(){return Ok((Workspace::default(),None,0));}for(i,p)in v.iter().enumerate(){let r=(||->Result<Workspace>{let b=read_bounded(p,MAX_JSON)?;let w:Workspace=serde_json::from_slice(&b)?;if p.file_name().and_then(|s|s.to_str())!=Some(format!("{:020}-{}.json",w.revision,hash(&b)).as_str()){return Err(bad("workspace hash"));}w.validate(&self.assets,l)?;Ok(w)})();if let Ok(w)=r{return Ok((w,head,i));}}Err(bad("no valid workspace generation"))}
    pub fn save(&self,w:&mut Workspace,l:&Library,expected:Option<&str>)->Result<String>{
        let lock=self.dir.join(".publish.lock");let f=OpenOptions::new().write(true).create_new(true).open(&lock).map_err(|_|bad("workspace locked"))?;struct Guard(PathBuf);impl Drop for Guard{fn drop(&mut self){let _=fs::remove_file(&self.0);}}drop(f);let _guard=Guard(lock);
        let head=self.files()?.first().and_then(|p|p.file_name()).map(|n|n.to_string_lossy().into_owned());if head.as_deref()!=expected{return Err(bad("workspace changed; reopen"));}
        w.validate(&self.assets,l)?;let mut next=w.clone();next.revision=head.as_deref().and_then(|n|n.get(..20)).and_then(|n|n.parse::<u64>().ok()).unwrap_or(w.revision).max(w.revision).checked_add(1).ok_or_else(||bad("revision"))?;
        let b=serde_json::to_vec(&next)?;if b.len()as u64>MAX_JSON{return Err(bad("workspace size"));}let n=format!("{:020}-{}.json",next.revision,hash(&b));self.assets.publish(&self.dir,&n,&b)?;*w=next;Ok(n)
    }
}

/// Import narrative fields from the pinned portable React format, preserve original bytes
/// and explicitly block production for unconverted visual/temporal fields.
pub fn import_react(w:&mut Workspace,store:&Store,l:&Library,path:&Path)->Result<String>{
    let raw=read_bounded(path,MAX_ASSET)?;let v:Value=serde_json::from_slice(&raw)?;
    if v["format"]!="NYMI_EDITOR_V6_REACT_V1"{return Err(bad("portable format"));}
    let obj=v.as_object().ok_or_else(||bad("portable object"))?;
    let mut warnings=BTreeSet::new();
    let videos=v["videos"].as_array().ok_or_else(||bad("portable videos array"))?;
    if !videos.is_empty(){warnings.insert("Vídeos e layout/cards ainda não convertidos".to_string());}
    for (key,message) in [("intro","Intro ainda não convertida"),("beats","Eventos de pose/expressão/gaze ainda não convertidos")]{
        if let Some(value)=v.get(key){let items=value.as_array().ok_or_else(||bad("portable optional array"))?;if !items.is_empty(){warnings.insert(message.into());}}
    }
    for key in ["seed","backgroundColor","backgroundLibraryId","autoPoseEverySeconds","autoListenerGaze"]{
        if obj.contains_key(key){warnings.insert(format!("{key}: configuração visual/temporal preservada, não convertida"));}
    }
    if obj.keys().any(|k|!matches!(k.as_str(),"format"|"title"|"seed"|"backgroundColor"|"backgroundLibraryId"|"intro"|"autoPoseEverySeconds"|"autoListenerGaze"|"cast"|"videos"|"lines"|"beats"|"durationSeconds")){warnings.insert("Campos portáteis adicionais não convertidos".into());}
    let resolve=|s:&str|->Result<String>{if l.characters.get(s).is_some_and(|c|!c.archived){return Ok(s.into());}
        let ids=l.characters.values().filter(|c|!c.archived&&c.name.to_lowercase()==s.trim().to_lowercase()).map(|c|c.id.clone()).collect::<Vec<_>>();if ids.len()!=1{return Err(bad("character missing or ambiguous"));}Ok(ids[0].clone())};
    let title=v["title"].as_str().filter(|s|name(s)&&s.len()<=100).ok_or_else(||bad("title"))?.to_owned();
    let mut cast=vec![];
    for a in v["cast"].as_array().ok_or_else(||bad("cast"))?{
        cast.push(resolve(a["character"].as_str().ok_or_else(||bad("character"))?)?);
        let obj=a.as_object().ok_or_else(||bad("cast object"))?;
        for key in ["x","y"]{let n=a[key].as_f64().filter(|n|n.is_finite()&&n.abs()<=200.).ok_or_else(||bad("cast coordinates"))?;if n!=0.{warnings.insert("Posicionamento do elenco ainda não convertido".into());}}
        if obj.keys().any(|k|!matches!(k.as_str(),"character"|"x"|"y")){warnings.insert("Escala, pose, expressão ou outros ajustes do elenco preservados, não convertidos".into());}
    }
    if cast.is_empty()||cast.len()>24||cast.iter().collect::<BTreeSet<_>>().len()!=cast.len(){return Err(bad("cast size/duplicates"));}
    let mut candidate=w.clone();let id=candidate.create_script(title,cast.clone())?;let section_id=candidate.id("section")?;
    let mut sec=Section{id:section_id,title:"Abertura".into(),timeline:"unspecified".into(),..Default::default()};
    if let Some(value)=v.get("durationSeconds"){sec.scene_end_seconds=Some(value.as_f64().filter(|n|*n>0.&&seconds(Some(*n))).ok_or_else(||bad("portable duration"))?);}
    for a in v["lines"].as_array().ok_or_else(||bad("lines"))?{
        if a.as_object().ok_or_else(||bad("line object"))?.keys().any(|k|!matches!(k.as_str(),"character"|"kind"|"text"|"englishText"|"startSeconds"|"durationSeconds")){warnings.insert("Layout ou outros atributos de fala preservados, não convertidos".into());}
        let character=resolve(a["character"].as_str().ok_or_else(||bad("line character"))?)?;if !cast.contains(&character){return Err(bad("line outside cast"));}
        let kind=match a["kind"].as_str(){Some("speech")=>"fala",Some("thought")=>"pensamento",_=>return Err(bad("line kind"))};
        let start=a["startSeconds"].as_f64().filter(|t|seconds(Some(*t))).ok_or_else(||bad("start seconds"))?;
        // Script authoring stores no duration field in legacy ReactionBlock. Raw JSON preserved.
        let dur=a["durationSeconds"].as_f64().filter(|x|*x>0.&&*x<=120.).ok_or_else(||bad("duration seconds"))?;
        if frames(start)?.checked_add(frames(dur)?.max(1)).is_none_or(|f|f>MAX_FRAMES){return Err(bad("line range"));}
        sec.blocks.push(Line{id:candidate.id("line")?,character_id:character,kind:kind.into(),expression:String::new(),text_portuguese:a["text"].as_str().filter(|s|!s.is_empty()&&s.len()<=10000).ok_or_else(||bad("line text"))?.into(),text_english:a["englishText"].as_str().unwrap_or("").into(),start_at:Some(start),duration_seconds:Some(dur)});
    }
    let s=candidate.scripts.get_mut(&id).unwrap();s.opening=Some(sec);let h=store.put(&raw)?;s.source=Some(h.clone());s.portable_source=Some(h);s.portable_warnings=warnings.into_iter().collect();candidate.validate(store,l)?;*w=candidate;Ok(id)
}
pub fn import_native_script(w:&mut Workspace,store:&Store,l:&Library,path:&Path)->Result<String>{let bytes=read_bounded(path,MAX_ASSET)?;let mut s:Script=serde_json::from_slice(&bytes)?;let mut candidate=w.clone();let id=candidate.id("script")?;s.id=id.clone();s.source=Some(store.put(&bytes)?);candidate.scripts.insert(id.clone(),s);candidate.validate(store,l)?;*w=candidate;Ok(id)}
/// Exact source export, not a serialization of edits in the new authoring domain.
pub fn export_portable_original(w:&Workspace,store:&Store,id:&str)->Result<Vec<u8>>{
    let s=w.scripts.get(id).ok_or_else(||bad("script"))?;
    let h=s.portable_source.as_ref().ok_or_else(||bad("no original portable source"))?;
    store.asset(h)
}
pub fn export_script(w:&Workspace,id:&str)->Result<Vec<u8>>{let s=w.scripts.get(id).ok_or_else(||bad("script"))?;Ok(serde_json::to_vec_pretty(s)?)}
pub fn add_object(w:&mut Workspace,scene:&str,asset:&str)->Result<()>{
    let a=w.images.get(asset).filter(|a|a.kind=="object").cloned().ok_or_else(||bad("object asset"))?;let id=w.id("object")?;
    let s=w.scenes.get_mut(scene).ok_or_else(||bad("scene"))?;
    s.objects.push(Part{id:id.clone(),name:a.name,parent:None,track:id,layer:5000,start:0,end:1,rect:[-100.,-100.,200.,200.],asset:a.hash,mask:None,opacity:255,keys:vec![Key{frame:0,x:960.,y:540.,rotation:0.,sx:1.,sy:1.}]});Ok(())
}
/// Immutable independent project; text and video plan retained, not silently declared rendered.
pub fn materialize(w:&Workspace,p:&Production,source:&Store,target:&Store)->Result<Document>{
    let script=w.scripts.get(&p.script_id).ok_or_else(||bad("script"))?;
    if !script.portable_warnings.is_empty(){return Err(bad("portable source has unconverted capabilities"));}
    let sc=w.scenes.get(&p.scene_id).ok_or_else(||bad("scene"))?;let mut d=sc.document(w,p.duration)?;
    let mut av=crate::audiovisual::studio_plan(&sc.captions,p.duration)?;
    for l in &p.lines{av.captions.push(crate::audiovisual::Caption{start:l.start,end:l.end,kind:l.kind.clone(),pt:l.portuguese.clone(),en:l.english.clone(),rect:[360,790,1200,220]});}
    for v in &p.videos{let entry=w.videos.get(&v.video_id).ok_or_else(||bad("video missing"))?;let file=source.root.join("videos").join(&entry.file_name);av.clips.push(crate::audiovisual::copy_media(&file,target,v.start,v.end,0,[560,90,800,450],true)?);}
    for (actor_index,a) in sc.actors.iter().enumerate(){
        for(id,frames)in &a.hair_cycles{
            for h in frames.iter().collect::<BTreeSet<_>>(){target.put(&source.asset(h)?)?;}
            av.asset_cycles.push(crate::audiovisual::AssetCycle{part_id:format!("{}-{id}",a.id),frames:frames.clone()});
        }
        for l in p.lines.iter().filter(|l|l.character_id==a.link.character_id){
            let mode=if l.expression.is_empty()&&l.kind=="fala"&&a.face_variants.contains_key("talk"){"talk"}else if l.expression.is_empty(){"idle"}else{l.expression.as_str()};
            let Some(parts)=a.face_variants.get(mode)else{if mode!="idle"{d.unsupported.push(format!("Unresolved expression {mode} for {}",a.link.character_id));}continue;};
            for base in a.parts.iter().filter(|p|crate::characters::is_face_part(&p.id)){
                let mut v=parts.iter().find(|p|p.id==base.id).cloned().unwrap_or_else(||{let mut p=base.clone();p.opacity=0;p});
                v.id=format!("{}-{}",a.id,v.id);v.track=v.id.clone();v.parent=v.parent.map(|parent|format!("{}-{parent}",a.id));v.layer=v.layer.clamp(-100,100)+actor_index as i32*201;
                target.put(&source.asset(&v.asset)?)?;if let Some(h)=&v.mask{target.put(&source.asset(h)?)?;}
                let cycle=if mode=="talk"&&l.kind=="fala"&&base.id=="equipment-mouth"{Some(30)}else{None};
                av.face_cues.push(crate::audiovisual::FaceCue{start:l.start,end:l.end,replacement:v,blink:false,mouth_cycle_frames:cycle});
            }
        }
    }
    // The native still-scene cast is present throughout the composition. Select one
    // eligible eye preset at onset, using the pinned seeded schedule and sorted IDs.
    let mut eligible=sc.actors.iter().enumerate().filter(|(_,a)|a.face_variants.get("blink").is_some_and(|v|v.iter().any(|p|crate::audiovisual::eye_part(&p.id)))).collect::<Vec<_>>();
    eligible.sort_by(|a,b|a.1.id.cmp(&b.1.id));
    if !eligible.is_empty(){for(start,end,roll)in crate::audiovisual::blink_events(&d.id,p.duration){
        let (actor_index,a)=eligible[(roll*eligible.len()as f64).floor()as usize];
        let blink=&a.face_variants["blink"];
        for base in a.parts.iter().filter(|p|crate::audiovisual::eye_part(&p.id)){
            let mut v=blink.iter().find(|p|p.id==base.id).cloned().unwrap_or_else(||{let mut p=base.clone();p.opacity=0;p});
            v.id=format!("{}-{}",a.id,v.id);v.track=v.id.clone();v.parent=v.parent.map(|parent|format!("{}-{parent}",a.id));v.layer=v.layer.clamp(-100,100)+actor_index as i32*201;
            target.put(&source.asset(&v.asset)?)?;if let Some(h)=&v.mask{target.put(&source.asset(h)?)?;}
            if av.face_cues.len()>=20000{return Err(bad("face cue budget"));}
            av.face_cues.push(crate::audiovisual::FaceCue{start,end,replacement:v,blink:true,mouth_cycle_frames:None});
        }
    }}
    av.attach(&mut d,target)?;d.unsupported.retain(|x|x!="Text overlays retained separately; raster export not yet integrated");
    for part in &d.parts{target.put(&source.asset(&part.asset)?)?;if let Some(h)=&part.mask{target.put(&source.asset(h)?)?;}}
    let raw=serde_json::to_vec_pretty(p)?;let h=target.put(&raw)?;d.legacy_source=Some(h);d.validate()?;target.save(&d)?;Ok(d)
}
