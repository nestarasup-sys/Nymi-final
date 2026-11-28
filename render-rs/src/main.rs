#![forbid(unsafe_code)]
use nymi_render_lab::{Plan, MAX_PLAN_BYTES, write_words, words_bytes};
use std::{error::Error, fs::File, io::{self, BufReader, BufWriter, Write}};
#[cfg(feature="gpu")] mod gpu;
#[cfg(feature="gpu")] use nymi_render_lab::adapter;
#[cfg(feature="gpu")] use nymi_render_lab::rig_gpu;

fn main() -> Result<(),Box<dyn Error>> {
    let args:Vec<_>=std::env::args_os().collect();
    #[cfg(feature="gpu")]
    if args.len()==2 && args[1]=="--adapter-probe"{return adapter::probe();}
    if args.len()<3 { return Err("usage: nymi-render-lab --cpu|--gpu|--rig plan.nmp; --rig-frame plan.nmp frame [command opacity]".into()); }
    if matches!(args[1].to_str(),Some("--rig")|Some("--rig-frame")|Some("--rig-gpu")){
        let file=File::open(&args[2])?;
        if file.metadata()?.len()>MAX_PLAN_BYTES {return Err("plan too large".into());}
        let mut plan=nymi_render_lab::rig::RigPlan::read(BufReader::new(file))?;
        let mut pixels=vec![0;(plan.width*plan.height) as usize];
        let mut output=BufWriter::new(io::stdout().lock());
        if args[1]=="--rig-gpu"{
            #[cfg(feature="gpu")] {
                if args.len()!=3{return Err("unexpected args".into());}
                let renderer=pollster::block_on(rig_gpu::Renderer::new(&plan))?;
                for frame in 0..plan.frames.len(){renderer.write_frame(&plan,frame,&mut output)?;}
            }
            #[cfg(not(feature="gpu"))] return Err("compile with --features gpu".into());
        } else if args[1]=="--rig-frame"{
            if args.len()!=4 && args.len()!=6{return Err("frame [command opacity] required".into());}
            let frame:usize=args[3].to_str().ok_or("frame")?.parse()?;
            if args.len()==6{
                let cmd:usize=args[4].to_str().ok_or("command")?.parse()?;
                let opacity:u32=args[5].to_str().ok_or("opacity")?.parse()?;
                if opacity>255{return Err("opacity limit".into());}
                plan.frames.get_mut(frame).and_then(|f|f.get_mut(cmd)).ok_or("command index")?.opacity=opacity;
            }
            plan.render(frame,&mut pixels)?;write_words(&mut output,&pixels)?;
        } else {
            if args.len()!=3{return Err("unexpected args".into());}
            for frame in 0..plan.frames.len(){plan.render(frame,&mut pixels)?;write_words(&mut output,&pixels)?;}
        }
        output.flush()?;return Ok(());
    }
    if args.len()!=3{return Err("unexpected args".into());}
    let file=File::open(&args[2])?;
    if file.metadata()?.len()>MAX_PLAN_BYTES {return Err("plan too large".into());}
    let plan=Plan::read(BufReader::new(file))?;
    let mut output=BufWriter::new(io::stdout().lock());
    match args[1].to_str() {
        Some("--cpu")|Some("--cpu-full-buffer")=>{
            let mut pixels=vec![0;(plan.width*plan.height) as usize];
            for frame in &plan.frames {plan.cpu_frame(frame,&mut pixels);if args[1]=="--cpu-full-buffer"{output.write_all(&words_bytes(&pixels))?;}else{write_words(&mut output,&pixels)?;}}
        }
        #[cfg(feature="gpu")]
        Some("--gpu")|Some("--gpu-naive")=>{
            let renderer=pollster::block_on(gpu::Renderer::new(&plan))?;
            for frame in &plan.frames {renderer.write_frame(&plan,frame,&mut output,args[1]!="--gpu-naive")?;}
        }
        _=>return Err("unsupported backend (compile with --features gpu for wgpu)".into())
    }
    output.flush()?;
    Ok(())
}
