#![cfg_attr(target_os="windows", windows_subsystem="windows")]
#![forbid(unsafe_code)]
use eframe::egui;
mod character_ui;
mod ecosystem_ui;
mod export_ui;
use nymi_project::{self as project,Document,Editor,Store,scene::Scene};
use std::{path::PathBuf,sync::mpsc::{self,SyncSender,Receiver},time::{Duration,Instant}};
struct RenderRequest{serial:u64,doc:Document,store:Store,frame:u32,gpu:bool,hair:Option<(project::hair_motion::Settings,u32)>,ffmpeg:Option<PathBuf>,av_override:Option<project::audiovisual::Plan>}
struct RenderResult{serial:u64,pixels:Result<Vec<u8>,String>,ms:f64}
fn renderer()->(SyncSender<RenderRequest>,Receiver<RenderResult>){
    let(tx,rx)=mpsc::sync_channel::<RenderRequest>(1);let(out,results)=mpsc::sync_channel(1);
    std::thread::spawn(move||{
        let mut cache:Option<(PathBuf,Vec<String>,Scene)>=None;
        let mut pixels=vec![0;1920*1080];
        let mut gpu_cache:Option<nymi_render_lab::rig_gpu::Renderer>=None;
        let mut av_cache:Option<(PathBuf,Option<String>,project::audiovisual::Plan,project::audiovisual::Overlay)>=None;
        while let Ok(mut job)=rx.recv(){
            while let Ok(new)=rx.try_recv(){job=new;}
            let start=Instant::now();
            let result=(||->project::Result<Vec<u8>>{
                let images=if let Some((s,f))=&job.hair{project::hair_motion::prepare(&mut job.doc,&job.store,s,*f)?}else{std::collections::BTreeMap::new()};
                let hashes=job.doc.parts.iter().flat_map(|p|std::iter::once(p.asset.clone()).chain(p.mask.clone())).chain(job.doc.legacy_assets.get(project::audiovisual::INDEX).cloned()).collect::<Vec<_>>();
                if !cache.as_ref().is_some_and(|(root,h,_)|root==&job.store.root&&h==&hashes){cache=Some((job.store.root.clone(),hashes,Scene::load_rasters(&job.doc,&job.store,&images)?));gpu_cache=None;}
                let scene=&mut cache.as_mut().unwrap().2;
                let av_hash=job.doc.legacy_assets.get(project::audiovisual::INDEX).cloned();
                if !av_cache.as_ref().is_some_and(|(r,h,_,_)|r==&job.store.root&&h==&av_hash){av_cache=Some((job.store.root.clone(),av_hash,project::audiovisual::Plan::from_doc(&job.doc,&job.store)?,project::audiovisual::Overlay::new()));}
                if job.gpu{
                    scene.evaluate(&job.doc,job.frame)?;
                    if gpu_cache.is_none(){gpu_cache=Some(pollster::block_on(nymi_render_lab::rig_gpu::Renderer::new(&scene.plan)).map_err(|e|project::bad(&e.to_string()))?);}
                    let mut bytes=Vec::with_capacity(1920*1080*4);
                    gpu_cache.as_ref().unwrap().write_frame(&scene.plan,0,&mut bytes).map_err(|e|project::bad(&e.to_string()))?;
                    for(p,b)in pixels.iter_mut().zip(bytes.chunks_exact(4)){*p=u32::from_le_bytes(b.try_into().unwrap());}
                }else{scene.render(&job.doc,job.frame,&mut pixels)?;}
                if let Some(plan)=&job.av_override{project::export::render_preview(job.ffmpeg.as_deref(),&job.store,plan,job.frame,&mut project::audiovisual::Overlay::new(),&mut pixels)?;}else{let(_,_,plan,overlay)=av_cache.as_mut().unwrap();plan.validate(job.doc.duration)?;project::export::render_preview(job.ffmpeg.as_deref(),&job.store,plan,job.frame,overlay,&mut pixels)?;}
                Ok(nymi_render_lab::words_bytes(&pixels))
            })().map_err(|e|e.to_string());
            if out.send(RenderResult{serial:job.serial,pixels:result,ms:start.elapsed().as_secs_f64()*1000.}).is_err(){break;}
        }
    });(tx,results)
}
struct App{
    area:usize,characters:character_ui::CharacterUi,ecosystem:ecosystem_ui::EcosystemUi,ecosystem_smoke:bool, export_ui:export_ui::ExportUi, capture_dir:Option<PathBuf>,capture_stage:usize,capture_wait:bool,
    store:Option<Store>,head:Option<String>,editor:Option<Editor>,frame:u32,selected:Option<String>,texture:Option<egui::TextureHandle>,
    serial:u64,submitted:u64,shown:u64,tx:SyncSender<RenderRequest>,rx:Receiver<RenderResult>,
    gpu:bool,zoom:f32,snap:bool,playing:bool,last_tick:Instant,status:String,ms:f64,smoke:bool,smoke_stage:u8,drag:Option<(String,project::Key)>,
}
impl App{
    fn new(path:Option<PathBuf>,smoke:bool,character_smoke:bool,ecosystem_smoke:bool)->Self{
        let(tx,rx)=renderer();let mut a=Self{area:if ecosystem_smoke{4}else if path.is_some()&&!character_smoke{2}else{0},characters:character_ui::CharacterUi::new(if character_smoke||ecosystem_smoke{path.clone()}else{None}),ecosystem:ecosystem_ui::EcosystemUi::new(),ecosystem_smoke,export_ui:export_ui::ExportUi::new(),capture_dir:if ecosystem_smoke{path.clone()}else{None},capture_stage:0,capture_wait:false,store:None,head:None,editor:None,frame:0,selected:None,texture:None,serial:1,submitted:0,shown:0,tx,rx,gpu:false,zoom:1.,snap:true,playing:false,last_tick:Instant::now(),status:"Crie ou abra um projeto".into(),ms:0.,smoke,smoke_stage:0,drag:None};
        if ecosystem_smoke{a.characters.setup_ecosystem_smoke();let(root,l)=a.characters.context().unwrap();a.ecosystem.ensure(root,l);a.ecosystem.smoke_setup(l).unwrap();}else if !character_smoke{if let Some(p)=path{a.open(p);}}a
    }
    fn capture(&mut self,ctx:&egui::Context){
        if !self.ecosystem_smoke{return;}
        let names=["studio","roteiros","base-videos","biblioteca-v6","logs-dev","customizar","fabricador-dev"];
        if self.capture_stage>=names.len(){return;}
        if self.capture_wait{let image=ctx.input(|i|i.events.iter().find_map(|e|if let egui::Event::Screenshot{image,..}=e{Some(image.clone())}else{None}));if let Some(im)=image{let out=self.capture_dir.as_ref().unwrap().join(format!("{}.png",names[self.capture_stage]));let pixels=im.pixels.iter().map(|p|u32::from_le_bytes(p.to_array())).collect::<Vec<_>>();project::write_rgba_png(&out,im.size[0]as u32,im.size[1]as u32,&pixels).unwrap();self.capture_stage+=1;self.capture_wait=false;if self.capture_stage<names.len(){self.area=[4,1,3,5,6,0,7][self.capture_stage];}}}
        ctx.request_repaint_after(Duration::from_millis(100));
    }
    fn request_capture(&mut self,ctx:&egui::Context){if self.ecosystem_smoke&&!self.capture_wait{self.capture_wait=true;ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));ctx.request_repaint();}}
    fn refresh(&mut self){self.serial=self.serial.saturating_add(1);}
    fn install(&mut self,s:Store,d:Document)->project::Result<()>{
        self.selected=d.parts.iter().find(|p|p.layer>0).or_else(||d.parts.first()).map(|p|p.id.clone());
        self.head=s.head()?;self.editor=Some(Editor::new(d)?);self.store=Some(s);self.frame=0;self.texture=None;self.playing=false;self.drag=None;self.refresh();Ok(())
    }
    fn may_leave(&self)->bool{!self.editor.as_ref().is_some_and(|e|e.dirty)||rfd::MessageDialog::new().set_title("Alterações não salvas").set_description("Descartar alterações e abrir outro projeto?").set_buttons(rfd::MessageButtons::YesNo).show()==rfd::MessageDialogResult::Yes}
    fn open(&mut self,p:PathBuf){
        if !self.may_leave(){return;}
        let result=(||->project::Result<()>{if !p.join("revisions").is_dir(){return Err(project::bad("Pasta de projeto inválida"));}let s=Store::new(p)?;let head=s.head()?;let(d,skipped)=s.recover()?;if s.head()?!=head{return Err(project::bad("Projeto mudou durante abertura; tente novamente"));}self.install(s,d)?;self.head=head;self.status=format!("Projeto aberto • {} gerações inválidas ignoradas",skipped);Ok(())})();if let Err(e)=result{self.status=e.to_string();}
    }
    fn create(&mut self,legacy:Option<PathBuf>){
        if !self.may_leave(){return;}
        let Some(parent)=rfd::FileDialog::new().set_title("Escolha a pasta onde criar um novo projeto").pick_folder()else{return};
        let result=(||->project::Result<()>{let mut i=1;let root=loop{let p=parent.join(format!("Nymi-Projeto-{i:03}"));match std::fs::create_dir(&p){Ok(())=>break p,Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>i+=1,Err(e)=>return Err(e.into())}};
            let s=Store::new(root)?;let d=if let Some(p)=legacy{project::legacy::import(&p,&s)?}else{project::demo(&s)?};s.save(&d)?;self.install(s,d)?;self.status="Novo projeto salvo".into();Ok(())})();if let Err(e)=result{self.status=e.to_string();}
    }
    fn character_scene(&mut self){
        if !self.may_leave(){return;}
        let Some(parent)=rfd::FileDialog::new().set_title("Pasta para cena de teste").pick_folder()else{return};
        let result=(||->project::Result<()>{let mut i=1;let root=loop{let p=parent.join(format!("Nymi-Scene-{i:03}"));match std::fs::create_dir(&p){Ok(())=>break p,Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>i+=1,Err(e)=>return Err(e.into())}};
            let s=Store::new(root)?;let d=self.characters.snapshot(&s)?;s.save(&d)?;self.install(s,d)?;self.status="Snapshot do personagem • origem preservada".into();Ok(())})();if let Err(e)=result{self.status=e.to_string();}
    }
    fn production(&mut self){
        if !self.may_leave(){return;}
        let Some(parent)=rfd::FileDialog::new().set_title("Pasta para produção de teste").pick_folder()else{return};
        let result=(||->project::Result<()>{let mut i=1;let root=loop{let p=parent.join(format!("Nymi-Production-{i:03}"));match std::fs::create_dir(&p){Ok(())=>break p,Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>i+=1,Err(e)=>return Err(e.into())}};
            let s=Store::new(root)?;let(_,l)=self.characters.context().ok_or_else(||project::bad("Biblioteca"))?;let d=self.ecosystem.production(l,&s)?;self.install(s,d)?;self.status="Plano de roteiro salvo • composição audiovisual parcial".into();Ok(())})();if let Err(e)=result{self.status=e.to_string();}
    }
    fn structural(&mut self,cmd:u8){let Some(id)=self.selected.clone()else{return};if let Some(e)=self.editor.as_mut(){let r=match cmd{0=>e.split(&id,self.frame).map(Some),1=>e.duplicate(&id).map(Some),_=>e.delete(&id).map(|_|None)};match r{Ok(id)=>{self.selected=id;self.refresh();},Err(e)=>self.status=e.to_string()}}}
    fn save(&mut self){
        if let(Some(s),Some(e))=(&self.store,&mut self.editor){
            let mut candidate=e.doc.clone();
            if let Some(rev)=self.head.as_ref().and_then(|h|h.get(..20)).and_then(|n|n.parse::<u64>().ok()){
                // Recovered an older generation: publish a new revision, never overwrite the corrupt one.
                if candidate.revision<rev||(e.dirty&&candidate.revision==rev){let Some(next)=rev.checked_add(1)else{self.status="Limite de revisão".into();return;};candidate.revision=next;}
            }
            match s.save_against(&candidate,self.head.as_deref()){Ok(p)=>{e.doc.revision=candidate.revision;self.head=p.file_name().and_then(|x|x.to_str()).map(str::to_owned);e.dirty=false;self.status="Geração salva • original preservado".into()},Err(err)=>self.status=err.to_string()}
        }
    }
    fn history(&mut self,redo:bool){if let Some(e)=self.editor.as_mut(){match if redo{e.redo()}else{e.undo()}{Ok(true)=>self.refresh(),Ok(false)=>{},Err(err)=>self.status=err.to_string()}}}
    fn edit(&mut self,id:&str,f:impl FnOnce(&mut project::Part)){if let Some(e)=self.editor.as_mut(){match e.edit(id,f){Ok(())=>self.refresh(),Err(err)=>self.status=err.to_string()}}}
    fn set_key(&mut self,id:&str,key:project::Key){if let Some(e)=self.editor.as_mut(){match e.set_key(id,key){Ok(())=>self.refresh(),Err(err)=>self.status=err.to_string()}}}
    fn move_part(&mut self,id:&str,start:u32){if let Some(e)=self.editor.as_mut(){match e.move_part(id,start){Ok(())=>self.refresh(),Err(err)=>self.status=err.to_string()}}}
    fn trim_end(&mut self,id:&str,end:u32){if let Some(e)=self.editor.as_mut(){match e.trim_end(id,end){Ok(())=>self.refresh(),Err(err)=>self.status=err.to_string()}}}
    fn seek(&mut self,f:u32){if let Some(e)=&self.editor{let f=f.min(e.doc.duration-1);if f!=self.frame{self.frame=f;self.refresh();}}}
    fn pump(&mut self,ctx:&egui::Context){
        while let Ok(result)=self.rx.try_recv(){if result.serial==self.serial{
            self.shown=result.serial;self.ms=result.ms;
            match result.pixels{Ok(b)=>{let im=egui::ColorImage::from_rgba_premultiplied([1920,1080],&b);if let Some(t)=self.texture.as_mut(){t.set(im,egui::TextureOptions::LINEAR);}else{self.texture=Some(ctx.load_texture("Nymi canvas",im,egui::TextureOptions::LINEAR));}},Err(e)=>{self.texture=None;self.status=e}}
        }}
        if self.submitted!=self.serial{if let(Some(e),Some(s))=(&self.editor,&self.store){
            let j=RenderRequest{serial:self.serial,doc:e.doc.clone(),store:s.clone(),frame:self.frame,gpu:self.gpu,hair:None,ffmpeg:self.export_ui.ffmpeg.clone(),av_override:None};
            if self.tx.try_send(j).is_ok(){self.submitted=self.serial;}
        }}
        if self.shown!=self.serial&&self.editor.is_some(){ctx.request_repaint_after(Duration::from_millis(16));}
    }
}
impl eframe::App for App{
    fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        let prev=self.export_ui.ffmpeg.clone();self.export_ui.show(ctx,self.editor.as_ref().map(|e|&e.doc),self.store.as_ref());if prev!=self.export_ui.ffmpeg{self.refresh();}
        if self.export_ui.running()&&ctx.input(|i|i.viewport().close_requested()){self.export_ui.cancel();ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);}
        self.capture(ctx);if self.ecosystem_smoke&&self.capture_stage>=7{ctx.send_viewport_cmd(egui::ViewportCommand::Close);self.ecosystem_smoke=false;return;}
        if let Some(target)=character_ui::nav(ctx,self.area){if target!=self.area&&!(self.area==7&&self.characters.draft_pending()){if self.area==2&&self.editor.as_ref().is_some_and(|e|e.dirty){self.save();}let ok=self.characters.context().is_none_or(|(_,l)|self.ecosystem.flush(l));if ok&&!self.editor.as_ref().is_some_and(|e|e.dirty){self.playing=false;self.area=target;}}}
        if self.area==7&&ctx.input(|i|i.viewport().close_requested())&&self.characters.draft_pending(){ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);}
        if self.area==0||self.area==7{self.characters.show(ctx,self.area);self.request_capture(ctx);return;}
        if self.area!=2{
            if let Some((root,l))=self.characters.context(){self.ecosystem.ensure(root,l);if ctx.input(|i|i.viewport().close_requested())&&!self.ecosystem.flush(l){ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);}self.ecosystem.show(ctx,self.area,l);if self.ecosystem_smoke&&!self.capture_wait&&(self.capture_stage>0||self.ecosystem.smoke_done(l).unwrap()){self.request_capture(ctx);}}
            else{egui::CentralPanel::default().show(ctx,|ui|{ui.label("Abra a biblioteca em Customizar.");});}return;
        }
        if ctx.input(|i|i.viewport().close_requested())&&self.editor.as_ref().is_some_and(|e|e.dirty){
            if !self.may_leave(){ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);}
        }
        if ctx.input(|i|i.key_pressed(egui::Key::Escape)){self.drag=None;self.playing=false;}
        if ctx.input(|i|i.modifiers.ctrl&&i.key_pressed(egui::Key::S)){self.save();}
        if !ctx.wants_keyboard_input(){
            if ctx.input(|i|i.modifiers.ctrl&&i.key_pressed(egui::Key::Z)){if self.drag.take().is_none(){let redo=ctx.input(|i|i.modifiers.shift);self.history(redo);}}
            if ctx.input(|i|i.modifiers.ctrl&&i.key_pressed(egui::Key::K)){self.structural(0);}
            if ctx.input(|i|i.modifiers.ctrl&&i.key_pressed(egui::Key::D)){self.structural(1);}
            if ctx.input(|i|i.key_pressed(egui::Key::Delete)){self.structural(2);}
            if ctx.input(|i|i.modifiers.shift&&i.key_pressed(egui::Key::Z)){self.zoom=1.;}
            if ctx.input(|i|i.modifiers.ctrl&&i.key_pressed(egui::Key::Y)){self.history(true);}
            if ctx.input(|i|i.key_pressed(egui::Key::Space)){self.playing=!self.playing;self.last_tick=Instant::now();}
            if ctx.input(|i|i.key_pressed(egui::Key::S)&&!i.modifiers.ctrl){self.snap=!self.snap;}
        }
        if self.playing{let elapsed=self.last_tick.elapsed().as_secs_f64();let advance=(elapsed*30.)as u32;if advance>0{self.last_tick+=Duration::from_secs_f64(advance as f64/30.);self.seek(self.frame.saturating_add(advance));}ctx.request_repaint_after(Duration::from_millis(10));}
        self.pump(ctx);

        egui::TopBottomPanel::top("header").show(ctx,|ui|{ui.horizontal_wrapped(|ui|{
            ui.heading("NYMI");ui.label("ALPHA 04");ui.separator();
            if ui.button("Novo exemplo").clicked(){self.create(None);}if ui.button("Exportar Full HD").clicked(){self.export_ui.open=true;}if ui.button("Roteiro → cena (teste)").clicked(){self.production();}if ui.button("Cena de personagem (teste)").clicked(){self.character_scene();}
            if ui.button("Abrir projeto").clicked(){if let Some(p)=rfd::FileDialog::new().pick_folder(){self.open(p);}}
            if ui.button("Importar V6 JSON").clicked(){if let Some(p)=rfd::FileDialog::new().add_filter("JSON",&["json"]).pick_file(){self.create(Some(p));}}
            if ui.add_enabled(self.editor.is_some(),egui::Button::new("Salvar")).clicked(){self.save();}
            if ui.button("Desfazer").clicked(){self.history(false);}if ui.button("Refazer").clicked(){self.history(true);}
            ui.separator();
            let mut use_gpu=self.gpu;egui::ComboBox::from_id_salt("backend").selected_text(if use_gpu{"RX 7600 / DX12 (experimental)"}else{"CPU • referência"}).show_ui(ui,|ui|{
                ui.selectable_value(&mut use_gpu,false,"CPU • referência");ui.selectable_value(&mut use_gpu,true,"RX 7600 / DX12 (experimental)");
            });
            if use_gpu!=self.gpu{self.gpu=use_gpu;self.texture=None;self.refresh();}
            ui.label(format!("{:.1} ms • composição + cópia",self.ms));
        });});
        egui::TopBottomPanel::bottom("status").show(ctx,|ui|{ui.label(&self.status);});
        egui::SidePanel::left("layers").default_width(200.).resizable(true).show(ctx,|ui|{
            ui.heading("Cena");if let Some(e)=&self.editor{
                ui.label(&e.doc.title);ui.label(format!("Revisão {}{}",e.doc.revision,if e.dirty{" • alterado"}else{""}));
                for p in &e.doc.parts{if ui.selectable_label(self.selected.as_ref()==Some(&p.id),&p.name).clicked(){self.selected=Some(p.id.clone());}}
                if !e.doc.unsupported.is_empty(){ui.separator();ui.colored_label(egui::Color32::YELLOW,"Importação parcial — não exportar como cena equivalente");for issue in &e.doc.unsupported{ui.label(issue);}}
            }
        });
        egui::SidePanel::right("properties").default_width(230.).resizable(true).show(ctx,|ui|{
            ui.heading("Inspetor");
            let part=self.editor.as_ref().and_then(|e|e.doc.parts.iter().find(|p|Some(&p.id)==self.selected.as_ref())).cloned();
            if let Some(p)=part{let id=p.id.clone();ui.label(&p.name);let mut opacity=p.opacity;let mut key=project::scene::sample(&p,self.frame);
                ui.label(format!("Keyframe {}",key.frame));
                let changed=ui.add(egui::DragValue::new(&mut key.x).prefix("X ").speed(1.)).changed()|ui.add(egui::DragValue::new(&mut key.y).prefix("Y ").speed(1.)).changed()|ui.add(egui::DragValue::new(&mut key.rotation).prefix("Rotação ").speed(0.5)).changed();
                if changed||ui.button("Registrar keyframe").clicked(){self.set_key(&id,key);}
                if ui.add(egui::Slider::new(&mut opacity,0..=255).text("Opacidade")).changed(){self.edit(&id,|p|p.opacity=opacity);}
                ui.separator();ui.label("Intervalo (quadros)");
                let mut start=p.start;let mut end=p.end;
                if ui.add(egui::DragValue::new(&mut start).prefix("Mover início ")).changed(){self.move_part(&id,start);}
                if ui.add(egui::DragValue::new(&mut end).prefix("Final ")).changed(){self.trim_end(&id,end);}
            }
            ui.separator();ui.add(egui::Slider::new(&mut self.zoom,0.25..=2.).text("Zoom"));
        });
        egui::TopBottomPanel::bottom("timeline").default_height(210.).resizable(true).show(ctx,|ui|{
            ui.horizontal(|ui|{
                if ui.button(if self.playing{"Pausar"}else{"Reproduzir"}).clicked(){self.playing=!self.playing;self.last_tick=Instant::now();}
                ui.checkbox(&mut self.snap,"Snap");if ui.button("Dividir").clicked(){self.structural(0);}if ui.button("Duplicar").clicked(){self.structural(1);}if ui.button("Excluir").clicked(){self.structural(2);}ui.label(format!("Quadro {} • {:.2}s",self.frame,self.frame as f64/30.));
            });
            if let Some(e)=&self.editor{
                let duration=e.doc.duration;let tracks=e.doc.tracks.clone();let parts=e.doc.parts.clone();
                let mut f=self.frame;if ui.add(egui::Slider::new(&mut f,0..=duration-1).text("Cursor")).changed(){self.seek(f);}
                egui::ScrollArea::vertical().show(ui,|ui|{for t in tracks{
                    ui.horizontal(|ui|{ui.label(format!("{}{}",t.name,if t.locked{" [lock]"}else{""}));
                        let(w,h)=(ui.available_width().max(100.),24.);
                        let(rect,response)=ui.allocate_exact_size(egui::vec2(w,h),egui::Sense::click());let painter=ui.painter();
                        painter.rect_filled(rect,3.,egui::Color32::from_gray(30));
                        for p in parts.iter().filter(|p|p.track==t.id){let left=rect.left()+w*p.start as f32/duration as f32;let right=rect.left()+w*p.end as f32/duration as f32;
                            let block=egui::Rect::from_min_max(egui::pos2(left,rect.top()+3.),egui::pos2(right.max(left+2.),rect.bottom()-3.));
                            painter.rect_filled(block,3.,if self.selected.as_ref()==Some(&p.id){egui::Color32::from_rgb(95,160,215)}else{egui::Color32::from_rgb(52,91,125)});
                        }
                        let cursor=rect.left()+w*self.frame as f32/duration as f32;painter.line_segment([egui::pos2(cursor,rect.top()),egui::pos2(cursor,rect.bottom())],(2.,egui::Color32::WHITE));
                        if response.clicked(){if let Some(pos)=response.interact_pointer_pos(){let mut f=(((pos.x-rect.left())/w).clamp(0.,1.)*duration as f32)as u32;if self.snap&&!ctx.input(|i|i.modifiers.alt){f=((f+15)/30)*30;}self.seek(f);if let Some(p)=parts.iter().find(|p|p.track==t.id&&p.start<=self.frame&&self.frame<p.end){self.selected=Some(p.id.clone());}}}
                    });
                }});
            }
        });
        egui::CentralPanel::default().show(ctx,|ui|{
            if self.texture.is_none(){ui.centered_and_justified(|ui|{ui.label("Prévia da cena Full HD");});return;}
            let size=ui.available_size();let scale=(size.x/1920.).min(size.y/1080.).max(0.01)*self.zoom;
            let texture=self.texture.as_ref().unwrap();let response=ui.add(egui::Image::new((texture.id(),egui::vec2(1920.*scale,1080.*scale))).sense(egui::Sense::click_and_drag()));
            if response.drag_started(){if let Some(p)=self.editor.as_ref().and_then(|e|e.doc.parts.iter().find(|p|Some(&p.id)==self.selected.as_ref())){self.drag=Some((p.id.clone(),project::scene::sample(p,self.frame)));}}
            if response.drag_stopped(){if let Some((id,mut key))=self.drag.take(){let delta=response.drag_delta()/scale;let snap=self.snap&&!ctx.input(|i|i.modifiers.alt);let a=key.x+delta.x as f64;let b=key.y+delta.y as f64;key.x=if snap{(a/10.).round()*10.}else{a};key.y=if snap{(b/10.).round()*10.}else{b};self.set_key(&id,key);}}
        });
        if self.smoke&&self.shown==self.serial&&self.texture.is_some(){
            if self.smoke_stage==0{let id=self.selected.clone().unwrap();self.seek(30);self.edit(&id,|p|p.opacity=128);self.history(false);self.history(true);self.save();assert!(!self.editor.as_ref().unwrap().dirty);self.smoke_stage=1;}
            else{let(s,e)=(self.store.as_ref().unwrap(),self.editor.as_ref().unwrap());assert_eq!(s.recover().unwrap().0,e.doc);ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
            ctx.request_repaint();
        }
    }
}
fn main()->eframe::Result<()>{
    let mut args=std::env::args_os().skip(1);let path=args.next().map(PathBuf::from);let flags=args.collect::<Vec<_>>();let character_smoke=flags.iter().any(|a|a=="--character-smoke");let ecosystem_smoke=flags.iter().any(|a|a=="--ecosystem-smoke");let smoke=character_smoke||ecosystem_smoke||flags.iter().any(|a|a=="--smoke");
    let diagnostic=if smoke{path.as_ref().map(|p|p.join("gui-smoke.json"))}else{None};
    let mut setup=eframe::egui_wgpu::WgpuSetupCreateNew::default();
    setup.instance_descriptor.backends=eframe::wgpu::Backends::DX12;
    setup.native_adapter_selector=Some(std::sync::Arc::new(move|adapters,surface|{
        let compatible=|a:&eframe::wgpu::Adapter|surface.is_none_or(|s|a.is_surface_supported(s));
        if smoke {
            // CI smoke may use the Windows software adapter; NOT a target GPU test.
            return adapters.iter().find(|a|compatible(a)).cloned().ok_or_else(||"no DX12 smoke adapter".into());
        }
        let mut exact=adapters.iter().filter(|a|{
            let i=a.get_info();compatible(a)&&nymi_render_lab::target::is_target_adapter(&i.name,i.vendor,i.device_type==eframe::wgpu::DeviceType::DiscreteGpu)
        });
        let a=exact.next().cloned().ok_or_else(||"RX 7600 DX12 display adapter unavailable".to_owned())?;
        if exact.next().is_some(){return Err("ambiguous RX 7600 display adapters".into());}Ok(a)
    }));
    let options=eframe::NativeOptions{renderer:eframe::Renderer::Wgpu,wgpu_options:eframe::egui_wgpu::WgpuConfiguration{wgpu_setup:setup.into(),desired_maximum_frame_latency:Some(1),..Default::default()},viewport:egui::ViewportBuilder::default().with_inner_size([1440.,850.]).with_min_inner_size([960.,600.]),..Default::default()};
    let result=eframe::run_native("Nymi Alpha 04",options,Box::new(move|cc|{
        let mut style=(*cc.egui_ctx.style()).clone();style.visuals=egui::Visuals::light();let v=&mut style.visuals;v.panel_fill=egui::Color32::from_rgb(248,245,247);v.window_fill=egui::Color32::WHITE;
        v.selection.bg_fill=egui::Color32::from_rgb(249,216,231);v.selection.stroke=egui::Stroke::new(1.,egui::Color32::from_rgb(160,53,107));
        v.widgets.inactive.weak_bg_fill=egui::Color32::from_rgb(252,236,243);v.widgets.inactive.bg_fill=egui::Color32::from_rgb(252,236,243);v.widgets.inactive.bg_stroke=egui::Stroke::new(1.,egui::Color32::from_rgb(234,210,222));v.widgets.inactive.corner_radius=egui::CornerRadius::same(6);
        v.widgets.hovered.weak_bg_fill=egui::Color32::from_rgb(248,218,233);v.widgets.active.weak_bg_fill=egui::Color32::from_rgb(241,184,211);
        cc.egui_ctx.set_style(style);Ok(Box::new(App::new(path,smoke,character_smoke,ecosystem_smoke)))
    }));
    if let Some(p)=diagnostic{let message=match &result{Ok(())=>String::from("eframe returned success"),Err(e)=>format!("eframe error: {e}")};let _=std::fs::write(p,message);}
    if !smoke{if let Err(e)=&result{rfd::MessageDialog::new().set_title("Nymi — erro de inicialização").set_description(e.to_string()).show();}}
    result
}
