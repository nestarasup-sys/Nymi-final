use eframe::egui::{self,RichText};
use nymi_project::{self as project,characters::Library,ecosystem::*};
use std::path::PathBuf;
use super::{renderer,RenderRequest,RenderResult};
use std::sync::mpsc::{SyncSender,Receiver};
pub struct EcosystemUi{
    store:Option<WorkspaceStore>,w:Workspace,head:Option<String>,status:String,script:Option<String>,scene:Option<String>,video:Option<String>,sheet:Option<String>,title:String,query:String,section:usize,
    script_draft:Option<Script>,sheet_draft:Option<Sheet>,video_draft:Option<Video>,scene_draft:Option<SceneDoc>,view_sheets:bool,config:bool,script_open:bool,kind:String,
    tx:SyncSender<RenderRequest>,rx:Receiver<RenderResult>,serial:u64,submitted:u64,shown:u64,texture:Option<egui::TextureHandle>, media_tools:Option<PathBuf>, media_frame:u32, media_result:Option<Receiver<(PathBuf,String,Result<(u32,Vec<u8>),String>)>>, media_texture:Option<egui::TextureHandle>,backup_result:Option<Receiver<Result<String,String>>>,studio_actor:Option<String>,studio_tool:usize,
}
impl EcosystemUi{
    pub fn new()->Self{let(tx,rx)=renderer();Self{store:None,w:Workspace::default(),head:None,status:"Biblioteca não aberta".into(),script:None,scene:None,video:None,sheet:None,title:String::new(),query:String::new(),section:0,script_draft:None,sheet_draft:None,video_draft:None,scene_draft:None,view_sheets:false,config:false,script_open:false,kind:"background".into(),tx,rx,serial:1,submitted:0,shown:0,texture:None,media_tools:None,media_frame:0,media_result:None,media_texture:None,backup_result:None,studio_actor:None,studio_tool:0}}
    pub fn ensure(&mut self,root:&std::path::Path,l:&Library){
        if self.store.as_ref().is_some_and(|s|s.assets.root==root){return;}
        let result=(||->project::Result<_>{let s=WorkspaceStore::open(root.to_owned())?;let(w,h,n)=s.load(l)?;Ok((s,w,h,n))})();
        match result{Ok((s,w,h,n))=>{self.store=Some(s);self.w=w;self.head=h;self.status=format!("Workspace aberto • {n} gerações ignoradas");self.script=None;self.scene=None;self.video=None;self.sheet=None;self.script_draft=None;self.scene_draft=None;self.sheet_draft=None;self.video_draft=None;self.refresh();},Err(e)=>{self.store=None;self.status=e.to_string();}}
    }
    pub fn smoke_setup(&mut self,l:&Library)->project::Result<()>{
        let c=l.selected.clone().ok_or_else(||project::bad("smoke cast"))?;
        let mut script=String::new();let mut scene=String::new();
        if !self.commit(l,|w,s|{
            script=w.create_script("Roteiro sintético".into(),vec![c.clone()])?;
            scene=w.create_scene("Studio sintético".into())?;
            w.add_actor_baked(&scene,l,&c,s)?;
            let section=Section{id:"opening".into(),title:"Abertura".into(),timeline:"unspecified".into(),blocks:vec![Line{id:"line-1".into(),character_id:c.clone(),kind:"fala".into(),expression:"idle".into(),text_portuguese:"Olá".into(),text_english:"Hello".into(),start_at:Some(1.),duration_seconds:Some(2.)}],..Default::default()};
            w.scripts.get_mut(&script).unwrap().opening=Some(section);
            w.sheets.insert(c.clone(),Sheet{character_id:c.clone(),character_name:"Personagem sintético".into(),personality:"Calma".into(),..Default::default()});Ok(())
        }){return Err(project::bad(&self.status));}
        self.script=Some(script.clone());self.scene=Some(scene.clone());self.script_draft=self.w.scripts.get(&script).cloned();self.scene_draft=self.w.scenes.get(&scene).cloned();self.refresh();Ok(())
    }
    pub fn smoke_done(&mut self,l:&Library)->project::Result<bool>{
        if self.shown!=self.serial||self.texture.is_none(){return Ok(false);}
        let s=self.store.as_ref().ok_or_else(||project::bad("workspace smoke"))?;
        let(w,_,_)=s.load(l)?;if w!=self.w{return Err(project::bad("workspace roundtrip"));}
        let target=project::Store::new(s.assets.root.join("production-smoke"))?;
        let d=self.production(l,&target)?;if d.duration!=90||target.recover()?.0!=d{return Err(project::bad("production smoke"));}
        std::fs::write(target.root.join("ecosystem-smoke.ok"),"roteiro, ficha, studio, render, reabertura e plano de 90 quadros")?;Ok(true)
    }
    pub fn dirty(&self)->bool{
        self.script_draft.as_ref().is_some_and(|x|self.w.scripts.get(&x.id)!=Some(x))||
        self.sheet_draft.as_ref().is_some_and(|x|self.w.sheets.get(&x.character_id)!=Some(x))||
        self.video_draft.as_ref().is_some_and(|x|self.w.videos.get(&x.id)!=Some(x))||
        self.scene_draft.as_ref().is_some_and(|x|self.w.scenes.get(&x.id)!=Some(x))
    }
    pub fn flush(&mut self,l:&Library)->bool{
        if !self.dirty(){return true;}
        let (a,b,c,d)=(self.script_draft.clone(),self.sheet_draft.clone(),self.video_draft.clone(),self.scene_draft.clone());
        self.commit(l,|w,_|{if let Some(a)=a{w.scripts.insert(a.id.clone(),a);}if let Some(b)=b{w.sheets.insert(b.character_id.clone(),b);}if let Some(c)=c{w.videos.insert(c.id.clone(),c);}if let Some(d)=d{w.scenes.insert(d.id.clone(),d);}Ok(())})
    }
    fn refresh(&mut self){self.serial=self.serial.saturating_add(1);}
    fn commit(&mut self,l:&Library,f:impl FnOnce(&mut Workspace,&project::Store)->project::Result<()>)->bool{
        let Some(s)=&self.store else{return false};let mut w=self.w.clone();
        match f(&mut w,&s.assets).and_then(|_|s.save(&mut w,l,self.head.as_deref())){
            Ok(h)=>{self.head=Some(h);self.w=w;self.status="Salvo".into();self.refresh();true},Err(e)=>{self.status=e.to_string();false}
        }
    }
    pub fn show(&mut self,ctx:&egui::Context,area:usize,l:&Library){
        egui::TopBottomPanel::bottom("ecosystem-status").show(ctx,|ui|{ui.horizontal(|ui|{ui.label(&self.status);if self.dirty(){ui.label("• Alterações não salvas");}if ui.button("Salvar").clicked(){self.flush(l);}});});
        if self.store.is_none(){egui::CentralPanel::default().show(ctx,|ui|{ui.label("Abra uma biblioteca válida em Customizar.");});return;}
        match area{1=>self.roteiros(ctx,l),3=>self.videos(ctx,l),4=>self.studio(ctx,l),5=>self.images(ctx,l),6=>self.logs(ctx,l),_=>{}}
    }
    fn roteiros(&mut self,ctx:&egui::Context,l:&Library){
        egui::TopBottomPanel::top("roteiros-tabs").show(ctx,|ui|{ui.horizontal(|ui|{
            if ui.selectable_label(!self.view_sheets&&!self.config,"Roteiros").clicked()&&self.flush(l){self.view_sheets=false;self.config=false;self.script_open=false;}
            if ui.selectable_label(self.view_sheets,"Ficha dos personagens").clicked()&&self.flush(l){self.view_sheets=true;self.config=false;}
            if ui.selectable_label(self.config,"Configurações").clicked()&&self.flush(l){self.config=true;self.view_sheets=false;}
            if self.script_open&&!self.view_sheets&&!self.config&&ui.button("Voltar aos roteiros").clicked()&&self.flush(l){self.script_open=false;}
            if !self.view_sheets&&!self.config{
                ui.text_edit_singleline(&mut self.title);
                if ui.button("+ Novo roteiro").clicked()&&self.flush(l){let name=self.title.clone();let mut id=String::new();if self.commit(l,|w,_|{id=w.create_script(name,vec![])?;Ok(())}){self.script=Some(id.clone());self.script_draft=self.w.scripts.get(&id).cloned();self.script_open=true;}}
                if ui.button("Importar documento Nymi").clicked()&&self.flush(l){if let Some(p)=rfd::FileDialog::new().add_filter("JSON",&["json"]).pick_file(){let mut id=String::new();if self.commit(l,|w,s|{id=import_native_script(w,s,l,&p)?;Ok(())}){self.script=Some(id.clone());self.script_draft=self.w.scripts.get(&id).cloned();self.script_open=true;}}}
                if ui.button("Importar JSON React (conversão parcial)").clicked()&&self.flush(l){if let Some(p)=rfd::FileDialog::new().add_filter("JSON",&["json"]).pick_file(){let mut id=String::new();if self.commit(l,|w,s|{id=import_react(w,s,l,&p)?;Ok(())}){self.script=Some(id.clone());self.script_draft=self.w.scripts.get(&id).cloned();self.script_open=true;}}}
            }
        });});
        if self.config{egui::CentralPanel::default().show(ctx,|ui|{ui.heading("Configurações");ui.label("Gerenciamento de GIFs, logs de exportação e pacotes de roteiro ainda pendentes.");});return;}
        if !self.view_sheets&&!self.script_open{
            egui::CentralPanel::default().show(ctx,|ui|{
                ui.heading("Roteiros");ui.add(egui::TextEdit::singleline(&mut self.query).hint_text("Buscar roteiro…"));ui.label("Selecione um projeto para abrir o workspace.");
                let rows=self.w.scripts.values().filter(|s|s.title.to_lowercase().contains(&self.query.to_lowercase())).cloned().collect::<Vec<_>>();
                egui::ScrollArea::vertical().show(ui,|ui|{ui.horizontal_wrapped(|ui|for s in rows{
                    egui::Frame::group(ui.style()).fill(egui::Color32::WHITE).corner_radius(10).show(ui,|ui|{
                        ui.set_width(320.);ui.label(egui::RichText::new(&s.video_title).color(egui::Color32::from_rgb(111,90,128)));
                        let colors=[[220,236,255],[255,227,236],[226,244,223],[255,240,207],[233,225,255],[217,242,239]];
                        let index=s.id.bytes().fold(0usize,|n,b|n.wrapping_mul(31).wrapping_add(b as usize))%colors.len();let c=colors[index];
                        egui::Frame::new().fill(egui::Color32::from_rgb(c[0],c[1],c[2])).corner_radius(8).inner_margin(7).show(ui,|ui|{
                            ui.set_min_size(egui::vec2(300.,78.));ui.horizontal_wrapped(|ui|for id in &s.character_ids{ui.label(l.characters.get(id).map_or(id.as_str(),|c|c.name.as_str()));});
                        });
                        ui.label(egui::RichText::new(&s.title).strong());ui.label(format!("{} TikTok(s) · {} personagem(ns)",s.tiktoks.len(),s.character_ids.len()));
                        if ui.button("Abrir roteiro").clicked()&&self.flush(l){self.script=Some(s.id.clone());self.script_draft=Some(s.clone());self.section=0;self.script_open=true;}
                    });
                });});
            });return;
        }
        if self.view_sheets{
            egui::SidePanel::left("sheet-list").exact_width(306.).show(ctx,|ui|{ui.heading("Personagens");for c in l.characters.values().filter(|c|!c.archived){
                if ui.selectable_label(self.sheet.as_ref()==Some(&c.id),&c.name).clicked()&&self.flush(l){self.sheet=Some(c.id.clone());self.sheet_draft=Some(self.w.sheets.get(&c.id).cloned().unwrap_or_else(||Sheet{character_id:c.id.clone(),character_name:c.name.clone(),..Default::default()}));}
            }});
            egui::CentralPanel::default().show(ctx,|ui|{let Some(s)=self.sheet_draft.as_mut()else{ui.label("Selecione um personagem.");return;};
                ui.heading(&s.character_name);egui::ScrollArea::vertical().show(ui,|ui|{
                    for(label,v)in[("Personalidade",&mut s.personality),("História",&mut s.backstory),("Relação com Fyn",&mut s.fyn_relationship),("Estilo de fala",&mut s.speaking_style),("Regras adicionais",&mut s.additional_rules)]{ui.label(label);ui.add(egui::TextEdit::multiline(v).desired_width(f32::INFINITY).desired_rows(3));}
                    ui.heading("Relacionamentos");for r in &mut s.relationships{egui::ComboBox::from_id_salt(&r.id).selected_text(l.characters.get(&r.target_character_id).map_or("Personagem",|c|c.name.as_str())).show_ui(ui,|ui|for c in l.characters.values().filter(|c|c.id!=s.character_id){ui.selectable_value(&mut r.target_character_id,c.id.clone(),&c.name);});ui.text_edit_multiline(&mut r.description);}
                    if ui.button("+ Relação").clicked(){if let Some(c)=l.characters.values().find(|c|c.id!=s.character_id&&!s.relationships.iter().any(|r|r.target_character_id==c.id)){s.relationships.push(Relationship{id:format!("rel-{}",s.relationships.len()+1),target_character_id:c.id.clone(),description:String::new()});}}
                });});return;
        }
        egui::SidePanel::left("script-list").exact_width(306.).show(ctx,|ui|{
            ui.heading("Roteiros");let rows=self.w.scripts.values().map(|s|(s.id.clone(),s.title.clone())).collect::<Vec<_>>();
            for (id,name) in rows{if ui.selectable_label(self.script.as_ref()==Some(&id),name).clicked()&&self.flush(l){self.script=Some(id.clone());self.script_draft=self.w.scripts.get(&id).cloned();self.script_open=true;self.section=0;}}
            if let Some(id)=self.script.clone(){
                if ui.button("Duplicar").clicked()&&self.flush(l){let mut new_id=String::new();if self.commit(l,|w,_|{let mut s=w.scripts[&id].clone();new_id=w.id("script")?;s.id=new_id.clone();s.title.push_str(" (cópia)");w.scripts.insert(new_id.clone(),s);Ok(())}){self.script=Some(new_id.clone());self.script_draft=self.w.scripts.get(&new_id).cloned();}}
                if ui.button("Exportar documento Nymi").clicked()&&self.flush(l){if let Some(p)=rfd::FileDialog::new().set_file_name("roteiro-nymi.json").save_file(){self.status=match export_script(&self.w,&id).and_then(|b|write_new(&p,&b)){Ok(())=>"Exportado".into(),Err(e)=>e.to_string()};}}
                 if self.w.scripts.get(&id).is_some_and(|s|s.portable_source.is_some())&&ui.button("Exportar JSON React original").clicked()&&self.flush(l){
                     if let(Some(store),Some(path))=(&self.store,rfd::FileDialog::new().set_file_name("roteiro-react-original.json").save_file()){
                         self.status=match export_portable_original(&self.w,&store.assets,&id).and_then(|b|write_new(&path,&b)){Ok(())=>"Original preservado exportado (sem edições Nymi)".into(),Err(e)=>e.to_string()};
                     }
                 }
                if ui.button("Excluir roteiro").clicked()&&confirm("Excluir roteiro da lista?")&&self.flush(l){if self.commit(l,|w,_|{w.scripts.remove(&id);Ok(())}){self.script=None;self.script_draft=None;self.script_open=false;}}
            }
        });
        egui::CentralPanel::default().show(ctx,|ui|{let Some(s)=self.script_draft.as_mut()else{ui.label("Crie ou selecione um roteiro.");return;};
            if !s.portable_warnings.is_empty(){ui.group(|ui|{ui.label("Importação parcial — produção bloqueada até conversão das capacidades abaixo. O JSON original é preservado.");for warning in &s.portable_warnings{ui.label(warning);}});}
            egui::ScrollArea::vertical().show(ui,|ui|{
                ui.heading("Roteiro");ui.text_edit_singleline(&mut s.title);ui.label("Título do vídeo");ui.text_edit_singleline(&mut s.video_title);
                ui.collapsing("Elenco",|ui|{for c in l.characters.values().filter(|c|!c.archived){let mut has=s.character_ids.contains(&c.id);if ui.checkbox(&mut has,&c.name).changed(){if has{s.character_ids.push(c.id.clone());}else{s.character_ids.retain(|id|id!=&c.id);}}}});
                ui.horizontal_wrapped(|ui|{if s.opening.is_some(){ui.selectable_value(&mut self.section,0,"Abertura");}else if ui.button("+ Abertura").clicked(){s.opening=Some(Section{id:"opening".into(),title:"Abertura".into(),timeline:"unspecified".into(),..Default::default()});self.section=0;}
                    for(i,sec)in s.tiktoks.iter().enumerate(){ui.selectable_value(&mut self.section,i+1,&sec.title);}
                    if ui.button("+ TikTok").clicked(){let n=s.tiktoks.len()+1;s.tiktoks.push(Section{id:format!("tiktok-{n}"),title:format!("TikTok {n}"),timeline:"unspecified".into(),..Default::default()});self.section=n;}
                });
                let cast=s.character_ids.clone();
                let sec=if self.section==0{s.opening.as_mut()}else{s.tiktoks.get_mut(self.section-1)};
                if let Some(sec)=sec{ui.text_edit_singleline(&mut sec.title);ui.label("Descrição");ui.text_edit_multiline(&mut sec.description);ui.label("Contexto adicional");ui.text_edit_multiline(&mut sec.additional_context);
                    egui::ComboBox::from_id_salt("script-video").selected_text(sec.video_id.as_ref().and_then(|id|self.w.videos.get(id)).map_or("Sem vídeo",|v|v.name.as_str())).show_ui(ui,|ui|{
                        ui.selectable_value(&mut sec.video_id,None,"Sem vídeo");for v in self.w.videos.values(){ui.selectable_value(&mut sec.video_id,Some(v.id.clone()),&v.name);}
                    });let mut remove=None;
                    for (i,line) in sec.blocks.iter_mut().enumerate(){ui.group(|ui|{
                        ui.horizontal(|ui|{egui::ComboBox::from_id_salt(("line",&line.id)).selected_text(l.characters.get(&line.character_id).map_or("Personagem",|c|c.name.as_str())).show_ui(ui,|ui|for id in &cast{ui.selectable_value(&mut line.character_id,id.clone(),l.characters.get(id).map_or(id.as_str(),|c|c.name.as_str()));});
                            ui.selectable_value(&mut line.kind,"fala".into(),"Fala");ui.selectable_value(&mut line.kind,"pensamento".into(),"Pensamento");if ui.button("Excluir").clicked(){remove=Some(i);}});
                        ui.label("Expressão");ui.text_edit_singleline(&mut line.expression);ui.label("Português");ui.text_edit_multiline(&mut line.text_portuguese);ui.label("English");ui.text_edit_multiline(&mut line.text_english);
                        let mut timed=line.start_at.is_some();if ui.checkbox(&mut timed,"Início explícito (s)").changed(){line.start_at=if timed{Some(0.)}else{None};}if let Some(t)=&mut line.start_at{ui.add(egui::DragValue::new(t).range(0.0..=33333.0));}let mut dur=line.duration_seconds.unwrap_or(3.);if ui.add(egui::DragValue::new(&mut dur).range(0.034..=120.).prefix("Duração ").suffix(" s")).changed(){line.duration_seconds=Some(dur);}
                    });}
                    if let Some(i)=remove{sec.blocks.remove(i);}
                    if ui.button("+ Fala").clicked(){if let Some(c)=cast.first(){let mut i=sec.blocks.len()+1;while sec.blocks.iter().any(|b|b.id==format!("{}-line-{i}",sec.id)){i+=1;}sec.blocks.push(Line{id:format!("{}-line-{i}",sec.id),character_id:c.clone(),kind:"fala".into(),expression:String::new(),text_portuguese:String::new(),text_english:String::new(),start_at:None,duration_seconds:None});}}
                }
            });
        });
    }
    fn videos(&mut self,ctx:&egui::Context,l:&Library){
        if let Some(result)=self.media_result.as_ref().and_then(|r|r.try_recv().ok()){self.media_result=None;let(root,id,result)=result;
            if self.store.as_ref().is_some_and(|s|s.assets.root==root)&&self.video.as_ref()==Some(&id){
                match result{Ok((duration,bytes))=>{if let Some(v)=self.video_draft.as_mut(){v.duration_frames=Some(duration);}let im=egui::ColorImage::from_rgba_unmultiplied([640,360],&bytes);self.media_texture=Some(ctx.load_texture("video-preview",im,egui::TextureOptions::LINEAR));self.status="Duração medida e quadro decodificado • salvar metadados".into();},Err(e)=>self.status=e}
            }
        }
        if self.media_result.is_some(){ctx.request_repaint_after(std::time::Duration::from_millis(100));}

        egui::TopBottomPanel::top("video-top").show(ctx,|ui|{ui.horizontal(|ui|{
            ui.heading("Base de vídeos");ui.text_edit_singleline(&mut self.query);if ui.button("Selecionar ffprobe.exe").clicked(){self.media_tools=rfd::FileDialog::new().add_filter("Executável",&["exe"]).pick_file();}
            if ui.button("Importar vídeo").clicked()&&self.flush(l){if let Some(p)=rfd::FileDialog::new().add_filter("Vídeo",&["mp4","webm","mov","m4v"]).pick_file(){let mut id=String::new();if self.commit(l,|w,s|{id=w.import_video(s,&p)?;Ok(())}){self.video=Some(id.clone());self.video_draft=self.w.videos.get(&id).cloned();self.media_texture=None;self.media_frame=0;}}}
        });});
        egui::SidePanel::left("video-list").exact_width(300.).show(ctx,|ui|{ui.heading("Categorias");ui.text_edit_singleline(&mut self.title);
            if ui.button("+ Categoria").clicked()&&self.flush(l){let name=self.title.clone();self.commit(l,|w,_|{let id=w.id("category")?;w.categories.insert(id.clone(),Category{id,name,color:"#8661ca".into()});Ok(())});}
            let cats=self.w.categories.values().cloned().collect::<Vec<_>>();for cat in cats{ui.horizontal(|ui|{ui.label(&cat.name);if ui.button("Renomear").clicked()&&self.flush(l){let name=self.title.clone();self.commit(l,|w,_|{w.categories.get_mut(&cat.id).unwrap().name=name;Ok(())});}if ui.button("×").clicked()&&confirm("Remover categoria?")&&self.flush(l){if self.commit(l,|w,_|{w.remove_category(&cat.id);Ok(())}){self.video_draft=self.video.as_ref().and_then(|id|self.w.videos.get(id)).cloned();}}});}
            ui.separator();let rows=self.w.videos.values().filter(|v|v.name.to_lowercase().contains(&self.query.to_lowercase())).map(|v|(v.id.clone(),v.name.clone())).collect::<Vec<_>>();
            for (id,name) in rows{if ui.selectable_label(self.video.as_ref()==Some(&id),name).clicked()&&self.flush(l){self.video=Some(id.clone());self.video_draft=self.w.videos.get(&id).cloned();}}
        });
        egui::CentralPanel::default().show(ctx,|ui|{
            let mut delete=None;let mut decode=None;
            if let Some(v)=self.video_draft.as_mut(){ui.heading("Detalhes");ui.text_edit_singleline(&mut v.name);ui.label(format!("{} bytes • {}",v.size,v.file_name));
                ui.label("Duração em quadros (medida ou preenchida manualmente)");let mut f=v.duration_frames.unwrap_or(0);if ui.add(egui::DragValue::new(&mut f).range(0..=project::MAX_FRAMES)).changed(){v.duration_frames=if f==0{None}else{Some(f)};}
                let mut n=v.video_number.unwrap_or(0);if ui.add(egui::DragValue::new(&mut n).range(0..=500).prefix("Número ")).changed(){v.video_number=if n==0{None}else{Some(n)};}
                egui::ComboBox::from_id_salt("category").selected_text(v.category_id.as_ref().and_then(|id|self.w.categories.get(id)).map_or("Sem categoria",|c|c.name.as_str())).show_ui(ui,|ui|{ui.selectable_value(&mut v.category_id,None,"Sem categoria");for c in self.w.categories.values(){ui.selectable_value(&mut v.category_id,Some(c.id.clone()),&c.name);}});
                egui::ComboBox::from_id_salt("timeline").selected_text(&v.timeline).show_ui(ui,|ui|for x in ["unspecified","past","present","future"]{ui.selectable_value(&mut v.timeline,x.into(),x);});
                ui.label("Descrição");ui.text_edit_multiline(&mut v.description);ui.label("Contexto adicional");ui.text_edit_multiline(&mut v.additional_context);
                ui.add(egui::DragValue::new(&mut self.media_frame).range(0..=v.duration_frames.unwrap_or(1).saturating_sub(1)).prefix("Quadro "));if ui.add_enabled(self.media_result.is_none()&&self.media_tools.is_some(),egui::Button::new("Medir e visualizar quadro")).clicked(){decode=Some((v.id.clone(),v.file_name.clone()));}
                if let Some(t)=&self.media_texture{ui.add(egui::Image::new((t.id(),egui::vec2(480.,270.))));}
                if ui.button("Remover do catálogo").clicked()&&confirm("Remover referência do catálogo? Arquivo mantido para recuperação."){delete=Some(v.id.clone());}
            }else{ui.label("Selecione um vídeo.");}
            if let Some((id,file))=decode{if let(Some(s),Some(probe))=(&self.store,&self.media_tools){let root=s.assets.root.clone();let path=root.join("videos").join(file);let probe=probe.clone();let ffmpeg=probe.with_file_name("ffmpeg.exe");let frame=self.media_frame;let(tx,rx)=std::sync::mpsc::channel();self.media_result=Some(rx);
                std::thread::spawn(move||{let result=(||->project::Result<_>{let duration=project::media_probe::duration_frames(&probe,&path)?;let bytes=project::media_probe::preview(&ffmpeg,&path,frame.min(duration-1))?;Ok((duration,bytes))})().map_err(|e|e.to_string());let _=tx.send((root,id,result));});self.status="Decodificando quadro…".into();}}
            if let Some(id)=delete{if self.flush(l)&&self.commit(l,|w,_|w.remove_video(&id)){self.video=None;self.video_draft=None;}}
        });
    }
    fn images(&mut self,ctx:&egui::Context,l:&Library){
        egui::CentralPanel::default().show(ctx,|ui|{ui.heading("Biblioteca V6");
            ui.horizontal(|ui|{ui.selectable_value(&mut self.kind,"background".into(),"Fundos");ui.selectable_value(&mut self.kind,"object".into(),"Objetos");ui.selectable_value(&mut self.kind,"gif".into(),"GIF (referência, animação pendente)");if ui.button("Importar imagem").clicked()&&self.flush(l){if let Some(p)=rfd::FileDialog::new().add_filter("Imagem",&["png","jpg","jpeg","webp"]).pick_file(){let kind=self.kind.clone();self.commit(l,|w,s|{w.import_image(s,&p,kind)?;Ok(())});}}});
            egui::ScrollArea::vertical().show(ui,|ui|for a in self.w.images.values().filter(|a|a.kind==self.kind){ui.group(|ui|{ui.label(&a.name);ui.label(&a.id);});});
        });
    }
    fn studio(&mut self,ctx:&egui::Context,l:&Library){
        egui::TopBottomPanel::top("studio-header").show(ctx,|ui|{ui.horizontal(|ui|{ui.heading("Studio");ui.text_edit_singleline(&mut self.title);if ui.button("+ Novo Studio").clicked()&&self.flush(l){let title=self.title.clone();let mut id=String::new();if self.commit(l,|w,_|{id=w.create_scene(title)?;Ok(())}){self.scene=Some(id.clone());self.scene_draft=self.w.scenes.get(&id).cloned();self.refresh();}}
            if ui.button("Print PNG").clicked()&&self.flush(l){if let(Some(id),Some(s))=(self.scene.as_ref(),self.store.as_ref()){if let Some(path)=rfd::FileDialog::new().set_file_name("studio.png").save_file(){self.status=match print_scene(&self.w,id,&s.assets,&path){Ok(())=>"PNG salvo".into(),Err(e)=>e.to_string()};}}}
        });});
        egui::SidePanel::left("studio-tools").exact_width(276.).show(ctx,|ui|{
            ui.horizontal(|ui|{ui.label(RichText::new("Studio").strong());if ui.button("Salvar").clicked(){self.flush(l);}});
            egui::ComboBox::from_id_salt("studio-project-list").selected_text(self.scene.as_ref().and_then(|id|self.w.scenes.get(id)).map_or("Selecionar projeto",|s|s.title.as_str())).show_ui(ui,|ui|{
                let rows=self.w.scenes.values().map(|s|(s.id.clone(),s.title.clone())).collect::<Vec<_>>();
                for(id,title)in rows{if ui.selectable_label(self.scene.as_ref()==Some(&id),title).clicked()&&self.flush(l){self.scene=Some(id.clone());self.scene_draft=self.w.scenes.get(&id).cloned();self.studio_actor=None;self.refresh();}}
            });
            ui.add_space(10.);
            egui::Grid::new("studio-tools-grid").num_columns(2).spacing([8.,8.]).show(ui,|ui|{
                for(i,name)in ["FUNDO","OBJETOS","NARRADOR","FALA","PENSAMENTO"].iter().enumerate(){
                    let fill=if self.studio_tool==i+1{egui::Color32::from_rgb(251,221,234)}else{egui::Color32::from_rgb(255,249,252)};
                    if ui.add_sized([120.,70.],egui::Button::new(egui::RichText::new(*name).strong().color(egui::Color32::from_rgb(139,64,96))).fill(fill).corner_radius(12).stroke(egui::Stroke::new(1.,egui::Color32::from_rgb(241,173,199)))).clicked(){
                        self.studio_tool=i+1;
                        if i>=2{if let Some(s)=self.scene_draft.as_mut(){let mut n=s.captions.len()+1;while s.captions.iter().any(|c|c.id==format!("caption-{n}")){n+=1;}
                            let kind=["narrador","fala","pensamento"][i-2];s.captions.push(Caption{id:format!("caption-{n}"),kind:kind.into(),text:"Texto".into(),english:String::new(),character_id:None,x:960.,y:if i==2{160.}else{920.},width:800.,height:150.});self.refresh();}}
                    }if i%2==1{ui.end_row();}
                }
            });
            ui.separator();
            let mut changed=false;
            if self.studio_tool==1{if let Some(s)=self.scene_draft.as_mut(){
                let mut c=egui::Color32::from_rgba_unmultiplied(s.background as u8,(s.background>>8)as u8,(s.background>>16)as u8,255);if ui.color_edit_button_srgba(&mut c).changed(){s.background=u32::from_le_bytes(c.to_array());changed=true;}
                egui::ComboBox::from_id_salt("studio-bg").selected_text(s.background_asset.as_ref().and_then(|id|self.w.images.get(id)).map_or("Cor de fundo",|a|a.name.as_str())).show_ui(ui,|ui|{changed|=ui.selectable_value(&mut s.background_asset,None,"Cor de fundo").changed();for a in self.w.images.values().filter(|a|a.kind=="background"){changed|=ui.selectable_value(&mut s.background_asset,Some(a.id.clone()),&a.name).changed();}});
            }}
            if self.studio_tool==2{if let Some(id)=self.scene.clone(){
                let images=self.w.images.values().filter(|a|a.kind=="object").cloned().collect::<Vec<_>>();for a in images{if ui.button(format!("+ {}",a.name)).clicked()&&self.flush(l){if self.commit(l,|w,_|add_object(w,&id,&a.id)){self.scene_draft=self.w.scenes.get(&id).cloned();}}}
                if let Some(s)=self.scene_draft.as_mut(){for p in &mut s.objects{ui.collapsing(&p.name,|ui|{if let Some(k)=p.keys.first_mut(){changed|=ui.add(egui::DragValue::new(&mut k.x).prefix("X ")).changed();changed|=ui.add(egui::DragValue::new(&mut k.y).prefix("Y ")).changed();changed|=ui.add(egui::DragValue::new(&mut k.rotation).prefix("Rotação ")).changed();}});}}
            }}
            if self.studio_tool>=3{if let Some(s)=self.scene_draft.as_mut(){egui::ScrollArea::vertical().show(ui,|ui|{
                let mut remove=None;for(i,c)in s.captions.iter_mut().enumerate(){ui.group(|ui|{
                    ui.horizontal(|ui|{ui.label(&c.kind);if ui.button("×").clicked(){remove=Some(i);}});
                    changed|=ui.text_edit_multiline(&mut c.text).changed();ui.label("English");changed|=ui.text_edit_multiline(&mut c.english).changed();
                    for (label,value) in [("X",&mut c.x),("Y",&mut c.y),("Largura",&mut c.width),("Altura",&mut c.height)]{changed|=ui.add(egui::DragValue::new(value).prefix(label)).changed();}
                });}if let Some(i)=remove{s.captions.remove(i);changed=true;}
            });}}
            if changed{self.refresh();}
        });
        egui::SidePanel::right("studio-roster").exact_width(276.).show(ctx,|ui|{
            let count=self.scene_draft.as_ref().map_or(0,|s|s.actors.len());
            ui.horizontal(|ui|{ui.heading("Elenco");ui.label(format!("{count} na cena"));});
            if let Some(id)=self.scene.clone(){ui.collapsing("+ Adicionar",|ui|for c in l.characters.values().filter(|c|!c.archived){if ui.button(&c.name).clicked()&&self.flush(l){let mut actor=String::new();if self.commit(l,|w,s|{actor=w.add_actor_baked(&id,l,&c.id,s)?;Ok(())}){self.scene_draft=self.w.scenes.get(&id).cloned();self.studio_actor=Some(actor);}}});}
            ui.separator();ui.label("NA CENA");
            let rows=self.scene_draft.as_ref().map(|s|s.actors.iter().map(|a|(a.id.clone(),a.link.character_id.clone())).collect::<Vec<_>>()).unwrap_or_default();
            let mut remove=None;for(id,character)in rows{ui.horizontal(|ui|{
                if ui.selectable_label(self.studio_actor.as_ref()==Some(&id),l.characters.get(&character).map_or("Personagem",|c|c.name.as_str())).clicked(){self.studio_actor=Some(id.clone());}
                if ui.button("×").clicked(){remove=Some(id);}
            });}if let Some(id)=remove{if let Some(s)=self.scene_draft.as_mut(){s.actors.retain(|a|a.id!=id);}if self.studio_actor.as_ref()==Some(&id){self.studio_actor=None;}self.refresh();}
        });
        self.pump_scene(ctx);
        let mut preview_rect=None;
        egui::CentralPanel::default().show(ctx,|ui|{if let Some(t)=&self.texture{
            let w=ui.available_width().min(ui.available_height()*16./9.).max(80.);ui.add_space(12.);let r=ui.add(egui::Image::new((t.id(),egui::vec2(w,w*9./16.))));preview_rect=Some(r.rect);
        }else{ui.label("Prévia Studio");}});
        if let(Some(rect),Some(id))=(preview_rect,self.studio_actor.clone()){
            let mut changed=false;
            let mut close=false;
            if let Some(a)=self.scene_draft.as_mut().and_then(|s|s.actors.iter_mut().find(|a|a.id==id)){
                egui::Area::new(egui::Id::new("studio-overlay-inspector")).fixed_pos(egui::pos2((rect.right()-194.).max(rect.left()),rect.top()+4.)).order(egui::Order::Foreground).show(ctx,|ui|{
                    egui::Frame::new().fill(egui::Color32::from_rgb(255,249,252)).corner_radius(8).inner_margin(6).stroke(egui::Stroke::new(1.,egui::Color32::from_rgb(238,218,231))).show(ui,|ui|{
                        ui.set_width(180.);ui.horizontal(|ui|{ui.label(egui::RichText::new("Editor").strong());ui.label("Custom");if ui.button("×").clicked(){close=true;}});
                        ui.label("Presets");ui.label(l.characters.get(&a.link.character_id).map_or("Personagem",|c|c.name.as_str()));
                        egui::ScrollArea::vertical().max_height((rect.height()-58.).max(65.)).show(ui,|ui|{
                            changed|=ui.add(egui::Slider::new(&mut a.x,-960.0..=960.).text("X")).changed();
                            changed|=ui.add(egui::Slider::new(&mut a.y,-540.0..=540.).text("Y")).changed();
                            changed|=ui.add(egui::Slider::new(&mut a.scale,0.1..=3.).text("Scale")).changed();
                            changed|=ui.checkbox(&mut a.flip,"Espelhar").changed();
                        });
                    });
                });
            }if changed{self.refresh();}if close{self.studio_actor=None;}
        }
    }
    fn pump_scene(&mut self,ctx:&egui::Context){
        while let Ok(r)=self.rx.try_recv(){if r.serial==self.serial{self.shown=r.serial;match r.pixels{Ok(b)=>{let im=egui::ColorImage::from_rgba_premultiplied([1920,1080],&b);if let Some(t)=&mut self.texture{t.set(im,egui::TextureOptions::LINEAR)}else{self.texture=Some(ctx.load_texture("studio-scene",im,egui::TextureOptions::LINEAR));}},Err(e)=>self.status=e}}}
        if self.submitted!=self.serial{if let(Some(s),Some(store))=(&self.scene_draft,&self.store){match s.document(&self.w,1).and_then(|d|Ok((d,project::audiovisual::studio_plan(&s.captions,1)?))){Ok((doc,plan))=>{if self.tx.try_send(RenderRequest{serial:self.serial,doc,store:store.assets.clone(),frame:0,gpu:false,hair:None,ffmpeg:None,av_override:Some(plan)}).is_ok(){self.submitted=self.serial;}},Err(e)=>{self.status=e.to_string();self.submitted=self.serial;self.shown=self.serial;}}}else{self.texture=None;self.submitted=self.serial;self.shown=self.serial;}}
        if self.shown!=self.serial{ctx.request_repaint_after(std::time::Duration::from_millis(16));}
    }
    fn logs(&mut self,ctx:&egui::Context,l:&Library){
        if let Some(r)=self.backup_result.as_ref().and_then(|r|r.try_recv().ok()){self.backup_result=None;self.status=match r{Ok(s)=>s,Err(e)=>e};}
        if self.backup_result.is_some(){ctx.request_repaint_after(std::time::Duration::from_millis(100));}
        egui::CentralPanel::default().show(ctx,|ui|{
            ui.heading("Logs Dev");ui.label(format!("Revisão {} • {} roteiros • {} cenas • {} vídeos",self.w.revision,self.w.scripts.len(),self.w.scenes.len(),self.w.videos.len()));
            if ui.button("Verificar integridade").clicked(){if let Some(s)=&self.store{self.status=match self.w.validate(&s.assets,l){Ok(())=>"Manifesto e referências válidos".into(),Err(e)=>e.to_string()};}}
            ui.separator();ui.heading("Backup local");
            ui.label("Cópia verificada da biblioteca atual. Não inclui projetos externos à raiz. Restauração sempre em pasta nova.");
            ui.add_enabled_ui(self.backup_result.is_none(),|ui|{
                if ui.button("Criar backup").clicked()&&self.flush(l){if let Some(s)=&self.store{if let Some(parent)=rfd::FileDialog::new().set_title("Pasta de destino do backup").pick_folder(){let root=s.assets.root.clone();let dest=unique_folder(&parent,"Nymi-Backup");self.backup_job(move||project::backup::create(&root,&dest));}}}
                if ui.button("Verificar backup").clicked(){if let Some(p)=rfd::FileDialog::new().pick_folder(){self.backup_job(move||project::backup::verify(&p));}}
                if ui.button("Restaurar em nova pasta").clicked(){if let Some(p)=rfd::FileDialog::new().set_title("Selecione backup").pick_folder(){if let Some(parent)=rfd::FileDialog::new().set_title("Destino novo").pick_folder(){let dest=unique_folder(&parent,"Nymi-Restaurado");self.backup_job(move||project::backup::restore(&p,&dest));}}}
            });
            if self.backup_result.is_some(){ui.spinner();ui.label("Verificação SHA-256 em andamento");}
        });
    }
    fn backup_job(&mut self,job:impl FnOnce()->project::Result<project::backup::Manifest>+Send+'static){
        let(tx,rx)=std::sync::mpsc::channel();self.backup_result=Some(rx);self.status="Operação de backup em andamento".into();
        std::thread::spawn(move||{let r=job().map(|m|format!("Verificado: {} arquivos • {} bytes",m.files.len(),m.bytes)).map_err(|e|e.to_string());let _=tx.send(r);});
    }
    pub fn production(&mut self,l:&Library,target:&project::Store)->project::Result<project::Document>{
        if !self.flush(l){return Err(project::bad("Salvamento do workspace falhou"));}
        let script=self.script.as_ref().ok_or_else(||project::bad("Selecione um roteiro"))?;let scene=self.scene.as_ref().ok_or_else(||project::bad("Selecione um Studio"))?;
        let p=plan(&self.w,script,scene)?;let s=self.store.as_ref().ok_or_else(||project::bad("workspace"))?;materialize(&self.w,&p,&s.assets,target)
    }
}
fn confirm(text:&str)->bool{rfd::MessageDialog::new().set_title("Confirmar").set_description(text).set_buttons(rfd::MessageButtons::YesNo).show()==rfd::MessageDialogResult::Yes}
fn write_new(path:&std::path::Path,b:&[u8])->project::Result<()>{use std::io::Write;let mut f=std::fs::OpenOptions::new().create_new(true).write(true).open(path)?;f.write_all(b)?;f.sync_all()?;Ok(())}
fn print_scene(w:&Workspace,id:&str,s:&project::Store,p:&std::path::Path)->project::Result<()>{
    let scene=w.scenes.get(id).ok_or_else(||project::bad("scene"))?;
    let d=scene.document(w,1)?;let mut r=project::scene::Scene::load(&d,s)?;let mut pixels=vec![0;1920*1080];r.render(&d,0,&mut pixels)?;let plan=project::audiovisual::studio_plan(&scene.captions,1)?;project::audiovisual::Overlay::new().draw(&plan,0,&mut pixels)?;
    project::write_rgba_png(p,1920,1080,&pixels)
}

fn unique_folder(parent:&std::path::Path,prefix:&str)->PathBuf{let mut i=1;loop{let p=parent.join(format!("{prefix}-{i:03}"));if !p.exists(){return p;}i+=1;}}
