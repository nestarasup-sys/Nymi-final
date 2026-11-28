use nymi_project::{*,characters::*};
use std::{fs,path::PathBuf,sync::atomic::{AtomicU64,Ordering}};
static N:AtomicU64=AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp{fn new()->Self{let p=std::env::temp_dir().join(format!("nymi-characters-{}-{}",std::process::id(),N.fetch_add(1,Ordering::Relaxed)));fs::create_dir(&p).unwrap();Self(p)}}
impl Drop for Temp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
#[test]fn independent_roster_and_recovery(){
    let t=Temp::new();let s=LibraryStore::open(t.0.clone()).unwrap();let mut l=Library::default();
    let model=l.publish_model(demo_model(&s.assets).unwrap()).unwrap();
    let a=l.create("Ana".into(),model.clone(),"female".into()).unwrap();let b=l.create("Bia".into(),model.clone(),"female".into()).unwrap();
    assert!(l.edit(&a,0,|c|c.proportions[1]=130).unwrap());assert_eq!(l.characters[&b].proportions,[100;6]);
    assert!(!l.edit(&a,0,|c|c.name="old bake".into()).unwrap());
    let head=s.save(&mut l,None).unwrap();assert_eq!(s.load().unwrap().0,l);
    let mut other=l.clone();l.archive(&a).unwrap();let head2=s.save(&mut l,Some(&head)).unwrap();
    assert!(s.save(&mut other,Some(&head)).is_err());assert!(l.characters[&a].archived);
    fs::write(t.0.join("library-generations").join(head2),b"truncated").unwrap();let(recovered,_,skip)=s.load().unwrap();assert_eq!(skip,1);assert!(!recovered.characters[&a].archived);
}
#[test]fn model_revisions_and_equipment_isolated(){
    let t=Temp::new();let s=LibraryStore::open(t.0.clone()).unwrap();let mut l=Library::default();
    let mut m=demo_model(&s.assets).unwrap();let original=l.publish_model(m.clone()).unwrap();
    let a=l.create("A".into(),original.clone(),"female".into()).unwrap();let b=l.create("B".into(),original.clone(),"male".into()).unwrap();
    let component=l.publish_component(Component{name:"Franja".into(),category:"frontHair".into(),model:original.clone(),bone:"head".into(),image:solid(&s.assets,[120,55,90,255]).unwrap(),rect:[-140.,-120.,280.,60.],layer:10,transform:Transform::default()}).unwrap();
    l.edit(&a,0,|c|{c.equipped.insert("frontHair".into(),component);c.pose=Some(1);}).unwrap();
    let da=l.resolve(&l.characters[&a],0).unwrap();let db=l.resolve(&l.characters[&b],0).unwrap();assert_eq!(da.parts.len(),db.parts.len()+1);
    assert_ne!(da.parts.iter().find(|p|p.id=="arm").unwrap().keys[0],db.parts.iter().find(|p|p.id=="arm").unwrap().keys[0]);
    m.name="New model".into();let new=l.publish_model(m).unwrap();assert_ne!(original,new);assert_eq!(l.characters[&a].model,original);
    l.validate(&s.assets).unwrap();
}
#[test]fn motion_and_preview_use_same_resolver(){
    let t=Temp::new();let s=LibraryStore::open(t.0.clone()).unwrap();let mut l=Library::default();let m=demo_model(&s.assets).unwrap();let base=m.bones.iter().find(|b|b.id=="arm").unwrap().transform.clone();
    let h=l.publish_model(m).unwrap();let a=l.create("A".into(),h,"female".into()).unwrap();let mut raised=base.clone();raised.rotation=-90.;
    l.edit(&a,0,|c|c.motion=Some(Motion{frames:60,channels:std::collections::BTreeMap::from([("arm".into(),vec![MotionKey{frame:0,transform:base},MotionKey{frame:30,transform:raised}])])})).unwrap();
    let d0=l.resolve(&l.characters[&a],0).unwrap();let d1=l.resolve(&l.characters[&a],15).unwrap();let d2=l.resolve(&l.characters[&a],60).unwrap();
    assert_eq!(d0,d2);assert_eq!(d1.parts.iter().find(|p|p.id=="arm").unwrap().keys[0].rotation,-45.);
    let mut pixels=vec![0;1920*1080];let mut scene=scene::Scene::load(&d0,&s.assets).unwrap();scene.render(&d0,0,&mut pixels).unwrap();let first=pixels.clone();scene.render(&d1,0,&mut pixels).unwrap();assert_ne!(first,pixels);
}
#[test]fn legacy_inline_model_and_palette(){
    let t=Temp::new();let s=LibraryStore::open(t.0.clone()).unwrap();let im=solid(&s.assets,[168,168,168,127]).unwrap();let out=recolor(&s.assets,&im,[168,168,168],[10,20,30]).unwrap();
    assert_eq!(decode(&s.assets.asset(&out).unwrap()).unwrap().rgba[0].to_le_bytes(),[10,20,30,127]);
    use base64::Engine;
    let data=base64::engine::general_purpose::STANDARD.encode(s.assets.asset(&im).unwrap());
    let raw=serde_json::to_vec(&serde_json::json!({"schemaVersion":1,"slot":1,"name":"Legacy","width":100,"height":100,"parts":[{"id":"body","name":"Corpo","x":20,"y":20,"width":60,"height":60,"rotation":0,"dataUrl":format!("data:image/png;base64,{data}")}],"joints":[],"layerOrder":["body"]})).unwrap();
    let p=t.0.join("legacy.json");fs::write(&p,&raw).unwrap();let m=import_model(&p,&s.assets).unwrap();assert_eq!(m.bones[0].transform.x,960.);assert_eq!(m.bones[0].transform.y,540.);assert_eq!(s.assets.asset(m.source.as_ref().unwrap()).unwrap(),raw);assert_eq!(fs::read(p).unwrap(),raw);
}
#[test]fn invalid_reference_and_corrupt_assets_rejected(){
    let t=Temp::new();let s=LibraryStore::open(t.0.clone()).unwrap();let mut l=Library::default();let m=demo_model(&s.assets).unwrap();let asset=m.bones[0].image.clone();let h=l.publish_model(m).unwrap();let a=l.create("A".into(),h,"female".into()).unwrap();
    assert!(l.edit(&a,0,|c|{c.equipped.insert("roupa".into(),"missing".into());}).is_err());assert_eq!(l.characters[&a].revision,0);
    fs::write(s.assets.root.join("assets").join(asset),b"broken").unwrap();assert!(s.save(&mut l,None).is_err());
}

