use nymi_project::{*,characters::*,ecosystem::*};
use std::{fs,path::PathBuf,sync::atomic::{AtomicU64,Ordering}};
static N:AtomicU64=AtomicU64::new(0);
struct Temp(PathBuf);impl Temp{fn new()->Self{let p=std::env::temp_dir().join(format!("nymi-cycle05-{}-{}",std::process::id(),N.fetch_add(1,Ordering::Relaxed)));fs::create_dir(&p).unwrap();Self(p)}}impl Drop for Temp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn setup(s:&Store)->(Library,String){let mut l=Library::default();let m=l.publish_model(demo_model(s).unwrap()).unwrap();let c=l.create("Ana".into(),m,"female".into()).unwrap();(l,c)}
#[test]fn narrative_persists_without_timeline_and_recovers(){
    let t=Temp::new();let s=WorkspaceStore::open(t.0.clone()).unwrap();let(l,c)=setup(&s.assets);let mut w=Workspace::default();
    let id=w.create_script("Roteiro".into(),vec![c.clone()]).unwrap();w.sheets.insert(c.clone(),Sheet{character_id:c.clone(),character_name:"Ana".into(),personality:"Calma".into(),..Default::default()});
    w.scripts.get_mut(&id).unwrap().opening=Some(Section{id:"opening".into(),timeline:"unspecified".into(),blocks:vec![Line{id:"line-1".into(),character_id:c,kind:"fala".into(),expression:"idle".into(),text_portuguese:"Olá".into(),text_english:"Hello".into(),start_at:Some(1.),duration_seconds:Some(2.)}],..Default::default()});
    let h=s.save(&mut w,&l,None).unwrap();assert_eq!(s.load(&l).unwrap().0,w);let mut stale=w.clone();w.scripts.get_mut(&id).unwrap().title="Novo".into();let h2=s.save(&mut w,&l,Some(&h)).unwrap();assert!(s.save(&mut stale,&l,Some(&h)).is_err());fs::write(t.0.join("workspace-generations").join(h2),b"bad").unwrap();let(old,_,skip)=s.load(&l).unwrap();assert_eq!(old,stale);assert_eq!(skip,1);assert!(s.assets.head().unwrap().is_none());
}
#[test]fn scene_snapshots_and_production_are_independent(){
    let t=Temp::new();let s=WorkspaceStore::open(t.0.join("library")).unwrap();let(mut l,c)=setup(&s.assets);let mut w=Workspace::default();
    let a=w.create_scene("A".into()).unwrap();let b=w.create_scene("B".into()).unwrap();w.add_actor(&a,&l,&c).unwrap();w.add_actor(&b,&l,&c).unwrap();
    w.scenes.get_mut(&a).unwrap().actors[0].x=100.;l.edit(&c,0,|c|c.proportions[1]=140).unwrap();assert_eq!(w.scenes[&b].actors[0].link.character_revision,0);
    let da=w.scenes[&a].document(&w,1).unwrap();let db=w.scenes[&b].document(&w,1).unwrap();assert_eq!(da.parts[0].keys[0].x-db.parts[0].keys[0].x,100.);
    let id=w.create_script("R".into(),vec![c.clone()]).unwrap();w.scripts.get_mut(&id).unwrap().opening=Some(Section{id:"opening".into(),timeline:"unspecified".into(),blocks:vec![Line{id:"line-1".into(),character_id:c,kind:"pensamento".into(),expression:"idle".into(),text_portuguese:"Olá".into(),text_english:"Hello".into(),start_at:Some(1.5),duration_seconds:Some(2.)}],..Default::default()});
    w.validate(&s.assets,&l).unwrap();let p=plan(&w,&id,&a).unwrap();assert_eq!((p.lines[0].start,p.lines[0].end,p.duration),(45,105,105));assert_eq!(p.lines[0].english,"Hello");
    let target=Store::new(t.0.join("production")).unwrap();let d=materialize(&w,&p,&s.assets,&target).unwrap();assert_eq!(target.recover().unwrap().0,d);assert_eq!(serde_json::from_slice::<Production>(&target.asset(d.legacy_source.as_ref().unwrap()).unwrap()).unwrap(),p);
}
#[test]fn video_catalog_and_reference_guard(){
    let t=Temp::new();let s=WorkspaceStore::open(t.0.join("library")).unwrap();let(l,c)=setup(&s.assets);let mut w=Workspace::default();
    let p=t.0.join("synthetic.mp4");fs::write(&p,b"synthetic bytes (catalog only)").unwrap();let v=w.import_video(&s.assets,&p).unwrap();let cat=w.id("category").unwrap();w.categories.insert(cat.clone(),Category{id:cat.clone(),name:"Teste".into(),color:"#8661ca".into()});let video=w.videos.get_mut(&v).unwrap();video.category_id=Some(cat.clone());video.duration_frames=Some(60);video.video_number=Some(1);
    w.remove_category(&cat);assert!(w.videos[&v].category_id.is_none());let id=w.create_script("R".into(),vec![c]).unwrap();w.scripts.get_mut(&id).unwrap().opening=Some(Section{id:"opening".into(),timeline:"unspecified".into(),video_id:Some(v.clone()),..Default::default()});assert!(w.remove_video(&v).is_err());w.validate(&s.assets,&l).unwrap();assert_eq!(fs::read(&p).unwrap(),b"synthetic bytes (catalog only)");
}
#[test]fn portable_subset_roundtrip_and_ambiguity(){
    let t=Temp::new();let s=WorkspaceStore::open(t.0.join("library")).unwrap();let(mut l,c)=setup(&s.assets);let mut w=Workspace::default();let p=t.0.join("react.json");
    let raw=serde_json::to_vec(&serde_json::json!({"format":"NYMI_EDITOR_V6_REACT_V1","title":"React","cast":[{"character":"Ana","x":0,"y":0}],"videos":[],"lines":[{"character":"Ana","kind":"speech","text":"Oi","englishText":"Hi","startSeconds":0.5,"durationSeconds":1.5}]})).unwrap();fs::write(&p,&raw).unwrap();
    let id=import_react(&mut w,&s.assets,&l,&p).unwrap();let line=&w.scripts[&id].opening.as_ref().unwrap().blocks[0];assert_eq!(line.character_id,c);assert_eq!(line.duration_seconds,Some(1.5));assert_eq!(s.assets.asset(w.scripts[&id].source.as_ref().unwrap()).unwrap(),raw);
    let out=t.0.join("export.json");fs::write(&out,export_script(&w,&id).unwrap()).unwrap();let copy=import_native_script(&mut w,&s.assets,&l,&out).unwrap();assert_eq!(w.scripts[&id].opening,w.scripts[&copy].opening);
    let m=l.characters[&c].model.clone();l.create("Ana".into(),m,"female".into()).unwrap();assert!(import_react(&mut w,&s.assets,&l,&p).is_err());
}
#[test]fn timeline_structural_commands_undo_redo(){
    let t=Temp::new();let s=Store::new(t.0.clone()).unwrap();let mut e=Editor::new(demo(&s).unwrap()).unwrap();let original=e.doc.parts.clone();
    let new=e.split("part-1",3000).unwrap();assert_eq!(e.doc.parts.iter().find(|p|p.id==new).unwrap().start,3000);assert!(e.undo().unwrap());assert_eq!(e.doc.parts,original);assert!(e.redo().unwrap());
    e.delete(&new).unwrap();let copy=e.duplicate("part-1").unwrap();assert_eq!(e.doc.parts.iter().find(|p|p.id==copy).unwrap().end,6000);
    e.track_state("track-1",false,true,false).unwrap();assert!(e.delete(&copy).is_err());e.undo().unwrap();e.delete(&copy).unwrap();e.doc.validate().unwrap();
}

