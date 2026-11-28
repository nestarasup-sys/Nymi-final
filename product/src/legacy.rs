//! Read-only subset of the pinned EditorV6 schema. Original bytes are archived by hash.
//! Unsupported states are reported, never silently asserted as complete.
use crate::*;
use base64::Engine;
fn arr<'a>(v:&'a Value,k:&str)->Result<&'a Vec<Value>>{v[k].as_array().ok_or_else(||bad("missing array"))}
fn strv<'a>(v:&'a Value,k:&str)->Result<&'a str>{v[k].as_str().ok_or_else(||bad("missing string"))}
fn num(v:&Value,k:&str)->Result<f64>{v[k].as_f64().filter(|x|x.is_finite()).ok_or_else(||bad("invalid geometry"))}
fn color(s:&str)->Result<u32>{if s.len()!=7||!s.starts_with('#'){return Err(bad("background color"));}let rgb=u32::from_str_radix(&s[1..],16)?;Ok(0xff000000|((rgb&255)<<16)|(rgb&0xff00)|(rgb>>16))}
fn is_uuid(s:&str)->bool{s.len()==36&&s.bytes().enumerate().all(|(i,b)|if [8,13,18,23].contains(&i){b==b'-'}else{b.is_ascii_hexdigit()})}
fn local_asset(manifest:&Path,id:&str,category:&str,mime:&str)->Result<Vec<u8>>{
    if !is_uuid(id){return Err(bad("invalid legacy asset UUID"));}
    let dir=match category{"background"=>"backgrounds","object"=>"objects","character"=>"characters",_=>return Err(bad("legacy asset category"))};
    let ext=match mime{"image/png"=>"png","image/jpeg"=>"jpg","image/webp"=>"webp",_=>return Err(bad("legacy asset format"))};
    let root=manifest.parent().ok_or_else(||bad("manifest parent"))?;
    let p=root.join("assets").join(dir).join(format!("{id}.{ext}"));
    let canonical=p.canonicalize()?;let root=root.canonicalize()?;
    if !canonical.starts_with(&root){return Err(bad("asset escapes source directory"));}
    read_bounded(&canonical,MAX_ASSET)
}
pub fn import(path:&Path,store:&Store)->Result<Document>{
    let raw=read_bounded(path,MAX_ASSET)?;
    let v:Value=serde_json::from_slice(&raw)?;
    if v["schemaVersion"]!=1||v["timeline"]["fps"]!=30{return Err(bad("expected Editor V6 schemaVersion 1 / 30 fps"));}
    let duration=u32::try_from(v["timeline"]["durationFrames"].as_u64().ok_or_else(||bad("duration"))?)?;
    if !(1..=MAX_FRAMES).contains(&duration){return Err(bad("duration limit"));}
    let mut unsupported=BTreeSet::new();let mut assets=BTreeMap::new();
    if arr(&v,"assets")?.len()>5000||arr(&v,"elements")?.len()>1000{return Err(bad("legacy limits"));}
    for a in arr(&v,"assets")?{
        let id=strv(a,"id")?;if assets.contains_key(id){return Err(bad("duplicate asset ID"));}
        let url=a["dataUrl"].as_str().unwrap_or("");let mime=strv(a,"mimeType")?;
        let prefix=format!("data:{mime};base64,");
        let value=if ["image/png","image/jpeg","image/webp"].contains(&mime)&&url.starts_with(&prefix){
            let b=base64::engine::general_purpose::STANDARD.decode(&url[prefix.len()..])?;
            if b.len() as u64>MAX_ASSET{return Err(bad("asset limit"));}
            let r=decode(&b)?;Some((store.put(&b)?,r.w,r.h))
        }else if url.is_empty()&&a["libraryAssetId"].is_null(){
            match local_asset(path,id,strv(a,"category")?,mime){Ok(b)=>{let r=decode(&b)?;Some((store.put(&b)?,r.w,r.h))},Err(_)=>{unsupported.insert("Asset local ausente ou inválido; origem preservada".into());None}}
        }else{unsupported.insert("Referência externa de asset não resolvida".into());None};
        assets.insert(id.to_owned(),value);
    }
    let legacy_assets=assets.iter().filter_map(|(id,v)|v.as_ref().map(|(h,_,_)|(id.clone(),h.clone()))).collect();
    let mut tracks=vec![Track{id:"static".into(),name:"Elementos estáticos".into(),hidden:false,locked:false,muted:false}];
    let mut parts=vec![];let mut managed=BTreeSet::new();let tl=&v["timeline"];
    let mut clips:BTreeMap<String,Vec<(&Value,&Value)>>=BTreeMap::new();
    if let Some(ids)=tl["knownElementIds"].as_array(){for id in ids{if let Some(id)=id.as_str(){managed.insert(id.to_owned());}}}
    for t in arr(tl,"tracks")?{
        let id=strv(t,"id")?;tracks.push(Track{id:id.into(),name:strv(t,"name")?.into(),hidden:t["hidden"].as_bool().unwrap_or(false),locked:t["locked"].as_bool().unwrap_or(false),muted:t["muted"].as_bool().unwrap_or(false)});
        for b in arr(t,"blocks")?{
            if let Some(id)=b["elementId"].as_str(){managed.insert(id.into());clips.entry(id.into()).or_default().push((t,b));}
            if b["background"].is_object()||b["mediaId"].is_string()||b["intro"].is_object()||b["videoCard"].is_object()||!matches!(t["kind"].as_str(),Some("object"|"character")){
                unsupported.insert(format!("Blocos temporais do tipo {} ou propriedades associadas preservados, ainda não avaliados",strv(t,"kind")?));
            }
            if b["incomingMotion"].is_object()||t["kind"]=="character"{unsupported.insert("Transições e estados faciais dinâmicos não avaliados; snapshots somente".into());}
        }
    }
    if v["media"].as_array().is_some_and(|a|!a.is_empty())||v["exportAudio"].as_array().is_some_and(|a|!a.is_empty()){unsupported.insert("Vídeo/áudio preservados no original; sem reprodução nesta Alpha".into());}
    for base in arr(&v,"elements")?{
        let id=strv(base,"id")?;
        let mut segments:Vec<(u32,u32,&str,&Value)>=Vec::new();
        if let Some(entries)=clips.get_mut(id){
            // Reproduce static resolver: latest eligible interval, character states persist.
            entries.sort_by(|a,b|(a.1["startFrame"].as_u64(),a.1["id"].as_str()).cmp(&(b.1["startFrame"].as_u64(),b.1["id"].as_str())));
            let character=entries.first().is_some_and(|(t,_)|t["kind"]=="character");
            if entries.iter().any(|(t,_)|!matches!(t["kind"].as_str(),Some("object"|"character"))||(t["kind"]=="character")!=character){
                unsupported.insert("Elemento em faixas não suportadas ou misturadas".into());continue;
            }
            let mut boundaries=BTreeSet::from([0,duration]);
            for (_,block) in entries.iter(){
                let start=block["startFrame"].as_u64().ok_or_else(||bad("block start"))?;
                let length=block["durationFrames"].as_u64().ok_or_else(||bad("block duration"))?;
                if start>=u64::from(duration)||length==0||start.checked_add(length).is_none_or(|n|n>u64::from(duration)){return Err(bad("block bounds"));}
                boundaries.insert(start as u32);if !character{boundaries.insert((start+length) as u32);}
            }
            let boundaries=boundaries.into_iter().collect::<Vec<_>>();
            for pair in boundaries.windows(2){
                let f=pair[0];let end=pair[1];
                if let Some((t,b))=entries.iter().rev().find(|(_,b)|{
                    let start=b["startFrame"].as_u64().unwrap_or(u64::MAX);let length=b["durationFrames"].as_u64().unwrap_or(0);
                    start<=u64::from(f)&&(character||u64::from(f)<start.saturating_add(length))
                }){
                    let state=if b["state"].is_object(){&b["state"]}else{base};
                    if t["hidden"]==true||t["muted"]==true||state["visible"]==false{continue;}
                    segments.push((f,end,strv(t,"id")?,state));
                }
            }
        }else if !managed.contains(id)&&base["visible"]!=false{segments.push((0,duration,"static",base));}
        for (start,end,track,e) in segments{
            let kind=strv(e,"kind")?;
            if kind!="image"&&kind!="character"{unsupported.insert(format!("Elemento {kind} ainda não renderizado"));continue;}
            let Some((asset,iw,ih))=e["assetId"].as_str().and_then(|id|assets.get(id)).and_then(|x|x.clone())else{unsupported.insert("Elemento sem asset local resolvido".into());continue};
            let mut w=num(e,"width")?*19.2;let mut h=num(e,"height")?*10.8;
            if kind=="character"{let s=e["characterScale"].as_f64().unwrap_or(100.)/100.;w*=s*e["characterWidthScale"].as_f64().unwrap_or(100.)/100.;h*=s*e["characterHeightScale"].as_f64().unwrap_or(100.)/100.;unsupported.insert("Personagem importado como snapshot estático, sem autoria/expressão dinâmica".into());}
            else{let scale=(w/iw as f64).min(h/ih as f64);w=iw as f64*scale;h=ih as f64*scale;}
            let layer=num(e,"zIndex")?;if layer<i32::MIN as f64||layer>i32::MAX as f64||layer.fract()!=0.{return Err(bad("layer range"));}
            if e["positionLocked"]==true{unsupported.insert("Bloqueio individual legado preservado apenas na origem".into());}
            // Original ID prefix preserves tie ordering across different elements.
            let part_id=if start==0&&end==duration&&track=="static"{id.into()}else{format!("{id}-{start:010}")};
            parts.push(Part{id:part_id,name:e["text"].as_str().filter(|s|!s.is_empty()).unwrap_or(kind).chars().take(80).collect(),parent:None,track:track.into(),layer:layer as i32,start,end,rect:[-w/2.,-h/2.,w,h],asset,mask:None,opacity:255,keys:vec![Key{frame:start,x:(50.+num(e,"x")?)*19.2,y:(50.+num(e,"y")?)*10.8,rotation:num(e,"rotation")?,sx:if e["flipX"]==true{-1.}else{1.},sy:1.}]});
        }
    }
    if let Some(id)=v["backgroundAssetId"].as_str(){
        if let Some(Some((asset,_,_)))=assets.get(id){
            let w=num(&v,"backgroundWidth")?*19.2;let h=num(&v,"backgroundHeight")?*10.8;
            parts.push(Part{id:"legacy-background".into(),name:"Fundo".into(),parent:None,track:"static".into(),layer:i32::MIN,start:0,end:duration,rect:[-w/2.,-h/2.,w,h],asset:asset.clone(),mask:None,opacity:255,keys:vec![Key{frame:0,x:(50.+num(&v,"backgroundX")?)*19.2,y:(50.+num(&v,"backgroundY")?)*10.8,rotation:num(&v,"backgroundRotation")?,sx:1.,sy:1.}]});
        }else{unsupported.insert("Imagem de fundo não resolvida".into());}
    }
    let d=Document{version:1,id:strv(&v,"id")?.into(),title:strv(&v,"title")?.into(),revision:0,duration,background:color(strv(&v,"backgroundColor")?)?,tracks,parts,legacy_source:Some(store.put(&raw)?),legacy_assets,unsupported:unsupported.into_iter().collect()};
    d.validate()?;Ok(d)
}