#[test]fn scene_snapshot_and_palette_are_independent(){
    let t=Temp::new();let s=LibraryStore::open(t.0.join("library")).unwrap();let target=Store::new(t.0.join("scene")).unwrap();let mut l=Library::default();
    let m=demo_model(&s.assets).unwrap();let source=m.bones[0].image.clone();let h=l.publish_model(m).unwrap();let a=l.create("A".into(),h.clone(),"female".into()).unwrap();
    let color=recolor(&s.assets,&source,[168,168,168],[10,20,30]).unwrap();
    l.edit(&a,0,|c|{c.image_overrides.insert("body".into(),color.clone());}).unwrap();
    let d=scene_snapshot(&l,&a,&s.assets,&target,0).unwrap();target.save(&d).unwrap();assert_eq!(d.duration,300);assert_eq!(d.parts[0].asset,color);assert_eq!(l.models[&h].bones[0].image,source);
    let link:CharacterLink=serde_json::from_slice(&fs::read(target.root.join("character-source.json")).unwrap()).unwrap();assert_eq!(link.character_id,a);assert_eq!(link.character_revision,1);
}

#[test]fn packed_atlas_avoids_uniform_padding(){
    let t=Temp::new();let s=Store::new(t.0.clone()).unwrap();let mut d=demo(&s).unwrap();
    let im=image::RgbaImage::from_pixel(2048,1024,image::Rgba([20u8,30,40,255]));let mut b=std::io::Cursor::new(Vec::new());image::DynamicImage::ImageRgba8(im).write_to(&mut b,image::ImageFormat::Png).unwrap();d.parts[0].asset=s.put(&b.into_inner()).unwrap();
    let mut scene=scene::Scene::load(&d,&s).unwrap();assert!(scene.plan.pixels.len()<3_000_000);let mut pixels=vec![0;1920*1080];scene.render(&d,0,&mut pixels).unwrap();assert_eq!(pixels[0].to_le_bytes(),[20,30,40,255]);
}

