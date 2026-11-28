//! Experimental integer compute compositor. Persistent buffers, synchronous readback.
use nymi_render_lab::{Plan, Sprite, words_bytes, tile_lists, TILE};
use std::{error::Error, io::Write, sync::mpsc};
use wgpu::util::DeviceExt;

pub struct Renderer {
    device: wgpu::Device, queue: wgpu::Queue, pipeline: wgpu::ComputePipeline,
    group: wgpu::BindGroup, params: wgpu::Buffer, sprites: wgpu::Buffer, tiles: wgpu::Buffer,
    output: wgpu::Buffer, staging: wgpu::Buffer, size: u64,
}
impl Renderer {
    pub async fn new(p:&Plan)->Result<Self,Box<dyn Error>> {
        let instance=wgpu::Instance::new(&wgpu::InstanceDescriptor{
            backends:wgpu::Backends::VULKAN|wgpu::Backends::DX12|wgpu::Backends::METAL,
            ..Default::default()
        });
        let adapter=instance.request_adapter(&wgpu::RequestAdapterOptions::default()).await.ok_or("no native adapter")?;
        let info=adapter.get_info();
        eprintln!("adapter={} type={:?} backend={:?} driver={}",info.name,info.device_type,info.backend,info.driver);
        let (device,queue)=adapter.request_device(&wgpu::DeviceDescriptor{
            label:Some("nymi plan lab"),required_features:wgpu::Features::empty(),
            required_limits:wgpu::Limits::default(),memory_hints:wgpu::MemoryHints::MemoryUsage,
        },None).await?;
        let shader=device.create_shader_module(wgpu::ShaderModuleDescriptor{
            label:Some("NMP1 compute"),source:wgpu::ShaderSource::Wgsl(include_str!("compose.wgsl").into())
        });
        let pipeline=device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor{
            label:Some("compose"),layout:None,module:&shader,entry_point:Some("main"),
            compilation_options:Default::default(),cache:None,
        });
        let size=u64::from(p.width)*u64::from(p.height)*4;
        let buffer=|label,size,usage|device.create_buffer(&wgpu::BufferDescriptor{
            label:Some(label),size,usage,mapped_at_creation:false
        });
        let params=buffer("params",28,wgpu::BufferUsages::STORAGE|wgpu::BufferUsages::COPY_DST);
        let sprites=buffer("sprites",256*6*4,wgpu::BufferUsages::STORAGE|wgpu::BufferUsages::COPY_DST);
        let tile_count=u64::from(p.width.div_ceil(TILE))*u64::from(p.height.div_ceil(TILE));
        let tiles=buffer("tile indices",4*(1+tile_count*257),wgpu::BufferUsages::STORAGE|wgpu::BufferUsages::COPY_DST);
        let textures=device.create_buffer_init(&wgpu::util::BufferInitDescriptor{
            label:Some("textures"),contents:&words_bytes(&p.textures),usage:wgpu::BufferUsages::STORAGE
        });
        let output=buffer("pixels",size,wgpu::BufferUsages::STORAGE|wgpu::BufferUsages::COPY_SRC);
        let staging=buffer("readback",size,wgpu::BufferUsages::MAP_READ|wgpu::BufferUsages::COPY_DST);
        let group=device.create_bind_group(&wgpu::BindGroupDescriptor{
            label:Some("NMP1 buffers"),layout:&pipeline.get_bind_group_layout(0),entries:&[
                wgpu::BindGroupEntry{binding:0,resource:params.as_entire_binding()},
                wgpu::BindGroupEntry{binding:1,resource:sprites.as_entire_binding()},
                wgpu::BindGroupEntry{binding:2,resource:textures.as_entire_binding()},
                wgpu::BindGroupEntry{binding:3,resource:output.as_entire_binding()},
                wgpu::BindGroupEntry{binding:4,resource:tiles.as_entire_binding()},
            ]
        });
        Ok(Self{device,queue,pipeline,group,params,sprites,tiles,output,staging,size})
    }
    pub fn write_frame(&self,p:&Plan,frame:&[Sprite],out:&mut impl Write,tiled:bool)->Result<(),Box<dyn Error>> {
        self.queue.write_buffer(&self.params,0,&words_bytes(&[p.width,p.height,p.tw,p.th,p.background,frame.len() as u32,u32::from(tiled)]));
        let commands:Vec<u32>=frame.iter().flat_map(|s|s.words()).collect();
        if !commands.is_empty(){self.queue.write_buffer(&self.sprites,0,&words_bytes(&commands));}
        if tiled {self.queue.write_buffer(&self.tiles,0,&words_bytes(&tile_lists(p.width,p.height,frame)));}
        let mut enc=self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor{label:Some("frame")});
        {
            let mut pass=enc.begin_compute_pass(&wgpu::ComputePassDescriptor{label:Some("compose"),timestamp_writes:None});
            pass.set_pipeline(&self.pipeline);pass.set_bind_group(0,&self.group,&[]);
            pass.dispatch_workgroups(p.width.div_ceil(8),p.height.div_ceil(8),1);
        }
        enc.copy_buffer_to_buffer(&self.output,0,&self.staging,0,self.size);
        self.queue.submit([enc.finish()]);
        let slice=self.staging.slice(..);
        let (tx,rx)=mpsc::channel();
        slice.map_async(wgpu::MapMode::Read,move |result|{let _=tx.send(result);});
        let _=self.device.poll(wgpu::Maintain::Wait);
        rx.recv()??;
        let mapped=slice.get_mapped_range();
        let result=out.write_all(&mapped);
        drop(mapped);
        self.staging.unmap();
        result?;
        Ok(())
    }
}
