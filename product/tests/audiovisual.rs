use nymi_project::{*,audiovisual::*};
use std::{fs,path::PathBuf,sync::atomic::{AtomicBool,AtomicU64,Ordering}};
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
