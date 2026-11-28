use nymi_project::*;
use std::{path::PathBuf,io::{self,Write}};
fn main()->Result<()>{
    let a:Vec<_>=std::env::args_os().collect();
    if a.len()<3{return Err(bad("usage: project-cli demo|check|import|frame project-folder [legacy.json|frame-number]"));}
    let root=PathBuf::from(&a[2]);let mode=a[1].to_str().ok_or_else(||bad("mode"))?;
    if mode=="media-check"{let probe=PathBuf::from(a.get(3).ok_or_else(||bad("ffprobe executable"))?);let frame=a.get(4).and_then(|x|x.to_str()).unwrap_or("0").parse::<u32>()?;let duration=media_probe::duration_frames(&probe,&root)?;let data=media_probe::preview(&probe.with_file_name("ffmpeg.exe"),&root,frame)?;println!("{}",serde_json::json!({"durationFrames":duration,"frame":frame,"bytes":data.len(),"hash":hash(&data)}));return Ok(());}
    if matches!(mode,"backup-create"|"backup-verify"|"backup-restore"){
        let manifest=match mode{"backup-create"=>backup::create(&root,&PathBuf::from(a.get(3).ok_or_else(||bad("new backup destination"))?))?,"backup-verify"=>backup::verify(&root)?,_=>backup::restore(&root,&PathBuf::from(a.get(3).ok_or_else(||bad("new restore destination"))?))?};
        println!("{}",serde_json::to_string_pretty(&manifest)?);return Ok(());
    }
    if matches!(mode,"demo"|"import"|"av-demo"|"av-overlay-demo"|"av-stress-demo")&&root.exists(){return Err(bad("choose a new project folder"));}
    let s=Store::new(root)?;
    match mode{
        "av-stress-demo"=>{
            use nymi_project::{characters::*,ecosystem::*};
            let input=PathBuf::from(a.get(3).ok_or_else(||bad("200-second video source"))?);
            let source=Store::new(s.root.join("fixture-source"))?;let mut l=Library::default();let model=l.publish_model(demo_model(&source)?)?;let c=l.create("Ana".into(),model.clone(),"female".into())?;
            let im=image::RgbaImage::from_fn(32,48,|x,y|image::Rgba([x as u8*7,y as u8*4,120,255]));let mut raw=io::Cursor::new(Vec::new());image::DynamicImage::ImageRgba8(im).write_to(&mut raw,image::ImageFormat::Png)?;
            let hair=l.publish_component(Component{name:"Cabelo".into(),category:"frontHair".into(),model:model.clone(),bone:"head".into(),image:source.put(&raw.into_inner())?,rect:[-120.,-80.,240.,160.],layer:20,transform:Transform::default()})?;
            let mut presets=std::collections::BTreeMap::new();for(mode,color)in [("idle",[240,30,40,255]),("talk",[30,220,50,255]),("blink",[50,40,220,255])]{
                let part=l.publish_component(Component{name:mode.into(),category:"mouth".into(),model:model.clone(),bone:"head".into(),image:solid(&source,color)?,rect:[-30.,40.,60.,30.],layer:30,transform:Transform::default()})?;
                presets.insert(mode.into(),l.publish_face(FacePreset{name:mode.into(),model:model.clone(),components:std::collections::BTreeMap::from([("mouth".into(),part)])})?);
            }
            l.edit(&c,0,|c|{c.equipped.insert("frontHair".into(),hair);c.face_presets=presets;c.face_mode=Some("idle".into());c.hair_settings=Some(hair_motion::Settings::default());})?;
            let mut w=Workspace::default();let sc=w.create_scene("Fixture 200s".into())?;w.add_actor_baked(&sc,&l,&c,&source)?;
            let script=w.create_script("Fixture 200s".into(),vec![c.clone()])?;
            let lines=(0..20).map(|i|Line{id:format!("line-{i}"),character_id:c.clone(),kind:"fala".into(),expression:if i%2==0{"talk".into()}else{"blink".into()},text_portuguese:format!("Cena {i} — Olá!"),text_english:format!("Scene {i} — Hello!"),start_at:Some(f64::from(i)*10.+1.),duration_seconds:Some(2.)}).collect();
            w.scripts.get_mut(&script).unwrap().opening=Some(Section{id:"opening".into(),timeline:"unspecified".into(),scene_end_seconds:Some(200.),blocks:lines,..Default::default()});
            let p=plan(&w,&script,&sc)?;let mut d=materialize(&w,&p,&source,&s)?;let mut av=audiovisual::Plan::from_doc(&d,&s)?;
            av.clips.push(audiovisual::copy_media(&input,&s,0,6000,0,[1120,90,640,360],true)?);
            av.clips.push(audiovisual::copy_media(&input,&s,150,300,30,[1300,180,320,180],false)?);
            av.attach(&mut d,&s)?;d.revision+=1;s.save(&d)?;
            // The materialized project is independent of the construction store.
            std::fs::remove_dir_all(source.root)?;
        }
        "av-demo"|"av-overlay-demo"=>{let video=PathBuf::from(a.get(3).ok_or_else(||bad("video source"))?);let mut d=demo(&s)?;d.duration=60;for p in &mut d.parts{p.end=60;}
            let clip=audiovisual::copy_media(&video,&s,0,60,0,[560,100,800,450],true)?;
            let mut av=audiovisual::Plan{english:false,clips:vec![clip],captions:vec![audiovisual::Caption{start:15,end:45,kind:"fala".into(),pt:"Olá, ação!".into(),en:"Hello!".into(),rect:[360,800,1200,200]}],..Default::default()};if mode=="av-overlay-demo"{av.clips.push(audiovisual::copy_media(&video,&s,15,45,0,[720,180,320,180],false)?);}av.attach(&mut d,&s)?;s.save(&d)?;}
        "av-preview"=>{let exe=PathBuf::from(a.get(3).ok_or_else(||bad("ffmpeg"))?);let f=a.get(4).and_then(|x|x.to_str()).ok_or_else(||bad("frame"))?.parse()?;let(d,_)=s.recover()?;let mut sc=scene::Scene::load(&d,&s)?;let mut pixels=vec![0;1920*1080];sc.render(&d,f,&mut pixels)?;let p=audiovisual::Plan::from_doc(&d,&s)?;export::render_preview(Some(&exe),&s,&p,f,&mut audiovisual::Overlay::new(),&mut pixels)?;let mut out=io::BufWriter::new(io::stdout().lock());nymi_render_lab::write_words(&mut out,&pixels)?;out.flush()?;}
        "export-cancel-test"=>{let exe=PathBuf::from(a.get(3).ok_or_else(||bad("ffmpeg path"))?);let out=PathBuf::from(a.get(4).ok_or_else(||bad("output"))?);let(d,_)=s.recover()?;let c=std::sync::atomic::AtomicBool::new(false);let mut submitted=0;let result=export::run(&d,&s,&exe,&out,export::Options{first:0,end:d.duration,fps:30,codec:export::Codec::OpenH264,backend:export::Backend::Cpu},&c,|i,_|{submitted=i;if i>=2{c.store(true,std::sync::atomic::Ordering::Relaxed);}});if submitted!=2||out.exists()||!matches!(&result,Err(e) if e.to_string().contains("cancelled")){return Err(bad("expected cancellation after two submitted frames, without publication"));}println!("cancel after two submitted frames: no output");}
        "demo"=>{let d=demo(&s)?;s.save(&d)?;}
        "import"=>{let p=a.get(3).ok_or_else(||bad("legacy input"))?;let d=legacy::import(&PathBuf::from(p),&s)?;s.save(&d)?;println!("{}",serde_json::to_string_pretty(&d.unsupported)?);}
        "export"=>{let exe=PathBuf::from(a.get(3).ok_or_else(||bad("ffmpeg path"))?);let out=PathBuf::from(a.get(4).ok_or_else(||bad("output MP4"))?);let(d,_)=s.recover()?;let first=a.get(5).and_then(|x|x.to_str()).unwrap_or("0").parse()?;let end=a.get(6).and_then(|x|x.to_str()).map(str::parse).transpose()?.unwrap_or(d.duration);let fps=a.get(7).and_then(|x|x.to_str()).unwrap_or("30").parse()?;
            let codec=match a.get(8).and_then(|x|x.to_str()).unwrap_or("cpu"){"cpu"=>export::Codec::OpenH264,"amf"=>export::Codec::Amf,_=>return Err(bad("codec"))};
            let backend=match a.get(9).and_then(|x|x.to_str()).unwrap_or("cpu"){"cpu"=>export::Backend::Cpu,"dx12"=>export::Backend::Dx12,_=>return Err(bad("backend"))};
            let r=export::run(&d,&s,&exe,&out,export::Options{first,end,fps,codec,backend},&std::sync::atomic::AtomicBool::new(false),|f,n|{if f==n||f%300==0{eprintln!("rendered {f}/{n}");}})?;println!("{}",serde_json::to_string_pretty(&r)?);}
        "check"=>{let(d,skipped)=s.recover()?;println!("revision={} duration={} parts={} recovered_skipped={} unsupported={}",d.revision,d.duration,d.parts.len(),skipped,d.unsupported.len());}
        #[cfg(feature="gpu")]
        "frame-gpu"=>{
            let f:u32=a.get(3).and_then(|x|x.to_str()).ok_or_else(||bad("frame"))?.parse()?;
            let(d,_)=s.recover()?;let mut scene=scene::Scene::load(&d,&s)?;scene.evaluate(&d,f)?;
            let gpu=pollster::block_on(nymi_render_lab::rig_gpu::Renderer::new(&scene.plan)).map_err(|e|bad(&e.to_string()))?;
            let mut out=io::BufWriter::new(io::stdout().lock());gpu.write_frame(&scene.plan,0,&mut out).map_err(|e|bad(&e.to_string()))?;out.flush()?;
            match nymi_platform_win::rx7600_budget(){Ok(b)=>eprintln!("dxgi_budget_bytes={} process_usage_bytes={} dedicated_bytes={}",b.budget,b.usage,b.dedicated),Err(e)=>eprintln!("DXGI budget unavailable: {e}")}
        }
        "frame"=>{let f:u32=a.get(3).and_then(|x|x.to_str()).ok_or_else(||bad("frame"))?.parse()?;let(d,_)=s.recover()?;let mut scene=scene::Scene::load(&d,&s)?;let mut pixels=vec![0;1920*1080];scene.render(&d,f,&mut pixels)?;let mut out=io::BufWriter::new(io::stdout().lock());nymi_render_lab::write_words(&mut out,&pixels)?;out.flush()?;}
        _=>return Err(bad("unknown mode"))
    }Ok(())
}
