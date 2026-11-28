//! Bounded streaming Full HD export. No unbounded frame cache; no silent fallback.
use crate::{*,audiovisual::{self as av,Plan,Clip,Overlay,WIDTH,HEIGHT}};
use std::{ffi::OsString,process::{Child,Command,Stdio},sync::{atomic::{AtomicBool,Ordering},mpsc::{self,Receiver,SyncSender,TrySendError}},thread::{self,JoinHandle},time::{Duration,Instant}};
const WAIT:Duration=Duration::from_secs(45);
const FRAME_BYTES:usize=(WIDTH*HEIGHT*4)as usize;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum Codec{OpenH264,Amf}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum Backend{Cpu,Dx12}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Options{pub first:u32,pub end:u32,pub fps:u32,pub codec:Codec,pub backend:Backend}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Report{pub version:u32,pub options:Options,pub revision:u64,pub frames:u32,pub audio_samples:u64,pub wall_ms:u64,pub render_ms:u64,pub write_ms:u64,pub reused_frames:u32,pub base_renders:u32,pub output_bytes:u64,pub output_sha256:String,pub codec:String,pub width:u32,pub height:u32,#[serde(default)]pub dxgi_local_peak_bytes:Option<u64>,#[serde(default)]pub dxgi_local_min_budget_bytes:Option<u64>,#[serde(default)]pub dxgi_samples:u32}
fn cancelled(c:&AtomicBool)->Result<()>{if c.load(Ordering::Relaxed){Err(bad("export cancelled"))}else{Ok(())}}
fn cmd(exe:&Path)->Command{let mut c=Command::new(exe);#[cfg(windows)]{use std::os::windows::process::CommandExt;c.creation_flags(0x08000000);}c}
fn kill(c:&mut Child){let _=c.kill();let _=c.wait();}
fn args(values:&[&str])->Vec<OsString>{values.iter().map(OsString::from).collect()}
fn secs(frame:u32)->String{format!("{:.9}",f64::from(frame)/30.)}
fn path_arg(p:&Path)->OsString{p.as_os_str().to_owned()}
fn decode_args(c:&Clip,p:&Path,offset:u32,frames:u32)->Vec<OsString>{
    let mut a=args(&["-v","error","-nostdin","-threads","2","-filter_threads","2","-protocol_whitelist","file,pipe","-ss"]);
    a.push(secs(offset).into());a.push("-i".into());a.push(path_arg(p));
    a.extend(args(&["-map","0:v:0","-an","-sn","-dn","-vf"]));let [_,_,w,h]=c.rect;
    a.push(format!("fps=30,scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1").into());
    a.extend(args(&["-frames:v"]));a.push(frames.to_string().into());a.extend(args(&["-pix_fmt","rgba","-f","rawvideo","pipe:1"]));a
}
pub fn preview_clip(ffmpeg:&Path,s:&Store,c:&Clip,frame:u32)->Result<Vec<u8>>{
    let off=c.source_start.checked_add(frame.checked_sub(c.start).ok_or_else(||bad("clip start"))?).ok_or_else(||bad("clip offset"))?;
    let n=(c.rect[2]*c.rect[3]*4)as usize;let p=av::media_path(s,c)?;let b=media_probe::run(ffmpeg,&decode_args(c,&p,off,1),n,Duration::from_secs(20))?;if b.len()!=n{return Err(bad("video preview frame unavailable"));}Ok(b)
}
struct Decoder{child:Child,rx:Option<Receiver<io::Result<Vec<u8>>>>,reader:Option<JoinHandle<()>>,next:u32}
impl Decoder{
    fn new(exe:&Path,s:&Store,c:&Clip,frame:u32)->Result<Self>{
        let off=c.source_start+frame-c.start;let n=(c.rect[2]*c.rect[3]*4)as usize;let p=av::media_path(s,c)?;
        let mut child=cmd(exe).args(decode_args(c,&p,off,c.end-frame)).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
        let mut stdout=child.stdout.take().unwrap();let(tx,rx)=mpsc::sync_channel(1);
        let reader=thread::spawn(move||loop{let mut b=vec![0;n];let r=stdout.read_exact(&mut b).map(|_|b);let done=r.is_err();if tx.send(r).is_err()||done{break;}});
        Ok(Self{child,rx:Some(rx),reader:Some(reader),next:frame})
    }
    fn frame(&mut self,f:u32,cancel:&AtomicBool)->Result<Vec<u8>>{
        if f<self.next{return Err(bad("decoder seek backwards"));}let start=Instant::now();
        loop{cancelled(cancel)?;if start.elapsed()>WAIT{return Err(bad("video decode timed out"));}
            match self.rx.as_ref().unwrap().recv_timeout(Duration::from_millis(100)){
                Ok(b)=>{let b=b.map_err(|_|bad("video ended before requested frame"))?;let current=self.next;self.next+=1;if current==f{return Ok(b);}}
                Err(mpsc::RecvTimeoutError::Timeout)=>{},Err(_)=>return Err(bad("video decode channel closed"))
            }
        }
    }
}
impl Drop for Decoder{fn drop(&mut self){self.rx.take();kill(&mut self.child);if let Some(t)=self.reader.take(){let _=t.join();}}}
pub fn render_preview(ffmpeg:Option<&Path>,s:&Store,p:&Plan,frame:u32,overlay:&mut Overlay,out:&mut[u32])->Result<()>{
    let active=p.active_clips(frame).collect::<Vec<_>>();if active.len()>av::MAX_ACTIVE_CLIPS{return Err(bad("active video decoder budget"));}
    for (_,c) in active{let exe=ffmpeg.ok_or_else(||bad("select ffmpeg.exe to preview video"))?;let b=preview_clip(exe,s,c,frame)?;av::blit_video(c.rect,&b,out)?;}overlay.draw(p,frame,out)
}
fn audio_stream(probe:&Path,p:&Path,cancel:&AtomicBool)->Result<bool>{
    let mut a=args(&["-v","error","-protocol_whitelist","file,pipe","-select_streams","a:0","-show_entries","stream=codec_type","-of","json"]);a.push(path_arg(p));
    let b=media_probe::run_cancelable(probe,&a,128*1024,Duration::from_secs(15),cancel)?;let v:Value=serde_json::from_slice(&b)?;Ok(v["streams"].as_array().is_some_and(|a|!a.is_empty()))
}
fn encode_args(exe:&Path,s:&Store,p:&Plan,o:&Options,count:u32,samples:u64,tmp:&Path,cancel:&AtomicBool)->Result<Vec<OsString>>{
    let mut a=args(&["-v","error","-nostdin","-n","-filter_threads","2","-filter_complex_threads","2","-f","rawvideo","-pixel_format","rgba","-video_size","1920x1080","-framerate"]);a.push(o.fps.to_string().into());a.extend(args(&["-i","pipe:0"]));
    if p.clips.iter().filter(|c|c.audio&&c.start<o.end&&c.end>o.first).count()>24{return Err(bad("audio input budget; split the export range"));}
    let probe=exe.with_file_name("ffprobe.exe");let mut filters=vec![];let mut labels=vec![];let mut input=1;
    for c in &p.clips{cancelled(cancel)?;let lo=c.start.max(o.first);let hi=c.end.min(o.end);if !c.audio||lo>=hi{continue;}
        let path=av::media_path(s,c)?;if !audio_stream(&probe,&path,cancel)?{continue;}
        let offset=c.source_start+lo-c.start;let start=u64::from(offset)*1600;let end=start+u64::from(hi-lo)*1600;let delay=u64::from(lo-o.first)*1600;
        a.extend(args(&["-threads","2","-protocol_whitelist","file,pipe","-i"]));a.push(path_arg(&path));
        filters.push(format!("[{input}:a:0]aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo,atrim=start_sample={start}:end_sample={end},asetpts=PTS-STARTPTS,adelay={delay}S:all=1[a{input}]"));labels.push(format!("[a{input}]"));input+=1;
    }
    if labels.is_empty(){a.extend(args(&["-f","lavfi","-i","anullsrc=r=48000:cl=stereo"]));labels.push("[1:a:0]".into());}
    let audio=if labels.len()==1{labels[0].clone()}else{let f=format!("{}amix=inputs={}:duration=longest:normalize=0[mix]",labels.join(""),labels.len());filters.push(f);"[mix]".into()};
    filters.push(format!("{audio}apad,atrim=end_sample={samples},asetpts=PTS-STARTPTS[aout]"));
    a.push("-filter_complex".into());a.push(filters.join(";").into());a.extend(args(&["-map","0:v:0","-map","[aout]","-vf","scale=out_color_matrix=bt709:out_range=tv,format=yuv420p","-c:v"]));
    match o.codec{Codec::OpenH264=>a.extend(args(&["libopenh264","-rc_mode","quality","-allow_skip_frames","0","-profile:v","high","-level","4.1"])),Codec::Amf=>a.extend(args(&["h264_amf","-usage","transcoding","-quality","quality","-rc","cbr","-profile:v","high","-level","4.1"]))}
    a.extend(args(&["-b:v","12M","-threads","2","-bf","0","-g"]));a.push((o.fps*2).to_string().into());
    a.extend(args(&["-pix_fmt","yuv420p","-color_range","tv","-colorspace","bt709","-color_primaries","bt709","-color_trc","bt709","-c:a","aac","-b:a","192k","-ar","48000","-ac","2","-frames:v"]));a.push(count.to_string().into());
    a.extend(args(&["-video_track_timescale","30000","-movflags","+faststart","-f","mp4"]));a.push(path_arg(tmp));Ok(a)
}
struct Encoder{child:Child,tx:Option<SyncSender<Arc<Vec<u8>>>>,writer:Option<JoinHandle<io::Result<()>>>,log:Option<JoinHandle<Vec<u8>>>}
impl Encoder{
    fn new(exe:&Path,a:Vec<OsString>)->Result<Self>{
        let mut child=cmd(exe).args(a).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn()?;
        let mut stdin=child.stdin.take().unwrap();let mut stderr=child.stderr.take().unwrap();let(tx,rx)=mpsc::sync_channel::<Arc<Vec<u8>>>(1);
        let writer=thread::spawn(move||{while let Ok(b)=rx.recv(){stdin.write_all(&b)?;}stdin.flush()});
        let log=thread::spawn(move||{let mut tail=vec![];let mut b=[0;4096];while let Ok(n)=stderr.read(&mut b){if n==0{break;}tail.extend_from_slice(&b[..n]);if tail.len()>32768{tail.drain(..tail.len()-32768);}}tail});
        Ok(Self{child,tx:Some(tx),writer:Some(writer),log:Some(log)})
    }
    fn send(&mut self,mut b:Arc<Vec<u8>>,cancel:&AtomicBool)->Result<()>{
        if b.len()!=FRAME_BYTES{return Err(bad("encoder frame bytes"));}let start=Instant::now();loop{cancelled(cancel)?;if start.elapsed()>WAIT{return Err(bad("encoder backpressure timeout"));}
            match self.tx.as_ref().unwrap().try_send(b){Ok(())=>return Ok(()),Err(TrySendError::Full(v))=>{b=v;thread::sleep(Duration::from_millis(5));},Err(TrySendError::Disconnected(_))=>return Err(bad("encoder stdin closed"))}
        }
    }
    fn finish(&mut self,cancel:&AtomicBool)->Result<()>{
        self.tx.take();let start=Instant::now();let status=loop{cancelled(cancel)?;if let Some(s)=self.child.try_wait()?{break s;}if start.elapsed()>WAIT{return Err(bad("encoder finalization timeout"));}thread::sleep(Duration::from_millis(20));};
        let w=self.writer.take().unwrap().join().map_err(|_|bad("encoder writer panic"))?;let l=self.log.take().unwrap().join().map_err(|_|bad("encoder log panic"))?;
        if !status.success(){return Err(bad(&format!("FFmpeg failed: {}",String::from_utf8_lossy(&l))));}w?;Ok(())
    }
}
impl Drop for Encoder{fn drop(&mut self){self.tx.take();kill(&mut self.child);if let Some(t)=self.writer.take(){let _=t.join();}if let Some(t)=self.log.take(){let _=t.join();}}}
fn check_output(probe:&Path,path:&Path,count:u32,fps:u32,samples:u64,cancel:&AtomicBool)->Result<()>{
    let mut a=args(&["-v","error","-protocol_whitelist","file,pipe","-count_frames","-show_entries","stream=codec_type,codec_name,width,height,pix_fmt,nb_read_frames,r_frame_rate,sample_rate,channels,duration,color_space,color_range","-of","json"]);a.push(path_arg(path));
    let b=media_probe::run_cancelable(probe,&a,128*1024,Duration::from_secs(120),cancel)?;let v:Value=serde_json::from_slice(&b)?;
    let streams=v["streams"].as_array().ok_or_else(||bad("export streams"))?;let vi=streams.iter().find(|v|v["codec_type"]=="video").ok_or_else(||bad("video stream"))?;let au=streams.iter().find(|v|v["codec_type"]=="audio").ok_or_else(||bad("audio stream"))?;
    let rate=format!("{fps}/1");let video_duration=f64::from(count)/f64::from(fps);let ad=au["duration"].as_str().and_then(|s|s.parse::<f64>().ok()).ok_or_else(||bad("audio duration"))?;
    let vd=vi["duration"].as_str().and_then(|s|s.parse::<f64>().ok()).ok_or_else(||bad("video duration"))?;
    if vi["codec_name"]!="h264"||vi["width"]!=WIDTH||vi["height"]!=HEIGHT||vi["pix_fmt"]!="yuv420p"||vi["r_frame_rate"]!=rate||vi["nb_read_frames"].as_str().and_then(|s|s.parse::<u32>().ok())!=Some(count)||vi["color_space"]!="bt709"||vi["color_range"]!="tv"||au["codec_name"]!="aac"||au["sample_rate"]!="48000"||au["channels"]!=2||(ad-samples as f64/48000.).abs()>0.055||(vd-video_duration).abs()>0.001{return Err(bad(&format!("export stream mismatch: {v}")));}Ok(())
}
/// Publication occurs only after verified MP4; caller must use a new destination.
pub fn run(d:&Document,s:&Store,exe:&Path,dest:&Path,o:Options,cancel:&AtomicBool,mut progress:impl FnMut(u32,u32))->Result<Report>{
    let start=Instant::now();
    if o.backend==Backend::Dx12&&std::env::var("NYMI_GPU_BACKEND").is_ok_and(|v|v!="dx12"){return Err(bad("DX12 export requires NYMI_GPU_BACKEND=dx12 or unset"));}
    d.validate()?;if !d.unsupported.is_empty(){return Err(bad(&format!("unsupported document: {}",d.unsupported.join("; "))));}
    if o.end>d.duration||dest.extension().and_then(|s|s.to_str()).map(str::to_ascii_lowercase).as_deref()!=Some("mp4")||dest.exists(){return Err(bad("new MP4 destination and valid range required"));}
    let count=av::output_count(o.first,o.end,o.fps)?;let samples=av::audio_samples(count,o.fps)?;let plan=Plan::from_doc(d,s)?;plan.verify_media_cancelable(s,cancel)?;cancelled(cancel)?;
    let parent=dest.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));let mut i=0;
    let stage=loop{let p=parent.join(format!(".nymi-export-{}-{i}",std::process::id()));match fs::create_dir(&p){Ok(())=>break p,Err(e)if e.kind()==io::ErrorKind::AlreadyExists=>i+=1,Err(e)=>return Err(e.into())}};
    struct Cleanup(PathBuf);impl Drop for Cleanup{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}let _clean=Cleanup(stage.clone());let tmp=stage.join("candidate.mp4");
    let mut scene=scene::Scene::load(d,s)?;let mut pixels=vec![0u32;(WIDTH*HEIGHT)as usize];let mut overlay=Overlay::new();
    #[cfg(feature="gpu")]let gpu=if o.backend==Backend::Dx12{scene.evaluate(d,o.first)?;Some(pollster::block_on(nymi_render_lab::rig_gpu::Renderer::new(&scene.plan)).map_err(|e|bad(&e.to_string()))?)}else{None};
    #[cfg(not(feature="gpu"))]if o.backend==Backend::Dx12{return Err(bad("DX12 feature unavailable"));}
    let a=encode_args(exe,s,&plan,&o,count,samples,&tmp,cancel)?;let mut encoder=Encoder::new(exe,a)?;let mut decoders:BTreeMap<usize,Decoder>=BTreeMap::new();let mut render_ms=0u64;let mut write_ms=0u64;let mut reused_frames=0;let mut base_renders=0;
    let mut dxgi_local_peak_bytes:Option<u64>=None;let mut dxgi_local_min_budget_bytes:Option<u64>=None;let mut dxgi_samples=0u32;
    #[cfg(feature="gpu")]let mut gpu_bytes=Vec::with_capacity(if o.backend==Backend::Dx12{FRAME_BYTES}else{0});
    let mut base=vec![0u32;(WIDTH*HEIGHT)as usize];let mut previous:Option<(u32,Vec<nymi_render_lab::rig::Command>)>=None;let mut final_cache:Option<(Vec<usize>,Arc<Vec<u8>>)>=None;
    for i in 0..count{cancelled(cancel)?;let f=av::source_frame(o.first,i,o.fps)?;let before=Instant::now();
        scene.evaluate(d,f)?;
        let changed=previous.as_ref().is_none_or(|(bg,cmds)|*bg!=scene.plan.background||cmds!=&scene.plan.frames[0]);
        if changed{
            #[cfg(feature="gpu")]if let Some(gpu)=&gpu{gpu_bytes.clear();gpu.write_frame(&scene.plan,0,&mut gpu_bytes).map_err(|e|bad(&e.to_string()))?;for(p,v)in base.iter_mut().zip(gpu_bytes.chunks_exact(4)){*p=u32::from_le_bytes(v.try_into().unwrap());}}else{scene.plan.render(0,&mut base)?;}
            #[cfg(not(feature="gpu"))]scene.plan.render(0,&mut base)?;
            previous=Some((scene.plan.background,scene.plan.frames[0].clone()));final_cache=None;base_renders+=1;
        }
        let active=plan.active_clips(f).collect::<Vec<_>>();
        decoders.retain(|id,_|active.iter().any(|(i,_)|i==id));
        let active_text=plan.captions.iter().enumerate().filter(|(_,c)|c.start<=f&&f<c.end).map(|(i,_)|i).collect::<Vec<_>>();
        let b=if active.is_empty()&&final_cache.as_ref().is_some_and(|(text,_)|text==&active_text){reused_frames+=1;final_cache.as_ref().unwrap().1.clone()}
        else{
            pixels.copy_from_slice(&base);
            for &(j,c) in &active{
                if !decoders.contains_key(&j){decoders.insert(j,Decoder::new(exe,s,c,f)?);}
                let b=decoders.get_mut(&j).unwrap().frame(f,cancel)?;av::blit_video(c.rect,&b,&mut pixels)?;
            }
            overlay.draw(&plan,f,&mut pixels)?;let bytes=Arc::new(nymi_render_lab::words_bytes(&pixels));
            if active.is_empty(){final_cache=Some((active_text,bytes.clone()));}else{final_cache=None;}bytes
        };
        render_ms+=before.elapsed().as_millis()as u64;
        let before=Instant::now();encoder.send(b,cancel)?;write_ms+=before.elapsed().as_millis()as u64;progress(i+1,count);
        // In-process DXGI observation, not the FFmpeg child's GPU memory.
        #[cfg(feature="gpu")]
        if i==0||i%300==0||i+1==count{if let Ok(v)=nymi_platform_win::rx7600_budget(){
            dxgi_local_peak_bytes=Some(dxgi_local_peak_bytes.map_or(v.usage,|n|n.max(v.usage)));
            dxgi_local_min_budget_bytes=Some(dxgi_local_min_budget_bytes.map_or(v.budget,|n|n.min(v.budget)));dxgi_samples+=1;
        }}
    }
    drop(decoders);encoder.finish(cancel)?;drop(encoder);cancelled(cancel)?;
    check_output(&exe.with_file_name("ffprobe.exe"),&tmp,count,o.fps,samples,cancel)?;cancelled(cancel)?;
    let(size,sha)=av::digest_file_cancelable(&tmp,cancel)?;OpenOptions::new().write(true).open(&tmp)?.sync_all()?;cancelled(cancel)?;fs::hard_link(&tmp,dest)?;
    Ok(Report{version:1,options:o,revision:d.revision,frames:count,audio_samples:samples,wall_ms:start.elapsed().as_millis()as u64,render_ms,write_ms,reused_frames,base_renders,output_bytes:size,output_sha256:sha,codec:"h264/aac".into(),width:WIDTH,height:HEIGHT,dxgi_local_peak_bytes,dxgi_local_min_budget_bytes,dxgi_samples})
}
