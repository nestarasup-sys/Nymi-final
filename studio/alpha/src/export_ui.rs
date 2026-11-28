use eframe::egui;
use nymi_project::{self as project,Document,Store,export::{self,Codec,Backend,Options,Report}};
use std::{path::PathBuf,sync::{Arc,atomic::{AtomicBool,AtomicU32,Ordering},mpsc::{self,Receiver}},time::Duration};
struct Job{cancel:Arc<AtomicBool>,done:Receiver<Result<Report,String>>,frames:Arc<AtomicU32>,total:u32}
pub struct ExportUi{pub open:bool,pub ffmpeg:Option<PathBuf>,first:u32,end:u32,fps:u32,codec:Codec,backend:Backend,job:Option<Job>,status:String,last:Option<Report>,revision:Option<(String,u64)>}
impl ExportUi{
    pub fn new()->Self{Self{open:false,ffmpeg:None,first:0,end:0,fps:30,codec:Codec::OpenH264,backend:Backend::Cpu,job:None,status:String::new(),last:None,revision:None}}
    pub fn running(&self)->bool{self.job.is_some()}
    pub fn cancel(&self){if let Some(j)=&self.job{j.cancel.store(true,Ordering::Relaxed);}}
    pub fn show(&mut self,ctx:&egui::Context,d:Option<&Document>,s:Option<&Store>){
        if let Some(r)=self.job.as_ref().and_then(|j|match j.done.try_recv(){Ok(v)=>Some(v),Err(mpsc::TryRecvError::Disconnected)=>Some(Err("Export worker encerrado".into())),_=>None}){
            self.job=None;match r{Ok(r)=>{self.status=format!("Exportação validada • {} quadros • {:.2}s",r.frames,r.wall_ms as f64/1000.);self.last=Some(r);},Err(e)=>self.status=e}
        }
        if self.job.is_some(){ctx.request_repaint_after(Duration::from_millis(100));}
        if !self.open{return;}let mut open=self.open;
        egui::Window::new("Exportar vídeo • Full HD").open(&mut open).resizable(true).show(ctx,|ui|{
            let Some(d)=d else{ui.label("Abra um projeto.");return;};let Some(s)=s else{return;};
            if self.revision.as_ref()!=Some(&(d.id.clone(),d.revision))&&!self.running(){self.revision=Some((d.id.clone(),d.revision));self.first=0;self.end=d.duration;}
            ui.label("1920 × 1080 · H.264 + AAC 48 kHz · BT.709");
            ui.add_enabled_ui(!self.running(),|ui|{
                if ui.button("Selecionar ffmpeg.exe").clicked(){self.ffmpeg=rfd::FileDialog::new().add_filter("FFmpeg",&["exe"]).pick_file();}
                ui.label(if self.ffmpeg.is_some(){"FFmpeg selecionado"}else{"FFmpeg/ffprobe locais necessários"});
                ui.horizontal(|ui|{ui.add(egui::DragValue::new(&mut self.first).range(0..=d.duration-1).prefix("Início "));ui.add(egui::DragValue::new(&mut self.end).range(1..=d.duration).prefix("Fim exclusivo "));if ui.button("Tudo").clicked(){self.first=0;self.end=d.duration;}});
                ui.horizontal(|ui|{ui.selectable_value(&mut self.fps,30,"30 FPS");ui.selectable_value(&mut self.fps,24,"24 FPS");});
                ui.horizontal(|ui|{ui.selectable_value(&mut self.codec,Codec::OpenH264,"CPU / OpenH264");ui.selectable_value(&mut self.codec,Codec::Amf,"AMD AMF (experimental)");});
                ui.horizontal(|ui|{ui.selectable_value(&mut self.backend,Backend::Cpu,"Compositor CPU");ui.label("DX12 via CLI de laboratório");});
                for issue in &d.unsupported{ui.colored_label(egui::Color32::DARK_RED,issue);}
                if ui.add_enabled(d.unsupported.is_empty()&&self.ffmpeg.is_some()&&self.first<self.end,egui::Button::new("Exportar MP4")).clicked(){
                    if let Some(path)=rfd::FileDialog::new().add_filter("MP4",&["mp4"]).set_file_name("nymi.mp4").save_file(){
                        let o=Options{first:self.first,end:self.end,fps:self.fps,codec:self.codec,backend:self.backend};
                        let total=project::audiovisual::output_count(o.first,o.end,o.fps).unwrap_or(1);let doc=d.clone();let store=s.clone();let exe=self.ffmpeg.clone().unwrap();
                        let cancel=Arc::new(AtomicBool::new(false));let frames=Arc::new(AtomicU32::new(0));let(tx,rx)=mpsc::channel();let(c,f)=(cancel.clone(),frames.clone());
                        std::thread::spawn(move||{let r=export::run(&doc,&store,&exe,&path,o,&c,|i,_|f.store(i,Ordering::Relaxed)).map_err(|e|e.to_string());let _=tx.send(r);});
                        self.job=Some(Job{cancel,done:rx,frames,total});self.status="Exportando revisão imutável…".into();self.last=None;
                    }
                }
            });
            if let Some(j)=&self.job{let n=j.frames.load(Ordering::Relaxed);ui.add(egui::ProgressBar::new(n as f32/j.total as f32).text(format!("{n}/{} quadros",j.total)));if ui.button("Cancelar").clicked(){self.cancel();}ui.label("Validação e publicação ocorrem após a renderização.");}
            ui.label(&self.status);if let Some(r)=&self.last{ui.label(format!("{} bytes · {} ms render · {} ms fila",r.output_bytes,r.render_ms,r.write_ms));if ui.button("Copiar SHA-256").clicked(){ctx.copy_text(r.output_sha256.clone());}}
        });self.open=open;
    }
}
