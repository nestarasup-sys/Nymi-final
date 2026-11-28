use nymi_project::{*,audiovisual::*};
use std::{collections::BTreeMap,fs,path::PathBuf,sync::atomic::{AtomicBool,AtomicU64,Ordering}};
static NEXT:AtomicU64=AtomicU64::new(0);
struct Tmp(PathBuf);impl Tmp{fn new()->Self{let p=std::env::temp_dir().join(format!("nymi-av-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));fs::create_dir(&p).unwrap();Self(p)}}impl Drop for Tmp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
#[test]fn frame_sample_contract(){
    assert_eq!(output_count(0,6000,30).unwrap(),6000);assert_eq!(output_count(0,6000,24).unwrap(),4800);assert_eq!(audio_samples(6000,30).unwrap(),9_600_000);assert_eq!(audio_samples(4800,24).unwrap(),9_600_000);
    assert_eq!(output_count(10,41,24).unwrap(),25);assert_eq!(source_frame(10,24,24).unwrap(),40);assert!(output_count(0,60,60).is_err());assert_eq!(ecosystem::frames(0.001).unwrap(),1);assert_eq!(ecosystem::frames(1.0).unwrap(),30);
}
#[test]fn preserve_smoothstep_samples_on_split(){
    let t=Tmp::new();let s=Store::new(t.0.clone()).unwrap();let mut e=Editor::new(demo(&s).unwrap()).unwrap();let p=e.doc.parts.iter().find(|x|x.id=="part-3").unwrap().clone();let new=e.split(&p.id,13).unwrap();
    for f in 0..60{let q=e.doc.parts.iter().find(|x|&x.id==if f<13{&p.id}else{&new}).unwrap();let a=scene::sample(&p,f);let b=scene::sample(q,f);assert!((a.x-b.x).abs()<1e-10);assert!((a.rotation-b.rotation).abs()<1e-10);}
    assert!(e.undo().unwrap());assert_eq!(e.doc.parts.iter().find(|x|x.id==p.id).unwrap(),&p);
}
#[test]fn media_hash_and_ranges(){
    let t=Tmp::new();let s=Store::new(t.0.join("store")).unwrap();let input=t.0.join("video.mp4");fs::write(&input,b"fixture not a real video").unwrap();
    let c=copy_media(&input,&s,0,30,0,[0,0,640,360],true).unwrap();let mut p=Plan{clips:vec![c.clone()],..Default::default()};p.validate(60).unwrap();p.verify_media(&s).unwrap();
    p.clips.push(c.clone());assert!(p.validate(60).is_err());p.clips.pop();
    fs::write(media_path(&s,&c).unwrap(),b"fixture not a REAL video").unwrap();assert!(p.verify_media(&s).is_err());assert_eq!(fs::read(input).unwrap(),b"fixture not a real video");
}
#[test]fn invalid_export_cannot_publish(){
    let t=Tmp::new();let s=Store::new(t.0.join("store")).unwrap();let mut d=demo(&s).unwrap();let dest=t.0.join("test.mp4");
    let o=export::Options{first:0,end:60,fps:30,codec:export::Codec::OpenH264,backend:export::Backend::Cpu};
    let cancel=AtomicBool::new(true);assert!(export::run(&d,&s,&t.0.join("missing.exe"),&dest,o.clone(),&cancel,|_,_|{}).is_err());assert!(!dest.exists());
    d.unsupported.push("not rendered".into());assert!(export::run(&d,&s,&t.0.join("missing.exe"),&dest,o,&AtomicBool::new(false),|_,_|{}).is_err());assert!(!dest.exists());
}
#[cfg(windows)]
#[test]fn shared_text_overlay_seek_and_language(){
    let mut p=Plan{captions:vec![Caption{start:10,end:20,kind:"fala".into(),pt:"Olá, ação!".into(),en:"Hello!".into(),rect:[400,760,1120,220]}],..Default::default()};
    let bg=u32::from_le_bytes([10,20,30,255]);let mut a=vec![bg;1920*1080];let mut b=a.clone();let mut o=Overlay::new();o.draw(&p,10,&mut a).unwrap();assert_ne!(a,b);o.draw(&p,20,&mut b).unwrap();assert!(b.iter().all(|x|*x==bg));let mut c=b.clone();o.draw(&p,10,&mut c).unwrap();assert_eq!(a,c);p.english=true;Overlay::new().draw(&p,10,&mut b).unwrap();assert_ne!(a,b);
}

#[test]fn backup_verify_restore_without_overwriting(){
    let t=Tmp::new();let source=t.0.join("source");let s=Store::new(source.clone()).unwrap();let d=demo(&s).unwrap();s.save(&d).unwrap();let b=t.0.join("backup");
    let m=backup::create(&source,&b).unwrap();assert_eq!(backup::verify(&b).unwrap(),m);let restore=t.0.join("restore");backup::restore(&b,&restore).unwrap();assert_eq!(Store::new(restore.clone()).unwrap().recover().unwrap().0,d);assert!(backup::restore(&b,&restore).is_err());
    let p=b.join("payload").join(&m.files[0].path);fs::write(p,b"damaged").unwrap();assert!(backup::verify(&b).is_err());let bad=t.0.join("failed");assert!(backup::restore(&b,&bad).is_err());assert!(!bad.exists());
}