#[test]fn real_shape_sidecars_and_pose_snapshot(){
    let t=Temp::new();let s=LibraryStore::open(t.0.join("new")).unwrap();let old=t.0.join("old");fs::create_dir_all(old.join("parts")).unwrap();
    let png=s.assets.asset(&solid(&s.assets,[10,20,30,255]).unwrap()).unwrap();fs::write(old.join("parts/body.png"),&png).unwrap();fs::write(old.join("source-a.png"),&png).unwrap();
    let part=serde_json::json!({"id":"body","name":"Corpo","x":20,"y":20,"width":60,"height":60,"rotation":0});
    let model=serde_json::json!({"schemaVersion":1,"slot":1,"name":"Original","width":100,"height":100,"sourceFile":"source-a.png","parts":[part.clone()],"joints":[],"layerOrder":["body"]});
    let raw=serde_json::to_vec(&model).unwrap();fs::write(old.join("project.json"),&raw).unwrap();let mut m=import_model(&old.join("project.json"),&s.assets).unwrap();assert_eq!(m.source_assets["source-image"],hash(&png));
    let mut p=part;p["x"]=serde_json::json!(25);p["rotation"]=serde_json::json!(15);
    let pose=serde_json::json!({"schemaVersion":1,"slot":2,"sourceModelSlot":1,"name":"Pose","width":100,"height":100,"parts":[p],"joints":[],"layerOrder":["body"]});
    fs::write(old.join("pose.json"),serde_json::to_vec(&pose).unwrap()).unwrap();import_pose(&old.join("pose.json"),&s.assets,&mut m).unwrap();let mut l=Library::default();let h=l.publish_model(m).unwrap();let a=l.create("A".into(),h,"female".into()).unwrap();l.edit(&a,0,|c|c.pose=Some(2)).unwrap();assert_eq!(l.resolve(&l.characters[&a],0).unwrap().parts[0].keys[0].rotation,15.);assert_eq!(fs::read(old.join("project.json")).unwrap(),raw);
    l.validate(&s.assets).unwrap();
}

#[test]fn wardrobe_binding_follows_pose_dimensions(){
    let t=Temp::new();let s=LibraryStore::open(t.0.join("new")).unwrap();let mut m=demo_model(&s.assets).unwrap();let mut pose=m.bones.clone();pose[0].rect[2]=100.;pose[0].rect[3]=200.;
    m.poses.insert(2,Pose{name:"Pose estreita".into(),transforms:Default::default(),bones:Some(pose),source:None});
    let mut l=Library::default();let model=l.publish_model(m.clone()).unwrap();let dir=t.0.join("wardrobe");fs::create_dir_all(dir.join("parts")).unwrap();
    let png=s.assets.asset(&solid(&s.assets,[30,40,50,255]).unwrap()).unwrap();fs::write(dir.join("parts/coat.png"),&png).unwrap();
    let v=serde_json::json!({"schemaVersion":1,"modelSlot":1,"name":"Coat","components":[{"id":"coat","name":"Casaco","category":"camisa","attachedPartId":"body","binding":{"version":1,"boneId":"body","localCenterX":0.2,"localCenterY":0.1,"widthRatio":0.5,"heightRatio":0.6,"relativeRotation":10}}]});
    fs::write(dir.join("wardrobe.json"),serde_json::to_vec(&v).unwrap()).unwrap();
    let w=l.publish_wardrobe(import_wardrobe(&dir.join("wardrobe.json"),&s.assets,&model,&m).unwrap()).unwrap();let a=l.create("A".into(),model,"female".into()).unwrap();
    l.edit(&a,0,|c|c.wardrobe=Some(w)).unwrap();let d=l.resolve(&l.characters[&a],0).unwrap();assert_eq!(d.parts.last().unwrap().rect[2],100.);
    l.edit(&a,1,|c|c.pose=Some(2)).unwrap();let d=l.resolve(&l.characters[&a],0).unwrap();assert_eq!(d.parts.last().unwrap().rect[2],50.);assert_eq!(d.parts.last().unwrap().keys[0].rotation,10.);
    l.validate(&s.assets).unwrap();
}

