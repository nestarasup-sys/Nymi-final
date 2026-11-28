//! Explicit local FFmpeg tools, bounded subprocess output and timeout. No playback claim.
use crate::*;
use std::{process::{Command,Stdio},time::{Duration,Instant},ffi::OsString,sync::atomic::{AtomicBool,Ordering}};
pub fn run(exe:&Path,args:&[OsString],limit:usize,timeout:Duration)->Result<Vec<u8>>{
    run_cancelable(exe,args,limit,timeout,&AtomicBool::new(false))
}
pub fn run_cancelable(exe:&Path,args:&[OsString],limit:usize,timeout:Duration,cancel:&AtomicBool)->Result<Vec<u8>>{
    if cancel.load(Ordering::Relaxed){return Err(bad("media tool cancelled"));}
    let mut cmd=Command::new(exe);cmd.args(args).stdin(Stdio::null()).stderr(Stdio::null()).stdout(Stdio::piped());
    #[cfg(windows)]{use std::os::windows::process::CommandExt;cmd.creation_flags(0x08000000);}
    let mut child=cmd.spawn()?;let stdout=child.stdout.take().ok_or_else(||bad("media stdout"))?;
    let reader=std::thread::spawn(move||{let mut b=vec![];stdout.take((limit+1)as u64).read_to_end(&mut b).map(|_|b)});
    let start=Instant::now();let status=loop{
        let reason=if cancel.load(Ordering::Relaxed){Some("media tool cancelled")}else if start.elapsed()>=timeout{Some("media tool timeout")}else{None};
        if let Some(reason)=reason{let _=child.kill();let _=child.wait();let _=reader.join();return Err(bad(reason));}
        match child.try_wait(){Ok(Some(s))=>break s,Ok(None)=>{},Err(e)=>{let _=child.kill();let _=child.wait();let _=reader.join();return Err(e.into());}}
        std::thread::sleep(Duration::from_millis(15));
    };
    let b=reader.join().map_err(|_|bad("media reader"))??;if cancel.load(Ordering::Relaxed){return Err(bad("media tool cancelled"));}if !status.success()||b.len()>limit{return Err(bad("media tool failed/output limit"));}Ok(b)
}
pub fn duration_frames(probe:&Path,path:&Path)->Result<u32>{
    let args=[OsString::from("-v"),"error".into(),"-protocol_whitelist".into(),"file,pipe".into(),"-show_entries".into(),"format=duration:stream=codec_type".into(),"-of".into(),"json".into(),path.as_os_str().to_owned()];
    let raw=run(probe,&args,128*1024,Duration::from_secs(15))?;let v:Value=serde_json::from_slice(&raw)?;
    if !v["streams"].as_array().is_some_and(|a|a.iter().any(|s|s["codec_type"]=="video")){return Err(bad("video stream required"));}
    let seconds=v["format"]["duration"].as_str().and_then(|x|x.parse::<f64>().ok()).ok_or_else(||bad("duration unavailable"))?;
    let f=ecosystem::frames(seconds)?;if f==0{return Err(bad("zero duration"));}Ok(f)
}
pub const PREVIEW_W:u32=640;pub const PREVIEW_H:u32=360;
pub fn preview(ffmpeg:&Path,path:&Path,frame:u32)->Result<Vec<u8>>{
    if frame>MAX_FRAMES{return Err(bad("frame bound"));}
    let args=[OsString::from("-v"),"error".into(),"-nostdin".into(),"-protocol_whitelist".into(),"file,pipe".into(),"-ss".into(),format!("{:.9}",f64::from(frame)/30.).into(),"-i".into(),path.as_os_str().to_owned(),"-map".into(),"0:v:0".into(),"-frames:v".into(),"1".into(),"-vf".into(),"scale=640:360:force_original_aspect_ratio=decrease,pad=640:360:(ow-iw)/2:(oh-ih)/2".into(),"-pix_fmt".into(),"rgba".into(),"-f".into(),"rawvideo".into(),"pipe:1".into()];
    let len=(PREVIEW_W*PREVIEW_H*4)as usize;let b=run(ffmpeg,&args,len,Duration::from_secs(20))?;if b.len()!=len{return Err(bad("frame unavailable"));}Ok(b)
}