#[test]fn motion_and_face_snapshot_survive_library_changes(){
    use nymi_project::characters::*;
    use nymi_project::ecosystem as eco;
    let t=Tmp::new();let source=Store::new(t.0.join("source")).unwrap();let target=Store::new(t.0.join("target")).unwrap();let mut l=Library::default();
    let model=l.publish_model(demo_model(&source).unwrap()).unwrap();let c=l.create("Ana".into(),model.clone(),"female".into()).unwrap();
    let red=solid(&source,[255,0,0,255]).unwrap();let green=solid(&source,[0,255,0,255]).unwrap();
    let mut ids=vec![];for img in [red,green]{ids.push(l.publish_component(Component{name:"Boca".into(),category:"mouth".into(),model:model.clone(),bone:"head".into(),image:img,rect:[-30.,0.,60.,30.],layer:20,transform:Transform::default()}).unwrap());}
    let idle=l.publish_face(FacePreset{name:"Idle".into(),model:model.clone(),components:BTreeMap::from([("mouth".into(),ids[0].clone())])}).unwrap();
    let talk=l.publish_face(FacePreset{name:"Talk".into(),model,components:BTreeMap::from([("mouth".into(),ids[1].clone())])}).unwrap();
    l.edit(&c,0,|x|{x.face_mode=Some("idle".into());x.face_presets=BTreeMap::from([("idle".into(),idle),("talk".into(),talk)]);
        x.motion=Some(Motion{frames:30,channels:BTreeMap::from([("arm".into(),vec![MotionKey{frame:0,transform:Transform{x:110.,y:-90.,..Default::default()}},MotionKey{frame:15,transform:Transform{x:110.,y:-90.,rotation:40.,..Default::default()}}])])});}).unwrap();
    let mut w=eco::Workspace::default();let scene=w.create_scene("Cena".into()).unwrap();w.add_actor(&scene,&l,&c).unwrap();
    let id=w.create_script("Roteiro".into(),vec![c.clone()]).unwrap();w.scripts.get_mut(&id).unwrap().opening=Some(eco::Section{id:"opening".into(),timeline:"unspecified".into(),scene_end_seconds:Some(2.),blocks:vec![eco::Line{id:"line".into(),character_id:c.clone(),kind:"fala".into(),expression:"talk".into(),text_portuguese:"Olá".into(),text_english:"Hi".into(),start_at:Some(0.5),duration_seconds:Some(0.5)}],..Default::default()});
    l.edit(&c,1,|c|{c.motion=None;c.face_presets.clear();c.face_mode=None;}).unwrap();
    let p=eco::plan(&w,&id,&scene).unwrap();let d=eco::materialize(&w,&p,&source,&target).unwrap();assert!(d.unsupported.is_empty());let arm=d.parts.iter().find(|p|p.id.ends_with("-arm")).unwrap();
    assert_eq!(scene::sample(arm,0).rotation,0.);assert_eq!(scene::sample(arm,15).rotation,40.);assert_eq!(scene::sample(arm,30).rotation,0.);
    let av=Plan::from_doc(&d,&target).unwrap();assert_eq!(av.face_cues.len(),1);assert_eq!(av.face_cues[0].start,15);let mut sc=scene::Scene::load(&d,&target).unwrap();let mut a=vec![0;1920*1080];let mut b=a.clone();sc.render(&d,0,&mut a).unwrap();sc.render(&d,15,&mut b).unwrap();assert_ne!(a,b);assert!(b.iter().any(|p|*p==u32::from_le_bytes([0,255,0,255])));assert!(a.iter().any(|p|*p==u32::from_le_bytes([255,0,0,255])));
    // Face intervals are half-open: last talk frame, then idle; seek backwards is deterministic.
    let red=u32::from_le_bytes([255,0,0,255]);let green=u32::from_le_bytes([0,255,0,255]);
    sc.render(&d,29,&mut a).unwrap();assert!(a.contains(&green));assert!(!a.contains(&red));
    sc.render(&d,30,&mut a).unwrap();assert!(a.contains(&red));assert!(!a.contains(&green));
    sc.render(&d,15,&mut a).unwrap();assert_eq!(a,b);
}

#[test]
fn cancelled_probe_does_not_spawn_missing_executable(){
    let t=Tmp::new();
    let err=media_probe::run_cancelable(&t.0.join("missing.exe"),&[],1024,std::time::Duration::from_secs(1),&AtomicBool::new(true)).unwrap_err();
    assert!(err.to_string().contains("cancelled"));
}

// Direct child process (no shell or descendants), usable on the Windows runner.
#[test]
#[ignore = "child fixture, launched explicitly by cancellation test"]
fn media_probe_child_waits(){std::thread::sleep(std::time::Duration::from_secs(20));}