#[test]fn hair_bake_preview_matches_persisted_composition(){
    let t=Temp::new();let s=Store::new(t.0.clone()).unwrap();let(mut l,c)=setup(&s);let model=l.characters[&c].model.clone();
    let asset=solid(&s,[40,20,90,255]).unwrap();let component=l.publish_component(Component{name:"Franja".into(),category:"frontHair".into(),model,bone:"head".into(),image:asset,rect:[-120.,-80.,240.,100.],layer:20,transform:Transform::default()}).unwrap();
    let settings=hair_motion::Settings::default();l.edit(&c,0,|c|{c.equipped.insert("frontHair".into(),component);c.hair_settings=Some(settings.clone());}).unwrap();
    let mut preview=l.resolve(&l.characters[&c],60).unwrap();let mut snapshot=preview.clone();let rasters=hair_motion::prepare(&mut preview,&s,&settings,60).unwrap();hair_motion::persist(&mut snapshot,&s,&settings,60).unwrap();
    let mut a=vec![0;1920*1080];let mut b=a.clone();scene::Scene::load_rasters(&preview,&s,&rasters).unwrap().render(&preview,0,&mut a).unwrap();scene::Scene::load(&snapshot,&s).unwrap().render(&snapshot,0,&mut b).unwrap();assert_eq!(a,b);
}

#[test]fn legacy_roster_keeps_identity_and_unresolved_metadata(){
    let t=Temp::new();let s=Store::new(t.0.clone()).unwrap();let mut l=Library::default();l.publish_model(demo_model(&s).unwrap()).unwrap();
    let v=serde_json::json!([{"id":"legacy-uuid","name":"Ana","hair":"original","outfit":"original","skin":"original","customization":{"gender":"female","modelSlot":1,"poseSlot":1,"proportions":{"head":130},"faceAppearance":{"customField":"retain"}},"createdAt":"2026-01-01","updatedAt":"2026-01-01"}]);
    let path=t.0.join("characters.json");fs::write(&path,serde_json::to_vec(&v).unwrap()).unwrap();assert_eq!(import_roster(&path,&s,&mut l).unwrap(),1);let c=&l.characters["legacy-uuid"];assert_eq!(c.proportions[1],130);assert_eq!(c.pose,Some(1));assert_eq!(serde_json::from_slice::<serde_json::Value>(&s.asset(c.legacy_source.as_ref().unwrap()).unwrap()).unwrap(),v[0]);assert!(import_roster(&path,&s,&mut l).is_err());l.validate(&s).unwrap();
}

