//! Read-only subset of the pinned EditorV6 schema. Original bytes are archived by hash.
//! Unsupported states are reported, never silently asserted as complete.
use crate::*;
use base64::Engine;
fn arr<'a>(v:&'a Value,k:&str)->Result<&'a Vec<Value>>{v[k].as_array().ok_or_else(||bad("missing array"))}
fn strv<'a>(v:&'a Value,k:&str)->Result<&'a str>{v[k].as_str().ok_or_else(||bad("missing string"))}
fn num(v:&Value,k:&str)->Result<f64>{v[k].as_f64().filter(|x|x.is_finite()).ok_or_else(||bad("invalid geometry"))}
fn color(s:&str)->Result<u32>{if s.len()!=7||!s.starts_with('#'){return Err(bad("background color"));}let rgb=u32::from_str_radix(&s[1..],16)?;Ok(0xff000000|((rgb&255)<<16)|(rgb&0xff00)|(rgb>>16))}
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
        let url=strv(a,"dataUrl")?;let mime=strv(a,"mimeType")?;
        let prefix=format!("data:{mime};base64,");
        let value=if ["image/png","image/jpeg","image/webp"].contains(&mime)&&url.starts_with(&prefix){
            let b=base64::engine::general_purpose::STANDARD.decode(&url[prefix.len()..])?;
            if b.len() as u64>MAX_ASSET{return Err(bad("asset limit"));}
            let r=decode(&b)?;Some((store.put(&b)?,r.w,r.h))
        }else{unsupported.insert("Referência externa de asset não resolvida".into());None};
        assets.insert(id.to_owned(),value);
    }
    let mut tracks=vec![Track{id:"static".into(),name:"Elementos estáticos".into(),hidden:false,locked:false,muted:false}];
    let mut parts=vec![];let mut managed=BTreeSet::new();let tl=&v["timeline"];
    if let Some(ids)=tl["knownElementIds"].as_array(){for id in ids{if let Some(id)=id.as_str(){managed.insert(id.to_owned());}}}
    for t in arr(tl,"tracks")?{
        let id=strv(t,"id")?;tracks.push(Track{id:id.into(),name:strv(t,"name")?.into(),hidden:t["hidden"].as_bool().unwrap_or(false),locked:t["locked"].as_bool().unwrap_or(false),muted:t["muted"].as_bool().unwrap_or(false)});
        for b in arr(t,"blocks")?{if let Some(id)=b["elementId"].as_str(){managed.insert(id.into());}if let Some(id)=b["state"]["id"].as_str(){managed.insert(id.into());}
            unsupported.insert(format!("Blocos temporais do tipo {} preservados, ainda não avaliados",strv(t,"kind")?));}
    }
    if v["media"].as_array().is_some_and(|a|!a.is_empty())||v["exportAudio"].as_array().is_some_and(|a|!a.is_empty()){unsupported.insert("Vídeo/áudio preservados no original; sem reprodução nesta Alpha".into());}
    for e in arr(&v,"elements")?{
        let id=strv(e,"id")?;if managed.contains(id){continue;}if e["visible"]==false{continue;}
        let kind=strv(e,"kind")?;
        if kind!="image"&&kind!="character"{unsupported.insert(format!("Elemento {kind} ainda não renderizado"));continue;}
        let Some((asset,iw,ih))=e["assetId"].as_str().and_then(|id|assets.get(id)).and_then(|x|x.clone())else{unsupported.insert("Elemento sem asset local resolvido".into());continue};
        let mut w=num(e,"width")?*19.2;let mut h=num(e,"height")?*10.8;
        if kind=="character"{let s=e["characterScale"].as_f64().unwrap_or(100.)/100.;w*=s*e["characterWidthScale"].as_f64().unwrap_or(100.)/100.;h*=s*e["characterHeightScale"].as_f64().unwrap_or(100.)/100.;unsupported.insert("Personagem importado como snapshot estático, sem autoria/expressão dinâmica".into());}
        else{let scale=(w/iw as f64).min(h/ih as f64);w=iw as f64*scale;h=ih as f64*scale;}
        let layer=num(e,"zIndex")?;if layer<i32::MIN as f64||layer>i32::MAX as f64||layer.fract()!=0.{return Err(bad("layer range"));}
        if e["positionLocked"]==true{unsupported.insert("Bloqueio individual legado preservado apenas na origem".into());}
        parts.push(Part{id:id.into(),name:e["text"].as_str().filter(|s|!s.is_empty()).unwrap_or(kind).chars().take(80).collect(),parent:None,track:"static".into(),layer:layer as i32,start:0,end:duration,rect:[-w/2.,-h/2.,w,h],asset,mask:None,opacity:255,keys:vec![Key{frame:0,x:(50.+num(e,"x")?)*19.2,y:(50.+num(e,"y")?)*10.8,rotation:num(e,"rotation")?,sx:if e["flipX"]==true{-1.}else{1.},sy:1.}]});
    }
    if !v["backgroundAssetId"].is_null(){unsupported.insert("Imagem de fundo preservada, ainda não importada no canvas".into());}
    let d=Document{version:1,id:strv(&v,"id")?.into(),title:strv(&v,"title")?.into(),revision:0,duration,background:color(strv(&v,"backgroundColor")?)?,tracks,parts,legacy_source:Some(store.put(&raw)?),unsupported:unsupported.into_iter().collect()};
    d.validate()?;Ok(d)
}