#[test]
fn cancel_running_probe(){
    use std::{ffi::OsString,time::Duration};
    let cancel=AtomicBool::new(false);
    let args=["--ignored","--exact","media_probe_child_waits"].map(OsString::from);
    let exe=std::env::current_exe().unwrap();
    std::thread::scope(|scope|{
        scope.spawn(||{std::thread::sleep(Duration::from_millis(250));cancel.store(true,Ordering::Relaxed);});
        let err=media_probe::run_cancelable(&exe,&args,4096,Duration::from_secs(8),&cancel).unwrap_err();
        assert!(err.to_string().contains("cancelled"));
    });
}

#[test]
fn recovery_rejects_same_size_corrupt_media_and_falls_back(){
    let t=Tmp::new();let s=Store::new(t.0.join("project")).unwrap();let d=demo(&s).unwrap();s.save(&d).unwrap();
    let input=t.0.join("source.mp4");fs::write(&input,b"synthetic bytes").unwrap();
    let clip=copy_media(&input,&s,0,30,0,[0,0,640,360],false).unwrap();
    let mut changed=d.clone();changed.revision+=1;Plan{clips:vec![clip.clone()],..Default::default()}.attach(&mut changed,&s).unwrap();s.save(&changed).unwrap();
    assert_eq!(s.recover().unwrap().0,changed);
    fs::write(media_path(&s,&clip).unwrap(),b"corrupted bytes").unwrap();
    let (recovered,skipped)=s.recover().unwrap();assert_eq!(recovered,d);assert_eq!(skipped,1);
    assert_eq!(fs::read(input).unwrap(),b"synthetic bytes");
}
#[test]
fn backup_rejects_active_project_publication(){
    let t=Tmp::new();let source=t.0.join("project");let s=Store::new(source.clone()).unwrap();s.save(&demo(&s).unwrap()).unwrap();
    fs::write(source.join(".publish.lock"),b"").unwrap();let dest=t.0.join("backup");
    assert!(backup::create(&source,&dest).is_err());assert!(!dest.exists());
    fs::remove_file(source.join(".publish.lock")).unwrap();backup::create(&source,&dest).unwrap();backup::verify(&dest).unwrap();
}
#[test]
fn digest_cancellation_checks_before_read(){
    let t=Tmp::new();let file=t.0.join("data");fs::write(&file,b"fixture").unwrap();
    assert!(digest_file_cancelable(&file,&AtomicBool::new(true)).unwrap_err().to_string().contains("cancelled"));
    assert_eq!(digest_file(&file).unwrap().0,7);
}

#[test]
fn overlay_intervals_respect_order_and_decoder_budget(){
    let t=Tmp::new();let s=Store::new(t.0.join("store")).unwrap();let path=t.0.join("source.mp4");fs::write(&path,b"fixture").unwrap();
    let base=copy_media(&path,&s,0,30,0,[0,0,640,360],true).unwrap();let mut overlay=base.clone();overlay.start=10;overlay.end=20;overlay.rect=[100,100,320,180];overlay.audio=false;
    let mut p=Plan{clips:vec![base.clone(),overlay.clone()],..Default::default()};p.validate(30).unwrap();
    assert_eq!(p.active_clips(9).map(|(i,_)|i).collect::<Vec<_>>(),vec![0]);
    assert_eq!(p.active_clips(10).map(|(i,_)|i).collect::<Vec<_>>(),vec![0,1]);
    assert_eq!(p.active_clips(20).map(|(i,_)|i).collect::<Vec<_>>(),vec![0]);
    for x in [200,300,400]{let mut v=overlay.clone();v.rect[0]=x;p.clips.push(v);}
    assert!(p.validate(30).is_err());p.clips.pop();p.validate(30).unwrap();
    // The shared compositor is deterministic: last active opaque clip is on top.
    let mut pixels=vec![0u32;1920*1080];blit_video([0,0,1,1],&[255,0,0,255],&mut pixels).unwrap();blit_video([0,0,1,1],&[0,255,0,255],&mut pixels).unwrap();
    assert_eq!(pixels[0].to_le_bytes(),[0,255,0,255]);
}

#[test]
fn pinned_mouth_and_blink_clock_goldens(){
    assert_eq!(mouth_scale(0,30),1.);assert_eq!(mouth_scale(7,30),1.08);assert_eq!(mouth_scale(15,30),1.1325);
    assert_eq!(mouth_scale(30,30),1.);assert_eq!(mouth_scale(60,60),1.);assert_eq!(mouth_scale(45,90),1.1325);
    let v=blink_events("scene-1",500);assert_eq!(v.iter().map(|(s,e,_)|(*s,*e)).collect::<Vec<_>>(),vec![(93,97),(187,191),(286,290),(368,372),(450,454)]);
    assert!((v[0].2-0.372005351819098).abs()<1e-12);
    assert_eq!(blink_events("scene-1",95),vec![(93,95,v[0].2)]);
}
