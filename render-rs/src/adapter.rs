//! Explicit backend and discrete RX7600 selection. No silent software/iGPU fallback.
use std::error::Error;
use nymi_render_lab::target::is_target_adapter;
pub fn select()->Result<wgpu::Adapter,Box<dyn Error>>{
    if !cfg!(target_os="windows"){return Err("GPU qualification targets Windows only".into());}
    let backend=match std::env::var("NYMI_GPU_BACKEND").as_deref(){
        Ok("vulkan")=>wgpu::Backends::VULKAN,
        Ok("dx12")|Err(std::env::VarError::NotPresent)=>wgpu::Backends::DX12,
        _=>return Err("NYMI_GPU_BACKEND must be dx12 or vulkan".into())
    };
    let instance=wgpu::Instance::new(&wgpu::InstanceDescriptor{backends:backend,..Default::default()});
    let mut adapters=instance.enumerate_adapters(backend);
    adapters.retain(|a|{let i=a.get_info();is_target_adapter(&i.name,i.vendor,i.device_type==wgpu::DeviceType::DiscreteGpu)});
    if adapters.len()!=1{return Err(format!("expected exactly one discrete AMD Radeon RX 7600, found {}",adapters.len()).into());}
    Ok(adapters.remove(0))
}
pub fn probe()->Result<(),Box<dyn Error>>{
    let a=select()?;let i=a.get_info();
    println!("adapter={} type={:?} backend={:?} vendor={:#x} driver={}",i.name,i.device_type,i.backend,i.vendor,i.driver);
    Ok(())
}
