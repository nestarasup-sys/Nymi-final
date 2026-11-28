//! Affine compute path for the same NMP2 draw commands. Correctness first.
use crate::{rig::{RigPlan,Command},words_bytes};
use std::{error::Error,io::Write,sync::mpsc};
use wgpu::util::DeviceExt;
pub struct Renderer {
    device:wgpu::Device,queue:wgpu::Queue,pipeline:wgpu::ComputePipeline,group:wgpu::BindGroup,
    params:wgpu::Buffer,cmds:wgpu::Buffer,tiles:wgpu::Buffer,out:wgpu::Buffer,staging:wgpu::Buffer,size:u64,
}
fn command_words(c:&Command)->Vec<u32>{
    c.bounds.into_iter().chain(c.inverse.map(|v|v as u32)).chain(c.rect).chain([c.texture,c.mask,c.opacity]).collect()
}
fn bins(p:&RigPlan,commands:&[Command])->Vec<u32>{
    let cols=p.width.div_ceil(32);let n=(cols*p.height.div_ceil(32)) as usize;
    let mut lists=vec![Vec::<u32>::new();n];
    for (i,c) in commands.iter().enumerate(){
        let [x0,y0,x1,y1]=c.bounds;if x0==x1||y0==y1{continue;}
        for y in y0/32..=(y1-1)/32{for x in x0/32..=(x1-1)/32{lists[(y*cols+x) as usize].push(i as u32);}}
    }
    let mut offset=n as u32+1;let mut out=Vec::new();
    for l in &lists{out.push(offset);offset+=l.len() as u32;}out.push(offset);
    for l in lists{out.extend(l);}out
}
impl Renderer{
    pub async fn new(p:&RigPlan)->Result<Self,Box<dyn Error>>{
        // The shader uses i32. Reject plans that could overflow intermediate sums, even outside visible pixels.
        for f in &p.frames{for c in f{
            for (a,b,t) in [(c.inverse[0],c.inverse[1],c.inverse[4]),(c.inverse[2],c.inverse[3],c.inverse[5])]{
                if i64::from(a).abs()*i64::from(p.width)+i64::from(b).abs()*i64::from(p.height)+i64::from(t).abs()>i64::from(i32::MAX){
                    return Err("NMP2 GPU fixed point range exceeded".into());
                }
            }
        }}
        let adapter=crate::adapter::select()?;
        let info=adapter.get_info();eprintln!("adapter={} type={:?} backend={:?} driver={}",info.name,info.device_type,info.backend,info.driver);
        let(device,queue)=adapter.request_device(&wgpu::DeviceDescriptor{label:Some("NMP2"),required_features:wgpu::Features::empty(),required_limits:wgpu::Limits::default(),memory_hints:wgpu::MemoryHints::MemoryUsage},None).await?;
        let shader=device.create_shader_module(wgpu::ShaderModuleDescriptor{label:Some("affine"),source:wgpu::ShaderSource::Wgsl(include_str!("rig.wgsl").into())});
        let pipeline=device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor{label:Some("NMP2"),layout:None,module:&shader,entry_point:Some("main"),compilation_options:Default::default(),cache:None});
        let size=u64::from(p.width)*u64::from(p.height)*4;
        let alloc=|label,size,usage|device.create_buffer(&wgpu::BufferDescriptor{label:Some(label),size,usage,mapped_at_creation:false});
        let upload=wgpu::BufferUsages::STORAGE|wgpu::BufferUsages::COPY_DST;
        let params=alloc("params",20,upload);let cmds=alloc("commands",256*17*4,upload);
        let tiles=alloc("tiles",4*(1+u64::from(p.width.div_ceil(32))*u64::from(p.height.div_ceil(32))*257),upload);
        let textures=device.create_buffer_init(&wgpu::util::BufferInitDescriptor{label:Some("atlas"),contents:&words_bytes(&p.pixels),usage:wgpu::BufferUsages::STORAGE});
        let out=alloc("output",size,wgpu::BufferUsages::STORAGE|wgpu::BufferUsages::COPY_SRC);
        let staging=alloc("staging",size,wgpu::BufferUsages::MAP_READ|wgpu::BufferUsages::COPY_DST);
        let group=device.create_bind_group(&wgpu::BindGroupDescriptor{label:Some("affine buffers"),layout:&pipeline.get_bind_group_layout(0),entries:&[
            wgpu::BindGroupEntry{binding:0,resource:params.as_entire_binding()},wgpu::BindGroupEntry{binding:1,resource:cmds.as_entire_binding()},
            wgpu::BindGroupEntry{binding:2,resource:textures.as_entire_binding()},wgpu::BindGroupEntry{binding:3,resource:out.as_entire_binding()},
            wgpu::BindGroupEntry{binding:4,resource:tiles.as_entire_binding()}]});
        Ok(Self{device,queue,pipeline,group,params,cmds,tiles,out,staging,size})
    }
    pub fn write_frame(&self,p:&RigPlan,index:usize,out:&mut impl Write)->Result<(),Box<dyn Error>>{
        let f=p.frames.get(index).ok_or("frame index")?;
        if f.len()>256{return Err("command budget".into());}
        if u64::from(p.width)*u64::from(p.height)*4!=self.size{return Err("canvas changed; rebuild GPU resources".into());}
        for c in f{
            for (a,b,t) in [(c.inverse[0],c.inverse[1],c.inverse[4]),(c.inverse[2],c.inverse[3],c.inverse[5])]{
                if i64::from(a).abs()*i64::from(p.width)+i64::from(b).abs()*i64::from(p.height)+i64::from(t).abs()>i64::from(i32::MAX){return Err("GPU fixed point range exceeded".into());}
            }
        }
        self.queue.write_buffer(&self.params,0,&words_bytes(&[p.width,p.height,p.atlas_width,p.atlas_height,p.background]));
        let cmds:Vec<_>=f.iter().flat_map(command_words).collect();
        if !cmds.is_empty(){self.queue.write_buffer(&self.cmds,0,&words_bytes(&cmds));}
        self.queue.write_buffer(&self.tiles,0,&words_bytes(&bins(p,f)));
        let mut enc=self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor{label:Some("affine")});
        {let mut pass=enc.begin_compute_pass(&wgpu::ComputePassDescriptor{label:Some("affine"),timestamp_writes:None});
         pass.set_pipeline(&self.pipeline);pass.set_bind_group(0,&self.group,&[]);pass.dispatch_workgroups(p.width.div_ceil(8),p.height.div_ceil(8),1);}
        enc.copy_buffer_to_buffer(&self.out,0,&self.staging,0,self.size);self.queue.submit([enc.finish()]);
        let slice=self.staging.slice(..);let(tx,rx)=mpsc::channel();slice.map_async(wgpu::MapMode::Read,move|r|{let _=tx.send(r);});
        let _=self.device.poll(wgpu::Maintain::Wait);rx.recv()??;
        let mapped=slice.get_mapped_range();let result=out.write_all(&mapped);drop(mapped);self.staging.unmap();result?;Ok(())
    }
}
