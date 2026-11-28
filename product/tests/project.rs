use nymi_project::*;
use serde_json::json;
use base64::Engine;
use std::{fs,path::PathBuf,sync::atomic::{AtomicU64,Ordering}};
static N:AtomicU64=AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp{fn new()->Self{let p=std::env::temp_dir().join(format!("nymi-alpha-test-{}-{}",std::process::id(),N.fetch_add(1,Ordering::Relaxed)));fs::create_dir(&p).unwrap();Self(p)}}
impl Drop for Temp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
#[test]fn save_edit_recover_and_stale_bake(){
    let t=Temp::new();let s=Store::new(t.0.join("project")).unwrap();let d=demo(&s).unwrap();let initial=s.save(&d).unwrap();
    let mut e=Editor::new(d.clone()).unwrap();let asset=e.doc.parts[1].asset.clone();e.edit("part-1",|p|p.keys[0].x+=100.).unwrap();
    assert!(!e.apply_bake(0,"part-1",asset).unwrap());assert!(e.undo().unwrap());assert_eq!(e.doc.parts,d.parts);assert!(e.redo().unwrap());
    let saved=s.save(&e.doc).unwrap();assert_eq!(s.recover().unwrap().0,e.doc);
    fs::write(&saved,b"truncated").unwrap();let(recovered,skipped)=s.recover().unwrap();assert_eq!(skipped,1);assert_eq!(recovered,d);assert!(initial.exists());
    assert!(s.asset("../escape").is_err());
}
#[test]fn long_timeline_render_and_parent(){
    let t=Temp::new();let s=Store::new(t.0.join("project")).unwrap();let mut d=demo(&s).unwrap();
    let mut scene=scene::Scene::load(&d,&s).unwrap();let mut out=vec![0;1920*1080];scene.render(&d,0,&mut out).unwrap();let a=out.clone();scene.render(&d,30,&mut out).unwrap();assert_ne!(a,out);
    scene.render(&d,5999,&mut out).unwrap();assert_eq!(scene.plan.frames.len(),1);assert!(scene.render(&d,6000,&mut out).is_err());
    d.parts[1].parent=Some(d.parts[2].id.clone());d.parts[2].parent=Some(d.parts[1].id.clone());assert!(d.validate().is_err());
}
#[test]fn readonly_legacy_import(){
    let t=Temp::new();let s=Store::new(t.0.join("project")).unwrap();let d=demo(&s).unwrap();let asset=s.asset(&d.parts[1].asset).unwrap();
    let source=t.0.join("legacy.json");
    let payload=json!({"schemaVersion":1,"id":"11111111-1111-4111-8111-111111111111","title":"Legacy fixture","backgroundColor":"#123456","backgroundAssetId":null,
    "assets":[{"id":"22222222-2222-4222-8222-222222222222","mimeType":"image/png","dataUrl":format!("data:image/png;base64,{}",base64::engine::general_purpose::STANDARD.encode(&asset))}],
    "elements":[{"id":"33333333-3333-4333-8333-333333333333","kind":"image","assetId":"22222222-2222-4222-8222-222222222222","text":"Object","x":0,"y":0,"width":20,"height":20,"rotation":0,"zIndex":1}],
    "timeline":{"fps":30,"durationFrames":6000,"tracks":[]},"unknownFutureField":{"preserve":true}});
    let b=serde_json::to_vec(&payload).unwrap();fs::write(&source,&b).unwrap();let doc=legacy::import(&source,&s).unwrap();
    assert_eq!(doc.parts[0].keys[0].x,960.);assert_eq!(doc.parts[0].rect[2],216.);assert_eq!(doc.background,0xff563412);
    assert_eq!(s.asset(doc.legacy_source.as_ref().unwrap()).unwrap(),b);s.save(&doc).unwrap();assert_eq!(fs::read(&source).unwrap(),b);
}
#[test]fn rejects_invalid_edit_and_corrupt_asset(){
    let t=Temp::new();let s=Store::new(t.0.join("project")).unwrap();let d=demo(&s).unwrap();let mut e=Editor::new(d.clone()).unwrap();
    assert!(e.edit("part-1",|p|p.end=0).is_err());assert_eq!(e.doc,d);
    fs::write(s.root.join("assets").join(&d.parts[0].asset),b"bad").unwrap();assert!(s.save(&d).is_err());
}

#[test]fn rejects_stale_generation(){let t=Temp::new();let s=Store::new(t.0.join("project")).unwrap();let d=demo(&s).unwrap();s.save(&d).unwrap();let mut e=Editor::new(d.clone()).unwrap();e.edit("part-1",|p|p.opacity=100).unwrap();s.save(&e.doc).unwrap();assert!(s.save(&d).is_err());let mut conflicting=e.doc.clone();conflicting.parts[1].opacity=99;assert!(s.save(&conflicting).is_err());}

