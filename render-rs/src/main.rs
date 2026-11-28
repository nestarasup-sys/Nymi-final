#![forbid(unsafe_code)]
use nymi_render_lab::{Plan, MAX_PLAN_BYTES, words_bytes};
use std::{error::Error, fs::File, io::{self, BufReader, BufWriter, Write}};
#[cfg(feature="gpu")] mod gpu;

fn main() -> Result<(),Box<dyn Error>> {
    let args:Vec<_>=std::env::args_os().collect();
    if args.len()!=3 { return Err("usage: nymi-render-lab --cpu|--gpu plan.nmp".into()); }
    let file=File::open(&args[2])?;
    if file.metadata()?.len()>MAX_PLAN_BYTES {return Err("plan too large".into());}
    let plan=Plan::read(BufReader::new(file))?;
    let mut output=BufWriter::new(io::stdout().lock());
    match args[1].to_str() {
        Some("--cpu")=>{
            let mut pixels=vec![0;(plan.width*plan.height) as usize];
            for frame in &plan.frames {plan.cpu_frame(frame,&mut pixels);output.write_all(&words_bytes(&pixels))?;}
        }
        #[cfg(feature="gpu")]
        Some("--gpu")=>{
            let renderer=pollster::block_on(gpu::Renderer::new(&plan))?;
            for frame in &plan.frames {renderer.write_frame(&plan,frame,&mut output)?;}
        }
        _=>return Err("unsupported backend (compile with --features gpu for wgpu)".into())
    }
    output.flush()?;
    Ok(())
}