#[test]fn face_presets_switch_without_mutating_base(){
    let t=Temp::new();let s=LibraryStore::open(t.0.clone()).unwrap();let mut l=Library::default();let model=l.publish_model(demo_model(&s.assets).unwrap()).unwrap();
    let a=l.create("A".into(),model.clone(),"female".into()).unwrap();let b=l.create("B".into(),model.clone(),"female".into()).unwrap();
    let eye=l.publish_component(Component{name:"Olho".into(),category:"eye-left".into(),model:model.clone(),bone:"head".into(),image:solid(&s.assets,[0,30,50,255]).unwrap(),rect:[-10.,-10.,20.,20.],layer:9,transform:Transform::default()}).unwrap();
    let preset=l.publish_face(FacePreset{name:"Aberto".into(),model:model.clone(),components:std::collections::BTreeMap::from([("eye-left".into(),eye)])}).unwrap();
    let blink=l.publish_face(FacePreset{name:"Fechado".into(),model,components:Default::default()}).unwrap();
    l.edit(&a,0,|c|{c.face_presets.insert("idle".into(),preset);c.face_presets.insert("blink".into(),blink);c.face_mode=Some("idle".into());}).unwrap();
    let open=l.resolve(&l.characters[&a],0).unwrap();l.edit(&a,1,|c|c.face_mode=Some("blink".into())).unwrap();let closed=l.resolve(&l.characters[&a],0).unwrap();
    assert_eq!(open.parts.len(),closed.parts.len()+1);assert_eq!(closed.parts.len(),l.resolve(&l.characters[&b],0).unwrap().parts.len());assert!(l.characters[&a].equipped.is_empty());l.validate(&s.assets).unwrap();
}

#[test]fn model_duplication_and_explicit_revision_update(){
    let t=Temp::new();let s=LibraryStore::open(t.0.clone()).unwrap();let mut l=Library::default();let mut m=demo_model(&s.assets).unwrap();let h=l.publish_model(m.clone()).unwrap();let a=l.create("A".into(),h.clone(),"female".into()).unwrap();
    let copy=l.duplicate_model(&h,2).unwrap();assert_ne!(h,copy);assert!(l.duplicate_model(&h,2).is_err());
    m.name="revision 2".into();let new=l.publish_model(m).unwrap();assert_eq!(l.characters[&a].model,h);
    assert!(l.change_model(&a,0,new.clone()).unwrap());assert_eq!(l.characters[&a].model,new);assert!(!l.change_model(&a,0,h).unwrap());
    l.archive(&a).unwrap();l.restore(&a).unwrap();assert!(!l.characters[&a].archived);l.validate(&s.assets).unwrap();
}

#[test]
fn duplicate_character_preserves_appearance_and_independent_identity(){
    let t=Temp::new();let s=LibraryStore::open(t.0.clone()).unwrap();let mut l=Library::default();
    let model=l.publish_model(demo_model(&s.assets).unwrap()).unwrap();
    let original=l.create("Ana".into(),model.clone(),"female".into()).unwrap();
    let component=l.publish_component(Component{name:"Franja".into(),category:"frontHair".into(),model,bone:"head".into(),image:solid(&s.assets,[90,40,120,255]).unwrap(),rect:[-140.,-120.,280.,60.],layer:10,transform:Transform::default()}).unwrap();
    l.edit(&original,0,|c|{c.proportions[1]=125;c.pose=Some(1);c.equipped.insert("frontHair".into(),component);}).unwrap();
    let before=l.clone();
    assert!(l.duplicate_character(&original,0,"stale".into()).is_err());
    assert!(l.duplicate_character(&original,1," ".into()).is_err());assert_eq!(l,before);
    let copy=l.duplicate_character(&original,1,"Ana cópia".into()).unwrap();
    assert_ne!(copy,original);assert_eq!(l.selected.as_deref(),Some(copy.as_str()));
    let mut expected=l.characters[&original].clone();expected.id=copy.clone();expected.name="Ana cópia".into();expected.revision=0;
    assert_eq!(l.characters[&copy],expected);
    let a=l.resolve(&l.characters[&original],0).unwrap();let b=l.resolve(&l.characters[&copy],0).unwrap();assert_eq!(a.parts,b.parts);
    l.edit(&copy,0,|c|c.proportions[1]=100).unwrap();assert_eq!(l.characters[&original].proportions[1],125);
    l.archive(&original).unwrap();let before=l.clone();assert!(l.duplicate_character(&original,2,"archived".into()).is_err());assert_eq!(l,before);
    s.save(&mut l,None).unwrap();assert_eq!(s.load().unwrap().0,l);
}

