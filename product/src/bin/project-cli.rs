use nymi_project::*;
use std::{path::PathBuf,io::{self,Write}};
fn main()->Result<()>{
    let a:Vec<_>=std::env::args_os().collect();
    if a.len()<3{return Err(bad("usage: project-cli demo|check|import|frame project-folder [legacy.json|frame-number]"));}
    let root=PathBuf::from(&a[2]);let mode=a[1].to_str().ok_or_else(||bad("mode"))?;
    if mode=="media-check"{let probe=PathBuf::from(a.get(3).ok_or_else(||bad("ffprobe executable"))?);let frame=a.get(4).and_then(|x|x.to_str()).unwrap_or("0").parse::<u32>()?;let duration=media_probe::duration_frames(&probe,&root)?;let data=media_probe::preview(&probe.with_file_name("ffmpeg.exe"),&root,frame)?;println!("{}",serde_json::json!({"durationFrames":duration,"frame":frame,"bytes":data.len(),"hash":hash(&data)}));return Ok(());}
    if matches!(mode,"demo"|"import")&&root.exists(){return Err(bad("choose a new project folder"));}
    let s=Store::new(root)?;
    match mode{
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
