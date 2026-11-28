#![forbid(unsafe_code)]
use eframe::egui;
use nymi_render_lab::{rig::RigPlan,words_bytes};
use std::{fs::File,io::BufReader,time::Instant};

struct Studio{
    plan:RigPlan,frame:usize,selected:usize,history:Vec<(usize,usize,u32)>,
    texture:Option<egui::TextureHandle>,pixels:Vec<u32>,dirty:bool,zoom:f32,
    last_ms:f64,smoke:bool,painted:u8,error:Option<String>,
}
impl Studio{
    fn new(plan:RigPlan,smoke:bool)->Self{
        let pixels=vec![0;(plan.width*plan.height) as usize];
        Self{plan,frame:0,selected:0,history:vec![],texture:None,pixels,dirty:true,zoom:1.5,last_ms:0.,smoke,painted:0,error:None}
    }
    fn opacity(&mut self,value:u32){
        if let Some(c)=self.plan.frames[self.frame].get_mut(self.selected){
            if c.opacity!=value{self.history.push((self.frame,self.selected,c.opacity));c.opacity=value;self.dirty=true;}
        }
    }
    fn undo(&mut self){
        if let Some((f,i,v))=self.history.pop(){self.plan.frames[f][i].opacity=v;self.frame=f;self.selected=i;self.dirty=true;}
    }
    fn seek(&mut self,f:usize){self.frame=f.min(self.plan.frames.len()-1);self.selected=self.selected.min(self.plan.frames[self.frame].len().saturating_sub(1));self.dirty=true;}
    fn preview(&mut self,ctx:&egui::Context){
        if !self.dirty{return;}
        let start=Instant::now();
        if let Err(e)=self.plan.render(self.frame,&mut self.pixels){self.error=Some(e.to_string());return;}
        let rgba=words_bytes(&self.pixels);
        let image=egui::ColorImage::from_rgba_premultiplied([self.plan.width as usize,self.plan.height as usize],&rgba);
        if let Some(t)=self.texture.as_mut(){t.set(image,egui::TextureOptions::NEAREST);}
        else{self.texture=Some(ctx.load_texture("rig preview",image,egui::TextureOptions::NEAREST));}
        self.last_ms=start.elapsed().as_secs_f64()*1000.;self.dirty=false;
    }
}
impl eframe::App for Studio{
    fn update(&mut self,ctx:&egui::Context,_frame:&mut eframe::Frame){
        if ctx.input(|i|i.modifiers.command && i.key_pressed(egui::Key::Z)){self.undo();}
        egui::TopBottomPanel::top("header").show(ctx,|ui|{ui.horizontal(|ui|{
            ui.heading("NYMI / Studio Lab");ui.label("NMP2 • Rust / native egui");ui.separator();ui.label(format!("Preview {:.2} ms (CPU + upload call)",self.last_ms));
        });});
        egui::TopBottomPanel::bottom("timeline").resizable(true).show(ctx,|ui|{
            ui.heading("Timeline");let mut f=self.frame;
            ui.horizontal(|ui|{if ui.button("◀").clicked(){f=f.saturating_sub(1);}
                ui.add(egui::Slider::new(&mut f,0..=self.plan.frames.len()-1).text("Frame"));
                if ui.button("▶").clicked(){f=(f+1).min(self.plan.frames.len()-1);}
                ui.label(format!("{:.3} s",f as f64/30.));});
            if f!=self.frame{self.seek(f);}
            ui.label("Scrub para avaliar o mesmo quadro usado na exportação.");
        });
        egui::SidePanel::left("layers").resizable(true).show(ctx,|ui|{
            ui.heading("Camadas");for (i,_) in self.plan.frames[self.frame].iter().enumerate(){if ui.selectable_label(self.selected==i,format!("Draw {:02}",i)).clicked(){self.selected=i;}}
        });
        egui::SidePanel::right("inspector").resizable(true).show(ctx,|ui|{
            ui.heading("Inspetor");ui.label("Edição temporária do comando");
            if let Some(c)=self.plan.frames[self.frame].get(self.selected){
                let mut value=c.opacity;ui.label(format!("Atlas {} / máscara {}",c.texture,c.mask));
                if ui.add(egui::Slider::new(&mut value,0..=255).text("Opacidade")).changed(){self.opacity(value);}
            }
            if ui.button("Desfazer (Ctrl+Z)").clicked(){self.undo();}
            ui.add(egui::Slider::new(&mut self.zoom,0.5..=2.5).text("Zoom"));
        });
        egui::CentralPanel::default().show(ctx,|ui|{
            self.preview(ctx);
            if let Some(e)=&self.error{ui.label(e);}
            if let Some(t)=&self.texture{ui.image((t.id(),egui::vec2(self.plan.width as f32*self.zoom,self.plan.height as f32*self.zoom)));}
        });
        if self.smoke{
            if self.painted==0{self.seek(self.plan.frames.len()/2);let v=self.plan.frames[self.frame][0].opacity;self.opacity(0);self.undo();assert_eq!(self.plan.frames[self.frame][0].opacity,v);}
            self.painted+=1;
            if self.painted>=3{assert!(self.error.is_none());assert!(self.texture.is_some());ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
            else{ctx.request_repaint();}
        }
    }
}
fn main()->eframe::Result<()>{
    let args:Vec<_>=std::env::args().collect();assert!(args.len()>=2,"usage: nymi-studio-lab rig.nmp [--smoke]");
    let plan=RigPlan::read(BufReader::new(File::open(&args[1]).expect("plan file"))).expect("valid rig");
    let smoke=args.iter().any(|a|a=="--smoke");
    let options=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1120.,720.]),..Default::default()};
    eframe::run_native("Nymi Studio Lab",options,Box::new(move|_|Ok(Box::new(Studio::new(plan,smoke)))))
}