#[test]
fn temporal_hair_cycle_matches_preview_after_snapshot_and_seek(){
    let t=Temp::new();let source=Store::new(t.0.join("library")).unwrap();let target=Store::new(t.0.join("production")).unwrap();let(mut l,c)=setup(&source);
    let model=l.characters[&c].model.clone();
    let im=image::RgbaImage::from_fn(32,48,|x,y|image::Rgba([x as u8*7,y as u8*4,120,255]));let mut raw=std::io::Cursor::new(Vec::new());image::DynamicImage::ImageRgba8(im).write_to(&mut raw,image::ImageFormat::Png).unwrap();
    let asset=source.put(&raw.into_inner()).unwrap();
    let component=l.publish_component(Component{name:"Cabelo".into(),category:"frontHair".into(),model,bone:"head".into(),image:asset,rect:[-120.,-80.,240.,160.],layer:20,transform:Transform::default()}).unwrap();
    let settings=hair_motion::Settings::default();l.edit(&c,0,|c|{c.equipped.insert("frontHair".into(),component);c.hair_settings=Some(settings.clone());}).unwrap();
    let mut w=Workspace::default();let scene=w.create_scene("Cena".into()).unwrap();w.add_actor_baked(&scene,&l,&c,&source).unwrap();
    let script=w.create_script("Roteiro".into(),vec![c.clone()]).unwrap();w.scripts.get_mut(&script).unwrap().opening=Some(Section{id:"opening".into(),timeline:"unspecified".into(),scene_end_seconds:Some(200.),..Default::default()});
    let p=plan(&w,&script,&scene).unwrap();assert_eq!(p.duration,6000);let d=materialize(&w,&p,&source,&target).unwrap();assert!(d.unsupported.is_empty());
    let av=audiovisual::Plan::from_doc(&d,&target).unwrap();assert_eq!(av.asset_cycles.len(),1);let cycle=&av.asset_cycles[0];assert_eq!(cycle.frames.len(),120);assert_ne!(cycle.frames[0],cycle.frames[60]);
    let mut preview=l.resolve(&l.characters[&c],60).unwrap();hair_motion::persist(&mut preview,&source,&settings,60).unwrap();
    assert_eq!(cycle.frames[60],preview.parts.iter().find(|p|p.id=="equipment-frontHair").unwrap().asset);
    let mut sc=scene::Scene::load(&d,&target).unwrap();let mut a=vec![0;1920*1080];let mut b=a.clone();sc.render(&d,0,&mut a).unwrap();sc.render(&d,60,&mut b).unwrap();assert_ne!(a,b);
    sc.render(&d,5940,&mut a).unwrap();assert_eq!(a,b);sc.render(&d,60,&mut a).unwrap();assert_eq!(a,b);
    assert_eq!(target.recover().unwrap().0,d);
}

#[test]
fn portable_full_source_preserved_with_explicit_conversion_gates(){
    let t=Temp::new();let store=Store::new(t.0.join("library")).unwrap();let(l,c)=setup(&store);let mut w=Workspace::default();
    let raw=serde_json::to_vec(&serde_json::json!({"format":"NYMI_EDITOR_V6_REACT_V1","title":"V15.2","cast":[{"character":"Ana","x":15,"y":0,"scale":82,"expression":"normal"}],"videos":[{"videoNumber":1,"startSeconds":0,"durationSeconds":2,"presentation":{"loadingGif":true}}],"intro":[{"text":"intro"}],"beats":[{"character":"Ana","startSeconds":1,"poseSlot":1}],"lines":[{"character":"Ana","kind":"speech","text":"Oi","englishText":"Hi","startSeconds":0.5,"durationSeconds":1.5,"x":2}],"durationSeconds":10})).unwrap();
    let path=t.0.join("full.json");fs::write(&path,&raw).unwrap();let id=import_react(&mut w,&store,&l,&path).unwrap();
    let script=&w.scripts[&id];assert!(script.portable_warnings.len()>=5);assert_eq!(script.opening.as_ref().unwrap().scene_end_seconds,Some(10.));
    assert_eq!(export_portable_original(&w,&store,&id).unwrap(),raw);assert_eq!(fs::read(path).unwrap(),raw);
    let sc=w.create_scene("Cena".into()).unwrap();w.add_actor(&sc,&l,&c).unwrap();assert!(plan(&w,&id,&sc).is_err());
    let out=t.0.join("native.json");fs::write(&out,export_script(&w,&id).unwrap()).unwrap();let copy=import_native_script(&mut w,&store,&l,&out).unwrap();
    assert_eq!(w.scripts[&copy].portable_warnings,w.scripts[&id].portable_warnings);assert_eq!(export_portable_original(&w,&store,&copy).unwrap(),raw);assert!(plan(&w,&copy,&sc).is_err());
}
