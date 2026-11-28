use super::{renderer,RenderRequest,RenderResult};
use eframe::egui::{self,Color32,RichText};
use nymi_project::{self as project,characters::*};
use std::{path::PathBuf,sync::mpsc::{SyncSender,Receiver},time::{Instant,Duration}};
pub const NAV:[&str;8]=["Customizar","Roteiros","Editor V6","Base de vídeos","Studio","Biblioteca V6","Logs Dev","Fabricador Dev"];
const TABS:[&str;6]=["Modelos","Corpo","Cabeça","Roupas","Outros","Perfil"];
const FAB:[&str;12]=["Modelos Dev","Poses Dev","Roupas Dev","Olhos Dev","Rosto Dev","Preset Expressão Dev","Animador Rosto Dev","Cabeças extra dev","Cabelos Dev","Animação Cabelo Dev","Animador Dev","Design Dev"];
pub fn nav(ctx:&egui::Context,active:usize)->Option<usize>{
    let mut target=None;egui::TopBottomPanel::top("ecosystem-nav").show(ctx,|ui|{
        egui::ScrollArea::horizontal().id_salt("legacy-nav-scroll").auto_shrink([false,true]).show(ui,|ui|{ui.horizontal(|ui|{
            ui.label(RichText::new("Gacha Nymi").size(20.).strong().color(Color32::from_rgb(151,40,101)));ui.add_space(12.);
            for (start,end,bg,ink,accent) in [(0,4,[251,232,241],[99,53,79],[161,52,107]),(4,6,[238,232,251],[78,58,112],[112,72,162]),(6,8,[233,239,247],[53,76,101],[66,104,142])]{
                if start==6{ui.add_space((ui.available_width()-253.).max(0.));}
                egui::Frame::new().fill(Color32::from_rgb(bg[0],bg[1],bg[2])).corner_radius(13).inner_margin(3).show(ui,|ui|{
                    ui.horizontal(|ui|{ui.spacing_mut().item_spacing.x=2.;for i in start..end{
                        let active_color=Color32::from_rgb(accent[0],accent[1],accent[2]);let text=RichText::new(NAV[i]).size(13.).strong().color(Color32::from_rgb(ink[0],ink[1],ink[2]));
                        let r=ui.add_sized([0.,38.],egui::Button::new(text).fill(if active==i{Color32::WHITE}else{Color32::TRANSPARENT}).corner_radius(8));
                        if i==active{ui.painter().line_segment([r.rect.left_bottom()+egui::vec2(9.,-2.),r.rect.right_bottom()+egui::vec2(-9.,-2.)],(2.,active_color));}
                        if r.clicked(){target=Some(i);}
                    }});
                });
            }
        });});
    });target
}
pub struct CharacterUi{
    store:Option<LibraryStore>,library:Library,head:Option<String>,status:String,query:String,name:String,gender:String,tab:usize,fab:usize,
    model_slot:u8,bone:usize,pose_slot:u8,component_category:String,component_name:String,component_x:f64,component_y:f64,component_w:f64,component_h:f64,
    serial:u64,submitted:u64,shown:u64,texture:Option<egui::TextureHandle>,tx:SyncSender<RenderRequest>,rx:Receiver<RenderResult>,
    motion_play:bool,motion_start:Instant,frame:u32,smoke:bool,smoke_phase:u8, draft:Option<(String,Model)>, wardrobe_draft:Option<(String,Wardrobe)>, wardrobe_piece:usize, wardrobe_cut:u32, wardrobe_target:String, palette:[u8;3], hair_draft:Option<(String,u64,project::hair_motion::Settings)>, hair_texture:Option<(String,egui::TextureHandle)>, hair_frame:u32, duplicate_slot:u8, create_open:bool, zoom:f32, thumb_tx:SyncSender<RenderRequest>,thumb_rx:Receiver<RenderResult>,thumb_pending:Option<(String,u64,u64)>,thumb_serial:u64,thumbs:std::collections::BTreeMap<String,(u64,Option<egui::TextureHandle>)>,
}
impl CharacterUi{
    pub fn new(smoke_root:Option<PathBuf>)->Self{
        let(tx,rx)=renderer();let(thumb_tx,thumb_rx)=renderer();let smoke=smoke_root.is_some();
        let mut me=Self{store:None,library:Library::default(),head:None,status:"Abra uma biblioteca Nymi".into(),query:String::new(),name:"Novo personagem".into(),gender:"female".into(),tab:usize::MAX,fab:0,model_slot:1,bone:0,pose_slot:1,component_category:"roupa".into(),component_name:"Componente".into(),component_x:0.,component_y:0.,component_w:120.,component_h:80.,serial:1,submitted:0,shown:0,texture:None,tx,rx,motion_play:false,motion_start:Instant::now(),frame:0,smoke,smoke_phase:0,draft:None,wardrobe_draft:None,wardrobe_piece:0,wardrobe_cut:1,wardrobe_target:String::new(),palette:[180,80,150],hair_draft:None,hair_texture:None,hair_frame:60,duplicate_slot:2,create_open:false,zoom:1.,thumb_tx,thumb_rx,thumb_pending:None,thumb_serial:0,thumbs:std::collections::BTreeMap::new()};
        let root=smoke_root.or_else(||std::env::var_os("LOCALAPPDATA").map(|p|PathBuf::from(p).join("Nymi-next").join("characters")));
        if let Some(root)=root{me.open(root);}me
    }
    pub fn setup_ecosystem_smoke(&mut self){self.smoke=false;self.demo();self.create();assert!(self.selected().is_some());}
    pub fn draft_pending(&self)->bool{self.draft.as_ref().is_some_and(|(id,m)|self.library.models.get(id)!=Some(m))||self.wardrobe_draft.as_ref().is_some_and(|(id,w)|self.library.wardrobe.get(id)!=Some(w))}
    pub fn discard_draft(&mut self){self.draft=None;self.wardrobe_draft=None;}
    pub fn context(&self)->Option<(&std::path::Path,&Library)>{self.store.as_ref().map(|s|(s.assets.root.as_path(),&self.library))}
    fn open(&mut self,root:PathBuf){
        if self.draft_pending(){self.status="Publique ou descarte o rascunho do modelo antes de trocar biblioteca".into();return;}
        let result=(||->project::Result<_>{let s=LibraryStore::open(root)?;let(l,h,skipped)=s.load()?;Ok((s,l,h,skipped))})();
        match result{Ok((s,l,h,skipped))=>{self.store=Some(s);self.library=l;self.draft=None;self.wardrobe_draft=None;self.thumbs.clear();self.thumb_pending=None;self.head=h;self.status=format!("Biblioteca aberta • {skipped} gerações inválidas ignoradas");self.refresh();},Err(e)=>self.status=e.to_string()}
    }
    fn refresh(&mut self){self.serial=self.serial.saturating_add(1);}
    fn commit(&mut self,f:impl FnOnce(&mut Library,&project::Store)->project::Result<()>){
        let Some(s)=&self.store else{return};let mut candidate=self.library.clone();
        match f(&mut candidate,&s.assets).and_then(|_|s.save(&mut candidate,self.head.as_deref())){
            Ok(head)=>{self.head=Some(head);self.library=candidate;self.status="Alterações salvas neste dispositivo".into();self.refresh();}
            Err(e)=>self.status=e.to_string(),
        }
    }
    fn selected(&self)->Option<Character>{self.library.selected.as_ref().and_then(|id|self.library.characters.get(id)).cloned()}
    fn edit(&mut self,c:&Character,f:impl FnOnce(&mut Character)){
        self.commit(|l,_|{if !l.edit(&c.id,c.revision,f)?{return Err(project::bad("Personagem mudou; atualização rejeitada"));}Ok(())})
    }
    fn demo(&mut self){let slot=self.model_slot;self.commit(|l,s|{let mut m=demo_model(s)?;m.slot=slot;l.publish_model(m)?;Ok(())});}
    fn create(&mut self){let name=self.name.clone();let gender=self.gender.clone();let slot=self.model_slot;
        self.commit(|l,_|{let h=l.slots.get(&slot).ok_or_else(||project::bad("Crie ou importe um modelo primeiro"))?.clone();l.create(name,h,gender)?;Ok(())});
    }
    fn pump(&mut self,ctx:&egui::Context){
        while let Ok(r)=self.rx.try_recv(){if r.serial==self.serial{
            self.shown=r.serial;match r.pixels{Ok(b)=>{let im=egui::ColorImage::from_rgba_premultiplied([1920,1080],&b);if let Some(t)=&mut self.texture{t.set(im,egui::TextureOptions::LINEAR)}else{self.texture=Some(ctx.load_texture("character-preview",im,egui::TextureOptions::LINEAR));}},Err(e)=>{self.texture=None;self.status=e}}
        }}
        if self.submitted!=self.serial{
            if let(Some(c),Some(s))=(self.selected(),&self.store){
                match self.library.resolve(&c,self.frame){Ok(doc)=>{let req=RenderRequest{serial:self.serial,doc,store:s.assets.clone(),frame:0,gpu:false,hair:c.hair_settings.clone().map(|s|(s,self.frame)),ffmpeg:None,av_override:None};if self.tx.try_send(req).is_ok(){self.submitted=self.serial;}},Err(e)=>{self.status=e.to_string();self.shown=self.serial;self.submitted=self.serial;self.texture=None;}}
            }else{self.texture=None;self.submitted=self.serial;self.shown=self.serial;}
        }
        if self.shown!=self.serial{ctx.request_repaint_after(Duration::from_millis(16));}
    }
    pub fn snapshot(&self,target:&project::Store)->project::Result<project::Document>{
        let c=self.selected().ok_or_else(||project::bad("Selecione um personagem no Customizar"))?;
        let s=self.store.as_ref().ok_or_else(||project::bad("Biblioteca não aberta"))?;
        scene_snapshot(&self.library,&c.id,&s.assets,target,self.frame)
    }
    pub fn show(&mut self,ctx:&egui::Context,area:usize){
        if self.motion_play&&self.shown==self.serial{let f=(self.motion_start.elapsed().as_secs_f64()*30.)as u32;if f!=self.frame{self.frame=f;self.refresh();}ctx.request_repaint_after(Duration::from_millis(33));}
        self.pump(ctx);self.pump_thumbnails(ctx);
        egui::TopBottomPanel::bottom("character-status").show(ctx,|ui|{ui.horizontal(|ui|{ui.label(&self.status);if ui.button("Abrir biblioteca").clicked(){if let Some(p)=rfd::FileDialog::new().pick_folder(){self.open(p);}}});});
        if area==7{self.fabricator(ctx);}else{
            egui::SidePanel::left("roster").exact_width(218.).show(ctx,|ui|{
                ui.label(RichText::new("SUA COLEÇÃO").strong().color(Color32::from_rgb(145,133,143)));
                let count=self.library.characters.values().filter(|c|!c.archived).count();ui.heading(format!("Personagens  {count}"));
                ui.horizontal(|ui|{
                    if ui.button("Editar").clicked(){if let Some(c)=self.selected(){self.name=c.name;self.tab=5;}}
                    if ui.button("+").clicked(){self.create_open=!self.create_open;}
                    if ui.button("Importar").clicked(){if let Some(p)=rfd::FileDialog::new().add_filter("JSON",&["json"]).pick_file(){self.commit(|l,s|{import_roster(&p,s,l)?;Ok(())});}}
                });
                if self.create_open{ui.group(|ui|{
                    ui.horizontal(|ui|{ui.label("Modelo");ui.add(egui::DragValue::new(&mut self.model_slot).range(1..=10));});ui.text_edit_singleline(&mut self.name);
                    ui.horizontal(|ui|{ui.selectable_value(&mut self.gender,"female".into(),"Feminino");ui.selectable_value(&mut self.gender,"male".into(),"Masculino");});
                    if ui.button("+ Novo personagem").clicked(){self.create();self.create_open=false;}
                });}
                ui.add(egui::TextEdit::singleline(&mut self.query).hint_text("Buscar personagem"));
                let archived=self.library.characters.values().filter(|c|c.archived).cloned().collect::<Vec<_>>();if !archived.is_empty(){ui.collapsing("Arquivados",|ui|for c in archived{if ui.button(format!("Restaurar {}",c.name)).clicked(){self.commit(|l,_|l.restore(&c.id));}});}
                let list=self.library.characters.values().filter(|c|!c.archived&&c.name.to_lowercase().contains(&self.query.to_lowercase())).cloned().collect::<Vec<_>>();
                egui::ScrollArea::vertical().show(ui,|ui|{egui::Grid::new("roster-cards").num_columns(2).spacing([5.,5.]).show(ui,|ui|{
                    for(i,c)in list.iter().enumerate(){
                        let selected=self.library.selected.as_ref()==Some(&c.id);
                        let fill=if selected{Color32::from_rgb(249,221,233)}else{Color32::from_rgb(253,238,244)};
                        let frame=egui::Frame::new().fill(fill).corner_radius(12).inner_margin(5).stroke(egui::Stroke::new(if selected{1.5}else{0.},Color32::from_rgb(216,94,141))).show(ui,|ui|{
                            ui.set_width(88.);ui.vertical_centered(|ui|{
                                if let Some((rev,Some(t)))=self.thumbs.get(&c.id).filter(|(r,_)|*r==c.revision){let _=rev;ui.add(egui::Image::new((t.id(),egui::vec2(56.,56.))));}
                                else{let(r,_)=ui.allocate_exact_size(egui::vec2(56.,56.),egui::Sense::hover());ui.painter().circle_filled(r.center(),26.,Color32::WHITE);ui.painter().text(r.center(),egui::Align2::CENTER_CENTER,c.name.chars().next().unwrap_or('?'),egui::FontId::proportional(24.),Color32::from_rgb(145,77,112));}
                                ui.add(egui::Label::new(RichText::new(&c.name).size(11.).strong()).truncate());
                            });
                        });
                        if ui.is_rect_visible(frame.response.rect){self.queue_thumbnail(c,ctx);}
                        if ui.interact(frame.response.rect,ui.id().with(("char",&c.id)),egui::Sense::click()).clicked(){let id=c.id.clone();self.name=c.name.clone();self.commit(|l,_|{l.selected=Some(id);Ok(())});}
                        if i%2==1{ui.end_row();}
                    }
                });});
            });
            egui::SidePanel::right("character-modules").exact_width(352.).show(ctx,|ui|{
                egui::Frame::new().fill(Color32::from_rgb(188,62,135)).corner_radius(12).stroke(egui::Stroke::new(3.,Color32::from_rgb(77,33,111))).inner_margin(10).show(ui,|ui|{
                    ui.set_min_width(ui.available_width());ui.label(RichText::new("GACHA NYMI").size(19.).strong().color(Color32::WHITE));ui.add_space(12.);
                    ui.vertical_centered(|ui|{ui.label(RichText::new("Seu universo, do seu jeito.").strong().color(Color32::WHITE));ui.label(RichText::new("Crie. Imagine. Compartilhe.").color(Color32::WHITE));});ui.add_space(12.);
                });ui.add_space(8.);
                egui::Frame::new().fill(Color32::from_rgb(105,42,142)).corner_radius(12).stroke(egui::Stroke::new(4.,Color32::from_rgb(73,31,103))).inner_margin(7).show(ui,|ui|{
                egui::Grid::new("customizer-tabs").num_columns(3).spacing([7.,7.]).show(ui,|ui|{for(i,tab)in TABS.iter().enumerate(){
                    let fill=if self.tab==i{Color32::WHITE}else{Color32::from_rgb(173,52,127)};
                    if ui.add_sized([98.,78.],egui::Button::new(RichText::new(*tab).strong().color(if self.tab==i{Color32::from_rgb(150,51,110)}else{Color32::WHITE})).fill(fill).corner_radius(6)).clicked(){self.tab=if self.tab==i{usize::MAX}else{i};}if i%3==2{ui.end_row();}
                }});});
                if self.tab==usize::MAX{return;}
                let Some(c)=self.selected()else{ui.label("Crie um personagem para começar.");return};
                let Some(m)=self.library.models.get(&c.model).cloned()else{return};
                egui::ScrollArea::vertical().show(ui,|ui|{
                    match self.tab{
                        0=>{ui.label(format!("Modelo: {} • revisão fixada",m.name));if c.legacy_source.is_some(){ui.label("Importação parcial: aparência original preservada no manifesto, ainda não convertida.");}ui.label("Pose");if ui.selectable_label(c.pose.is_none(),"Base").clicked(){self.edit(&c,|c|c.pose=None);}
                            for (slot,p) in &m.poses{if ui.selectable_label(c.pose==Some(*slot),format!("{slot:02} • {}",p.name)).clicked(){self.edit(&c,|c|c.pose=Some(*slot));}}
                            if let Some(latest)=self.library.slots.get(&m.slot).filter(|h|*h!=&c.model).cloned(){if ui.button("Atualizar revisão do modelo").clicked(){self.commit(|l,_|{if !l.change_model(&c.id,c.revision,latest)?{return Err(project::bad("revisão obsoleta"));}Ok(())});}}
                        }
                        1=>{for(i,(label,min,max))in [("Escala",50,150),("Cabeça",60,150),("Largura cabeça",60,140),("Altura cabeça",60,140),("Largura",60,140),("Altura",60,140)].into_iter().enumerate(){
                            let mut v=c.proportions[i];ui.horizontal(|ui|{if ui.add(egui::Slider::new(&mut v,min..=max).text(label).suffix("%")).changed(){self.edit(&c,|c|c.proportions[i]=v);}else if ui.button("100").clicked(){self.edit(&c,|c|c.proportions[i]=100);}});
                        }
                        self.bone_controls(ui,&c,&m);}
                        2=>{ui.label("Cabelo · Olhos · Rosto · Extras · Ajustar");self.equipment(ui,&c,&["backHair","rearHair","ponytail","frontHair","ahoge","olhos","rosto","eye-left","eye-right","pupil-left","pupil-right","brow-left","brow-right","nose","mouth","blush","facial-shadow","extras"]);
                            ui.separator();ui.label("Expressão experimental");
                            for mode in ["idle","blink","talk"]{if ui.selectable_label(c.face_mode.as_deref()==Some(mode),mode).clicked(){self.edit(&c,|c|c.face_mode=Some(mode.into()));}
                                let choices=self.library.face_presets.iter().filter(|(_,p)|p.model==c.model).map(|(h,p)|(h.clone(),p.name.clone())).collect::<Vec<_>>();
                                egui::ComboBox::from_id_salt(("preset",mode)).selected_text(c.face_presets.get(mode).and_then(|h|self.library.face_presets.get(h)).map_or("Base",|p|p.name.as_str())).show_ui(ui,|ui|{
                                    if ui.button("Base").clicked(){self.edit(&c,|c|{c.face_presets.remove(mode);});}
                                    for(h,name)in choices{if ui.selectable_label(c.face_presets.get(mode)==Some(&h),name).clicked(){self.edit(&c,|c|{c.face_presets.insert(mode.into(),h);});}}
                                });
                            }
                        }
                        3=>{ui.label("Conjuntos importados • encaixe por proporção");
                            if ui.selectable_label(c.wardrobe.is_none(),"Sem conjunto").clicked(){self.edit(&c,|c|c.wardrobe=None);}
                            let choices=self.library.wardrobe.iter().filter(|(_,w)|w.model==c.model).map(|(h,w)|(h.clone(),w.name.clone())).collect::<Vec<_>>();
                            for (h,name) in choices{if ui.selectable_label(c.wardrobe.as_ref()==Some(&h),name).clicked(){self.edit(&c,|c|c.wardrobe=Some(h));}}
                            self.equipment(ui,&c,&["roupa"]);}
                        4=>{self.bone_controls(ui,&c,&m);}
                        _=>{ui.label(&c.id);ui.text_edit_singleline(&mut self.name);if ui.button("Salvar nome").clicked(){let n=self.name.clone();self.edit(&c,|c|c.name=n);}
                            if ui.button("Duplicar personagem").clicked(){
                                let mut name=c.name.clone();while name.len()+" (cópia)".len()>320{name.pop();}name.push_str(" (cópia)");
                                self.commit(|l,_|{l.duplicate_character(&c.id,c.revision,name)?;Ok(())});
                                if let Some(selected)=self.selected(){self.name=selected.name;}
                            }
                            if ui.button("Arquivar personagem").clicked()&&rfd::MessageDialog::new().set_title("Arquivar").set_description("Remover da coleção ativa? O histórico e as referências serão preservados.").set_buttons(rfd::MessageButtons::YesNo).show()==rfd::MessageDialogResult::Yes{self.commit(|l,_|l.archive(&c.id));}}
                    }
                });
            });
            egui::CentralPanel::default().show(ctx,|ui|{
                ui.horizontal(|ui|{ui.vertical(|ui|{ui.label(RichText::new("CUSTOMIZAR  /  PERSONAGEM").size(11.).strong().color(Color32::from_rgb(135,119,133)));ui.heading(self.selected().map(|c|c.name).unwrap_or_else(||"Crie um personagem".into()));});if ui.button("−").clicked(){self.zoom=(self.zoom/1.15).max(0.5);}if ui.button("+").clicked(){self.zoom=(self.zoom*1.15).min(2.);}if ui.button("Reset").clicked(){self.zoom=1.;}});
                self.preview(ui);
                if let Some(c)=self.selected(){ui.horizontal(|ui|{if ui.button(if self.motion_play{"Pausar"}else{"Animar"}).clicked(){self.motion_play=!self.motion_play;self.motion_start=Instant::now();}
                    let mut f=self.frame.min(c.motion.as_ref().map_or(1,|m|m.frames-1));if ui.add(egui::Slider::new(&mut f,0..=c.motion.as_ref().map_or(1,|m|m.frames-1)).text("Quadro")).changed(){self.frame=f;self.refresh();}
                });}
            });
        }
        if self.smoke{
            if self.smoke_phase==0{self.demo();self.create();let c=self.selected().expect("smoke character");self.edit(&c,|c|c.proportions[1]=120);self.smoke_phase=1;ctx.request_repaint();}
            else if self.shown==self.serial&&self.texture.is_some(){let(s,_,_)=self.store.as_ref().unwrap().load().unwrap();assert_eq!(s,self.library);assert_eq!(s.characters.values().next().unwrap().proportions[1],120);std::fs::write(self.store.as_ref().unwrap().assets.root.join("character-smoke.ok"),"saved and rendered").unwrap();ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
        }
    }
    fn preview(&self,ui:&mut egui::Ui){
        if let Some(t)=&self.texture{let w=ui.available_width().max(50.);let h=(ui.available_height()-45.).max(80.).min(750.);let aspect=w/h;let uv_w=(aspect*1080./1920./self.zoom).min(1.);let uv_h=(1./self.zoom).min(1.);
            let uv=egui::Rect::from_center_size(egui::pos2(0.5,0.5),egui::vec2(uv_w,uv_h));ui.add(egui::Image::new((t.id(),egui::vec2(w,h))).uv(uv));
        }else{ui.label("Prévia do personagem");}
    }
    fn pump_thumbnails(&mut self,ctx:&egui::Context){
        while let Ok(r)=self.thumb_rx.try_recv(){if let Some((id,rev,serial))=self.thumb_pending.clone(){if r.serial==serial{self.thumb_pending=None;let texture=r.pixels.ok().and_then(|b|{
            if b.len()!=1920*1080*4{return None;}let mut small=vec![0u8;64*64*4];for y in 0..64{for x in 0..64{let sx=420+x*1080/64;let sy=y*1080/64;let i=(sy*1920+sx)*4;let j=(y*64+x)*4;small[j..j+4].copy_from_slice(&b[i..i+4]);}}
            Some(ctx.load_texture(format!("thumb-{id}-{rev}"),egui::ColorImage::from_rgba_premultiplied([64,64],&small),egui::TextureOptions::LINEAR))
        });if self.thumbs.len()>=32&&!self.thumbs.contains_key(&id){if let Some(k)=self.thumbs.keys().next().cloned(){self.thumbs.remove(&k);}}self.thumbs.insert(id,(rev,texture));}}}
        if self.thumb_pending.is_some(){ctx.request_repaint_after(Duration::from_millis(50));}
    }
    fn queue_thumbnail(&mut self,c:&Character,ctx:&egui::Context){
        if self.thumb_pending.is_some()||self.thumbs.get(&c.id).is_some_and(|(r,_)|*r==c.revision){return;}let Some(s)=&self.store else{return;};
        if let Ok(doc)=self.library.resolve(c,0){self.thumb_serial=self.thumb_serial.saturating_add(1);let req=RenderRequest{serial:self.thumb_serial,doc,store:s.assets.clone(),frame:0,gpu:false,hair:c.hair_settings.clone().map(|s|(s,0)),ffmpeg:None,av_override:None};
            if self.thumb_tx.try_send(req).is_ok(){self.thumb_pending=Some((c.id.clone(),c.revision,self.thumb_serial));ctx.request_repaint_after(Duration::from_millis(50));}}
    }
    fn equipment(&mut self,ui:&mut egui::Ui,c:&Character,cats:&[&str]){
        for cat in cats{ui.collapsing(*cat,|ui|{
            if ui.selectable_label(!c.equipped.contains_key(*cat),"Nenhum").clicked(){self.edit(c,|c|{c.equipped.remove(*cat);});}
            let choices=self.library.components.iter().filter(|(_,a)|a.category==*cat&&a.model==c.model).map(|(h,a)|(h.clone(),a.name.clone())).collect::<Vec<_>>();
            for (h,name)in choices{if ui.selectable_label(c.equipped.get(*cat)==Some(&h),name).clicked(){self.edit(c,|c|{c.equipped.insert((*cat).into(),h);});}}
        });}
    }
    fn bone_controls(&mut self,ui:&mut egui::Ui,c:&Character,m:&Model){
        self.bone=self.bone.min(m.bones.len().saturating_sub(1));let Some(b)=m.bones.get(self.bone)else{return};
        egui::ComboBox::from_id_salt("bone").selected_text(&b.name).show_ui(ui,|ui|for(i,b)in m.bones.iter().enumerate(){ui.selectable_value(&mut self.bone,i,&b.name);});
        let b=&m.bones[self.bone];let mut o=c.overrides.get(&b.id).cloned().unwrap_or_default();
        let pose=m.poses.get(&c.pose.unwrap_or(0));let pose_bone=pose.and_then(|p|p.bones.as_ref()).and_then(|bones|bones.iter().find(|part|part.id==b.id)).unwrap_or(b);
        let mut t=o.transform.clone().unwrap_or_else(||pose.and_then(|p|p.transforms.get(&b.id)).unwrap_or(&pose_bone.transform).clone());
        let mut changed=ui.add(egui::DragValue::new(&mut t.x).prefix("X ")).changed();changed|=ui.add(egui::DragValue::new(&mut t.y).prefix("Y ")).changed();changed|=ui.add(egui::DragValue::new(&mut t.rotation).prefix("Rotação ")).changed();
        if changed{o.transform=Some(t);}changed|=ui.checkbox(&mut o.hidden,"Ocultar").changed();changed|=ui.add(egui::Slider::new(&mut o.opacity,0..=255).text("Opacidade")).changed();
        if changed{let id=b.id.clone();self.edit(c,|c|{c.overrides.insert(id,o);});}
        if ui.button("Restaurar parte").clicked(){self.edit(c,|c|{c.overrides.remove(&b.id);c.image_overrides.remove(&b.id);});}
        ui.label("Paleta experimental • substitui cinza base #A8A8A8");
        ui.color_edit_button_srgb(&mut self.palette);
        if ui.button("Aplicar cor à parte").clicked(){
            let color=self.palette;let id=b.id.clone();let source=b.image.clone();
            self.commit(|l,s|{let h=recolor(s,&source,[168,168,168],color)?;if !l.edit(&c.id,c.revision,|c|{c.image_overrides.insert(id,h);})?{return Err(project::bad("revisão obsoleta"));}Ok(())});
        }
    }
    fn hair_mesh(&mut self,ui:&mut egui::Ui,ctx:&egui::Context,model:&str){
        use project::hair_motion as hair;
        ui.label("Malha de cabelo 24×32 • 120 Hz • prévia isolada");
        let Some(c)=self.selected().filter(|c|c.model==model)else{ui.label("Selecione um personagem desta revisão.");return};
        let mut s=self.hair_draft.as_ref().filter(|(id,r,_)|id==&c.id&&*r==c.revision).map(|(_,_,s)|s.clone()).or(c.hair_settings.clone()).unwrap_or_default();
        ui.checkbox(&mut s.enabled,"Ativar");for(label,value,min,max)in[("Vento",&mut s.wind,-100.,100.),("Rajada",&mut s.gust,0.,100.),("Rigidez",&mut s.stiffness,0.,100.),("Amortecimento",&mut s.damping,0.,100.),("Resposta",&mut s.responsiveness,0.,100.),("Âncora",&mut s.anchor,0.,85.),("Velocidade",&mut s.speed,25.,250.)]{ui.add(egui::Slider::new(value,min..=max).text(label));}
        self.hair_draft=Some((c.id.clone(),c.revision,s.clone()));
        if ui.button("Salvar parâmetros").clicked(){let v=s.clone();self.edit(&c,|c|c.hair_settings=Some(v));}
        ui.add(egui::Slider::new(&mut self.hair_frame,0..=120).text("Quadro"));
        let Some(component)=c.equipped.iter().find(|(cat,_)|matches!(cat.as_str(),"backHair"|"rearHair"|"ponytail"|"frontHair"|"ahoge")).and_then(|(_,h)|self.library.components.get(h)).cloned()else{ui.label("Equipe uma camada de cabelo no Customizar para visualizar a malha.");return};
        if !self.hair_texture.as_ref().is_some_and(|(h,_)|h==&component.image){
            let result=self.store.as_ref().ok_or_else(||project::bad("library")).and_then(|s|s.assets.asset(&component.image)).and_then(|b|project::decode(&b));
            match result{Ok(r)=>{let bytes=nymi_render_lab::words_bytes(&r.rgba);let im=egui::ColorImage::from_rgba_unmultiplied([r.w as usize,r.h as usize],&bytes);self.hair_texture=Some((component.image.clone(),ctx.load_texture("hair-mesh-source",im,egui::TextureOptions::LINEAR)));},Err(e)=>{self.status=e.to_string();return;}}
        }
        let mut state=hair::State::new(8).unwrap();if state.advance(&s,self.hair_frame,|_|0.,0.).is_err(){return;}
        let mut positions=vec![0.;(hair::COLS+1)*(hair::ROWS+1)*2];if hair::mesh(&state,&s,100.,0.,&mut positions).is_err(){return;}
        let tex=&self.hair_texture.as_ref().unwrap().1;let ratio=tex.size()[0]as f32*1.8/(tex.size()[1]as f32*1.3);let w=ui.available_width().min(420.);let hh=(w/ratio).min(320.);
        let(rect,_)=ui.allocate_exact_size(egui::vec2(w,hh),egui::Sense::hover());let mut mesh=egui::Mesh::with_texture(tex.id());
        for row in 0..=hair::ROWS{for col in 0..=hair::COLS{
            let i=row*(hair::COLS+1)+col;let x=rect.left()+(positions[2*i]+1.)*rect.width()/2.;let y=rect.top()+(1.-positions[2*i+1])*rect.height()/2.;
            mesh.vertices.push(egui::epaint::Vertex{pos:egui::pos2(x,y),uv:egui::pos2(col as f32/hair::COLS as f32,row as f32/hair::ROWS as f32),color:Color32::WHITE});
            if row<hair::ROWS&&col<hair::COLS{let a=i as u32;let b=a+(hair::COLS+1)as u32;mesh.indices.extend_from_slice(&[a,b,a+1,a+1,b,b+1]);}
        }}ui.painter().add(egui::Shape::mesh(mesh));ui.label("Composição completa e exportação com malha ainda não integradas.");
    }
    fn wardrobe_editor(&mut self,ui:&mut egui::Ui,model:&str){
        ui.separator();ui.heading("Ajustar conjunto");
        if let Some((_,w))=&self.wardrobe_draft{if w.model!=model{ui.label("Volte ao modelo do rascunho ou descarte-o.");return;}}
        let options=self.library.wardrobe.iter().filter(|(_,w)|w.model==model).map(|(h,w)|(h.clone(),w.name.clone())).collect::<Vec<_>>();
        if self.wardrobe_draft.is_none(){
            for (h,name) in options{if ui.button(format!("Editar {name} • {}",&h[..8])).clicked(){self.wardrobe_draft=Some((h.clone(),self.library.wardrobe[&h].clone()));self.wardrobe_piece=0;self.wardrobe_target.clear();}}
        }
        let Some((source,mut w))=self.wardrobe_draft.clone()else{return};
        let bones=self.library.models[model].bones.clone();
        ui.text_edit_singleline(&mut w.name);
        self.wardrobe_piece=self.wardrobe_piece.min(w.pieces.len().saturating_sub(1));
        egui::ComboBox::from_id_salt("wardrobe-piece").selected_text(w.pieces.get(self.wardrobe_piece).map_or("Peça",|p|p.name.as_str())).show_ui(ui,|ui|{for(i,p)in w.pieces.iter().enumerate(){ui.selectable_value(&mut self.wardrobe_piece,i,&p.name);}});
        if let Some(piece)=w.pieces.get_mut(self.wardrobe_piece){
            ui.text_edit_singleline(&mut piece.name);
            egui::ComboBox::from_id_salt("wardrobe-anchor").selected_text(&piece.bone).show_ui(ui,|ui|{for b in &bones{ui.selectable_value(&mut piece.bone,b.id.clone(),&b.name);}});
            ui.horizontal(|ui|{ui.add(egui::DragValue::new(&mut piece.center[0]).speed(0.01).prefix("X "));ui.add(egui::DragValue::new(&mut piece.center[1]).speed(0.01).prefix("Y "));});
            ui.horizontal(|ui|{ui.add(egui::DragValue::new(&mut piece.ratios[0]).speed(0.01).range(0.01..=16.).prefix("Largura "));ui.add(egui::DragValue::new(&mut piece.ratios[1]).speed(0.01).range(0.01..=16.).prefix("Altura "));});
            ui.add(egui::DragValue::new(&mut piece.rotation).prefix("Rotação "));
            let id=piece.id.clone();
            egui::ComboBox::from_id_salt("wardrobe-target").selected_text(if self.wardrobe_target.is_empty(){"Âncora da cópia"}else{self.wardrobe_target.as_str()}).show_ui(ui,|ui|{for b in &bones{ui.selectable_value(&mut self.wardrobe_target,b.id.clone(),&b.name);}});
            let new_id=(1..=65).map(|i|format!("piece-edit-{i}")).find(|id|!w.pieces.iter().any(|p|&p.id==id));
            if let Some(new_id)=new_id{
                if ui.button("Copiar para outra parte").clicked(){if let Err(e)=copy_wardrobe_piece(&mut w,&id,&self.wardrobe_target,&new_id){self.status=e.to_string();}else{self.wardrobe_draft=Some((source,w));return;}}
                ui.add(egui::DragValue::new(&mut self.wardrobe_cut).range(1..=4095).prefix("Corte em pixels, Y "));
                if ui.button("Cortar horizontalmente").clicked(){if let Some(s)=&self.store{if let Err(e)=cut_wardrobe_piece(&mut w,&s.assets,&id,&new_id,self.wardrobe_cut){self.status=e.to_string();}}}
            }
            ui.horizontal(|ui|{
                if ui.button("Subir").clicked()&&self.wardrobe_piece>0{w.pieces.swap(self.wardrobe_piece,self.wardrobe_piece-1);self.wardrobe_piece-=1;}
                if ui.button("Descer").clicked()&&self.wardrobe_piece+1<w.pieces.len(){w.pieces.swap(self.wardrobe_piece,self.wardrobe_piece+1);self.wardrobe_piece+=1;}
            });
        }
        ui.label("Cópia e corte manuais; ordem dentro da mesma camada. Cola e ponte automática ainda não implementadas.");
        if ui.button("Descartar ajustes do conjunto").clicked(){self.wardrobe_draft=None;return;}
        if ui.button("Publicar nova revisão do conjunto").clicked(){
            let candidate=w.clone();self.commit(|l,_|{l.revise_wardrobe(&source,candidate)?;Ok(())});
            if self.library.wardrobe.values().any(|v|v==&w){self.wardrobe_draft=None;return;}
        }
        self.wardrobe_draft=Some((source,w));
    }
    fn fabricator(&mut self,ctx:&egui::Context){
        egui::SidePanel::left("fabricator-model").exact_width(238.).show(ctx,|ui|{
            ui.heading("Fabricador Dev");if self.draft_pending(){ui.label("Rascunho não publicado");if ui.button("Descartar rascunho").clicked(){self.discard_draft();}}for(i,n)in FAB.iter().enumerate(){ui.selectable_value(&mut self.fab,i,*n);}ui.separator();
            ui.heading("Modelos Dev");ui.add(egui::DragValue::new(&mut self.model_slot).range(1..=10).prefix("Slot "));
            if ui.button("Modelo sintético").clicked(){self.demo();}
            if ui.button("Importar project.json / JSON com imagens").clicked(){if let Some(p)=rfd::FileDialog::new().add_filter("JSON",&["json"]).pick_file(){self.commit(|l,s|{l.publish_model(import_model(&p,s)?)?;Ok(())});}}
            for(slot,h)in &self.library.slots{if let Some(m)=self.library.models.get(h){ui.selectable_value(&mut self.model_slot,*slot,format!("{slot:02} • {}",m.name));}}
            ui.label("Publicações criam novas revisões; personagens existentes mantêm sua fonte.");
        });
        egui::CentralPanel::default().show(ctx,|ui|{
            ui.heading(FAB[self.fab]);
            let Some(h)=self.library.slots.get(&self.model_slot).cloned()else{ui.label("Selecione um slot com modelo.");return};
            let mut m=self.draft.as_ref().filter(|(key,_)|key==&h).map(|(_,m)|m.clone()).unwrap_or_else(||self.library.models[&h].clone());self.bone=self.bone.min(m.bones.len().saturating_sub(1));let Some(b)=m.bones.get(self.bone).cloned()else{return};
            egui::ComboBox::from_id_salt("fabricator-bone").selected_text(&b.name).show_ui(ui,|ui|for(i,b)in m.bones.iter().enumerate(){ui.selectable_value(&mut self.bone,i,&b.name);});
            let b=m.bones[self.bone].clone();let mut t=if self.fab==1{m.poses.get(&self.pose_slot).and_then(|p|p.transforms.get(&b.id)).cloned().unwrap_or_else(||b.transform.clone())}else{b.transform.clone()};
            match self.fab{
                0|11=>{ui.horizontal(|ui|{ui.add(egui::DragValue::new(&mut self.duplicate_slot).range(1..=10).prefix("Destino "));if ui.button("Duplicar modelo").clicked(){let dst=self.duplicate_slot;self.commit(|l,_|{l.duplicate_model(&h,dst)?;Ok(())});}});
                    ui.text_edit_singleline(&mut m.name);ui.add(egui::DragValue::new(&mut t.x).prefix("X "));ui.add(egui::DragValue::new(&mut t.y).prefix("Y "));ui.add(egui::DragValue::new(&mut t.rotation).prefix("Rotação "));m.bones[self.bone].transform=t;if ui.button("Publicar revisão").clicked(){let candidate=m.clone();self.commit(|l,_|{l.publish_model(candidate)?;Ok(())});if self.library.slots.get(&m.slot)!=Some(&h){self.draft=None;}else{self.draft=Some((h.clone(),m.clone()));}}else{self.draft=Some((h.clone(),m.clone()));}}
                1=>{if ui.button("Importar pose.json").clicked(){if let Some(path)=rfd::FileDialog::new().add_filter("JSON",&["json"]).pick_file(){let mut candidate=m.clone();self.commit(|l,s|{import_pose(&path,s,&mut candidate)?;l.publish_model(candidate)?;Ok(())});self.draft=None;}}
                    ui.add(egui::DragValue::new(&mut self.pose_slot).range(1..=12).prefix("Pose "));ui.add(egui::DragValue::new(&mut t.rotation).prefix("Rotação da parte "));
                    let p=m.poses.entry(self.pose_slot).or_insert(Pose{name:format!("Pose {}",self.pose_slot),transforms:Default::default(),bones:None,source:None});p.transforms.insert(b.id,t);if ui.button("Publicar pose").clicked(){let candidate=m.clone();self.commit(|l,_|{l.publish_model(candidate)?;Ok(())});if self.library.slots.get(&m.slot)!=Some(&h){self.draft=None;}else{self.draft=Some((h.clone(),m.clone()));}}else{self.draft=Some((h.clone(),m.clone()));}}
                2|3|4|7|8=>{
                    if self.fab==2{ui.horizontal(|ui|{for cols in [3,4]{if ui.button(format!("Grade tronco {cols}×3")).clicked(){if let Some(path)=rfd::FileDialog::new().add_filter("Imagem",&["png","jpg","jpeg","webp"]).pick_file(){let model=h.clone();self.commit(|l,s|{project::wardrobe_grid::import_torso_grid(&path,s,l,&model,cols)?;Ok(())});}}}});}
                    if self.fab==2&&ui.button("Importar wardrobe.json (conjunto)").clicked(){if let Some(path)=rfd::FileDialog::new().add_filter("JSON",&["json"]).pick_file(){let key=h.clone();let model=self.library.models[&h].clone();self.commit(|l,s|{l.publish_wardrobe(import_wardrobe(&path,s,&key,&model)?)?;Ok(())});}}
                    if self.fab==2{self.wardrobe_editor(ui,&h);}
                    ui.label("Importação individual PNG/JPEG/WebP • âncora na parte selecionada");ui.text_edit_singleline(&mut self.component_name);
                    egui::ComboBox::from_id_salt("component-category").selected_text(&self.component_category).show_ui(ui,|ui|for cat in ["roupa","olhos","rosto","extras","backHair","rearHair","ponytail","frontHair","ahoge","eye-left","eye-right","pupil-left","pupil-right","brow-left","brow-right","nose","mouth","blush","facial-shadow"]{ui.selectable_value(&mut self.component_category,cat.into(),cat);});
                    ui.add(egui::DragValue::new(&mut self.component_x).prefix("X "));ui.add(egui::DragValue::new(&mut self.component_y).prefix("Y "));ui.add(egui::DragValue::new(&mut self.component_w).range(1.0..=4096.0).prefix("Largura "));ui.add(egui::DragValue::new(&mut self.component_h).range(1.0..=4096.0).prefix("Altura "));
                    if ui.button("Importar e publicar componente").clicked(){if let Some(path)=rfd::FileDialog::new().add_filter("Imagem",&["png","jpg","jpeg","webp"]).pick_file(){
                        let(name,category,x,y,w,hh)=(self.component_name.clone(),self.component_category.clone(),self.component_x,self.component_y,self.component_w,self.component_h);
                        self.commit(|l,s|{let bytes=project::read_bounded(&path,project::MAX_ASSET)?;project::decode(&bytes)?;let image=s.put(&bytes)?;l.publish_component(Component{name,category,model:h.clone(),bone:b.id,image,rect:[-w/2.,-hh/2.,w,hh],layer:10,transform:Transform{x,y,..Default::default()}})?;Ok(())});
                    }}
                }
                5=>{ui.label("Capturar seleção facial atual como preset • experimental");ui.text_edit_singleline(&mut self.component_name);
                    if let Some(c)=self.selected().filter(|c|c.model==h){if ui.button("Publicar preset").clicked(){let name=self.component_name.clone();let components=c.equipped.iter().filter(|(cat,_)|matches!(cat.as_str(),"olhos"|"rosto"|"eye-left"|"eye-right"|"pupil-left"|"pupil-right"|"brow-left"|"brow-right"|"nose"|"mouth"|"blush"|"facial-shadow")).map(|(cat,h)|(cat.clone(),h.clone())).collect();self.commit(|l,_|{l.publish_face(FacePreset{name,model:c.model,components})?;Ok(())});}}else{ui.label("Selecione um personagem da revisão atual.");}}
                9=>{self.hair_mesh(ui,ctx,&h);}
                6|10=>{ui.label("Animação local experimental, sem animador facial completo.");
                    if let Some(c)=self.selected().filter(|c|c.model==h){let mut raised=t.clone();ui.add(egui::DragValue::new(&mut raised.rotation).prefix("Rotação no quadro 30 "));if ui.button("Criar animação 60 quadros").clicked(){self.edit(&c,|c|{c.motion=Some(Motion{frames:60,channels:std::collections::BTreeMap::from([(b.id,vec![MotionKey{frame:0,transform:t.clone()},MotionKey{frame:30,transform:raised},MotionKey{frame:59,transform:t}])])});});}}else{ui.label("Selecione um personagem da revisão atual para animar.");}}
                _=>{}
            }
            ui.separator();if let Some(t)=&self.texture{let w=ui.available_width().min(500.);ui.add(egui::Image::new((t.id(),egui::vec2(w,w*9./16.))));}
            for w in &self.library.models[&h].warnings{ui.label(w);}
        });
    }
}
