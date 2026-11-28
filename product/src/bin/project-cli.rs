use nymi_project::*;
use std::{path::PathBuf,io::{self,Write}};
fn main()->Result<()>{
    let a:Vec<_>=std::env::args_os().collect();
    if a.len()<3{return Err(bad("usage: project-cli demo|check|import|frame project-folder [legacy.json|frame-number]"));}
    let root=PathBuf::from(&a[2]);let mode=a[1].to_str().ok_or_else(||bad("mode"))?;
    if matches!(mode,"demo"|"import")&&root.exists(){return Err(bad("choose a new project folder"));}
    let s=Store::new(root)?;
    match mode{
        "demo"=>{let d=demo(&s)?;s.save(&d)?;}
        "import"=>{let p=a.get(3).ok_or_else(||bad("legacy input"))?;let d=legacy::import(&PathBuf::from(p),&s)?;s.save(&d)?;println!("{}",serde_json::to_string_pretty(&d.unsupported)?);}
        "check"=>{let(d,skipped)=s.recover()?;println!("revision={} duration={} parts={} recovered_skipped={} unsupported={}",d.revision,d.duration,d.parts.len(),skipped,d.unsupported.len());}
        "frame"=>{let f:u32=a.get(3).and_then(|x|x.to_str()).ok_or_else(||bad("frame"))?.parse()?;let(d,_)=s.recover()?;let mut scene=scene::Scene::load(&d,&s)?;let mut pixels=vec![0;1920*1080];scene.render(&d,f,&mut pixels)?;let mut out=io::BufWriter::new(io::stdout().lock());nymi_render_lab::write_words(&mut out,&pixels)?;out.flush()?;}
        _=>return Err(bad("unknown mode"))
    }Ok(())
}