#[test]fn import_disk_manifest_and_retain_asset_index(){
    let t=Temp::new();let s=Store::new(t.0.join("new")).unwrap();let d=demo(&s).unwrap();let bytes=s.asset(&d.parts[1].asset).unwrap();
    let legacy=t.0.join("legacy");fs::create_dir_all(legacy.join("assets/objects")).unwrap();
    let id="22222222-2222-4222-8222-222222222222";fs::write(legacy.join("assets/objects").join(format!("{id}.png")),&bytes).unwrap();
    let v=json!({"schemaVersion":1,"id":"11111111-1111-4111-8111-111111111111","title":"Disk","backgroundColor":"#000000","backgroundAssetId":null,
      "assets":[{"id":id,"category":"object","mimeType":"image/png"}],"elements":[{"id":"33333333-3333-4333-8333-333333333333","kind":"image","assetId":id,"text":"obj","x":0,"y":0,"width":20,"height":20,"rotation":0,"zIndex":1}],
      "timeline":{"fps":30,"durationFrames":6000,"tracks":[]}});
    let manifest=legacy.join("editorV6.json");let raw=serde_json::to_vec(&v).unwrap();fs::write(&manifest,&raw).unwrap();
    let imported=legacy::import(&manifest,&s).unwrap();assert_eq!(imported.parts.len(),1);assert_eq!(imported.legacy_assets[id],hash(&bytes));
    s.save(&imported).unwrap();assert_eq!(fs::read(&manifest).unwrap(),raw);
    assert_eq!(fs::read(legacy.join("assets/objects").join(format!("{id}.png"))).unwrap(),bytes);
}

#[test]fn legacy_character_persists_but_object_ends(){
    let t=Temp::new();let s=Store::new(t.0.join("new")).unwrap();let d=demo(&s).unwrap();let bytes=s.asset(&d.parts[1].asset).unwrap();
    let image_id="22222222-2222-4222-8222-222222222222";let char_id="33333333-3333-4333-8333-333333333333";let obj_id="44444444-4444-4444-8444-444444444444";
    let element=|id:&str,kind:&str|json!({"id":id,"kind":kind,"assetId":image_id,"text":kind,"x":0,"y":0,"width":20,"height":20,"rotation":0,"zIndex":1});
    let track=|id:&str,kind:&str,element_id:&str|json!({"id":id,"kind":kind,"name":kind,"hidden":false,"locked":false,"muted":false,"blocks":[{"id":"block-1","elementId":element_id,"startFrame":10,"durationFrames":20}]});
    let v=json!({"schemaVersion":1,"id":"11111111-1111-4111-8111-111111111111","title":"Temporal","backgroundColor":"#000000","backgroundAssetId":null,
      "assets":[{"id":image_id,"category":"object","mimeType":"image/png","dataUrl":format!("data:image/png;base64,{}",base64::engine::general_purpose::STANDARD.encode(&bytes))}],
      "elements":[element(char_id,"character"),element(obj_id,"image")],"timeline":{"fps":30,"durationFrames":100,"tracks":[track("char-track","character",char_id),track("obj-track","object",obj_id)]}});
    let p=t.0.join("legacy.json");fs::write(&p,serde_json::to_vec(&v).unwrap()).unwrap();let d=legacy::import(&p,&s).unwrap();
    assert_eq!(d.parts.len(),2);let mut scene=scene::Scene::load(&d,&s).unwrap();
    for(f,count)in[(9,0),(10,2),(29,2),(30,1),(99,1)]{scene.evaluate(&d,f).unwrap();assert_eq!(scene.plan.frames[0].len(),count);}
    assert!(!d.unsupported.is_empty());
}

#[test]fn optimistic_save_and_timeline_edits(){
    let t=Temp::new();let s=Store::new(t.0.join("project")).unwrap();let mut d=demo(&s).unwrap();
    d.parts[1].end=100;d.parts[1].keys.truncate(1);s.save(&d).unwrap();let head=s.head().unwrap().unwrap();
    let mut e=Editor::new(d.clone()).unwrap();let mut key=scene::sample(&e.doc.parts[1],50);key.x=123.;e.set_key("part-1",key).unwrap();
    e.move_part("part-1",10).unwrap();assert_eq!(e.doc.parts[1].keys[1].frame,60);
    e.trim_end("part-1",50).unwrap();assert_eq!(e.doc.parts[1].keys.len(),1);assert!(e.undo().unwrap());assert_eq!(e.doc.parts[1].keys.len(),2);
    s.save_against(&e.doc,Some(&head)).unwrap();
    let mut stale=e.doc.clone();stale.revision+=100;assert!(s.save_against(&stale,Some(&head)).is_err());
}

#[test]fn schema_shaped_fixture_matches_shared_oracle(){
    let t=Temp::new();let s=Store::new(t.0.join("new")).unwrap();let p=t.0.join("legacy.json");
    fs::write(&p,include_bytes!("../../fixtures/editor-v6-subset.json")).unwrap();
    let d=legacy::import(&p,&s).unwrap();let expected:serde_json::Value=serde_json::from_str(include_str!("../../fixtures/editor-v6-subset-oracle.json")).unwrap();
    for row in expected.as_array().unwrap(){let frame=row["frame"].as_u64().unwrap()as u32;let mut parts=d.parts.iter().filter(|p|p.start<=frame&&frame<p.end).collect::<Vec<_>>();parts.sort_by(|a,b|(a.layer,&a.id).cmp(&(b.layer,&b.id)));
        let ids=parts.iter().map(|p|&p.id[..36]).collect::<Vec<_>>();let xs=parts.iter().map(|p|((scene::sample(p,frame).x/19.2)-50.).round()as i64).collect::<Vec<_>>();
        assert_eq!(json!(ids),row["ids"]);assert_eq!(json!(xs),row["xs"]);
    }
}