#[test]
fn invalid_wardrobe_is_rejected_before_catalog_mutation(){
    let t=Temp::new();let s=LibraryStore::open(t.0.clone()).unwrap();let mut l=Library::default();
    let model=l.publish_model(demo_model(&s.assets).unwrap()).unwrap();let image=solid(&s.assets,[120,40,90,255]).unwrap();
    let piece=WardrobePiece{id:"piece-1".into(),name:"Roupa".into(),category:"roupa".into(),bone:"head".into(),image:image.clone(),center:[0.,0.],ratios:[1.,1.],rotation:0.};
    let valid=Wardrobe{name:"Conjunto".into(),model,pieces:vec![piece.clone()],source:image};
    let before=l.clone();
    let mut bad=valid.clone();bad.pieces.push(piece.clone());assert!(l.publish_wardrobe(bad).is_err());
    let mut bad=valid.clone();bad.pieces[0].bone="missing".into();assert!(l.publish_wardrobe(bad).is_err());
    let mut bad=valid.clone();bad.pieces[0].ratios[0]=f64::NAN;assert!(l.publish_wardrobe(bad).is_err());
    let mut bad=valid.clone();bad.pieces[0].image="../escape".into();assert!(l.publish_wardrobe(bad).is_err());
    assert_eq!(l,before);l.publish_wardrobe(valid).unwrap();l.validate(&s.assets).unwrap();
}

#[test]
fn wardrobe_cut_copy_revision_keeps_pinned_character(){
    let t=Temp::new();let s=LibraryStore::open(t.0.clone()).unwrap();let mut l=Library::default();
    let model=l.publish_model(demo_model(&s.assets).unwrap()).unwrap();let image=solid(&s.assets,[120,40,90,255]).unwrap();
    let p=WardrobePiece{id:"piece".into(),name:"Roupa".into(),category:"roupa".into(),bone:"head".into(),image:image.clone(),center:[0.,0.],ratios:[1.,1.],rotation:0.};
    let w=Wardrobe{name:"Conjunto".into(),model:model.clone(),pieces:vec![p],source:image};
    let original=l.publish_wardrobe(w.clone()).unwrap();let a=l.create("Ana".into(),model,"female".into()).unwrap();l.edit(&a,0,|c|c.wardrobe=Some(original.clone())).unwrap();
    let before=l.resolve(&l.characters[&a],0).unwrap();let mut draft=w.clone();
    assert!(cut_wardrobe_piece(&mut draft,&s.assets,"piece","lower",0).is_err());assert_eq!(draft,w);
    cut_wardrobe_piece(&mut draft,&s.assets,"piece","lower",4).unwrap();
    assert_eq!(draft.pieces[0].center,[0.,-0.25]);assert_eq!(draft.pieces[1].center,[0.,0.25]);
    assert_eq!(draft.pieces[0].ratios,[1.,0.5]);assert_eq!(draft.pieces[1].ratios,[1.,0.5]);
    assert_eq!(decode(&s.assets.asset(&draft.pieces[0].image).unwrap()).unwrap().h,4);
    copy_wardrobe_piece(&mut draft,"lower","arm","copy").unwrap();
    let revised=l.revise_wardrobe(&original,draft.clone()).unwrap();assert_ne!(original,revised);
    assert_eq!(l.wardrobe[&original],w);assert_eq!(l.resolve(&l.characters[&a],0).unwrap(),before);
    l.edit(&a,1,|c|c.wardrobe=Some(revised)).unwrap();assert_eq!(l.resolve(&l.characters[&a],0).unwrap().parts.len(),before.parts.len()+2);
    s.save(&mut l,None).unwrap();assert_eq!(s.load().unwrap().0,l);
}
