//! Narrow Windows DXGI FFI boundary. No raw handles or machine identifiers leave this module.
#[derive(Clone,Copy,Debug)]
pub struct Budget{pub budget:u64,pub usage:u64,pub dedicated:u64}
#[cfg(windows)]
pub fn rx7600_budget()->Result<Budget,String>{
    use windows::{core::Interface,Win32::Graphics::Dxgi::*};
    // SAFETY: COM factory and adapters are owned by windows-rs interfaces; descriptor
    // and memory structs are stack allocated, node zero is the single-node candidate.
    unsafe{
        let factory:IDXGIFactory1=CreateDXGIFactory1().map_err(|e|e.to_string())?;
        let mut found=None;
        for i in 0..64u32{
            let a=match factory.EnumAdapters1(i){Ok(a)=>a,Err(e) if e.code()==DXGI_ERROR_NOT_FOUND=>break,Err(e)=>return Err(e.to_string())};
            let d=a.GetDesc1().map_err(|e|e.to_string())?;
            let end=d.Description.iter().position(|x|*x==0).unwrap_or(d.Description.len());
            let name=String::from_utf16_lossy(&d.Description[..end]).to_ascii_lowercase();
            if d.VendorId!=0x1002||d.Flags&DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32!=0||!name.contains("rx 7600")||name.contains("7600 xt"){continue;}
            let a3:IDXGIAdapter3=a.cast().map_err(|e|e.to_string())?;
            let mut info=DXGI_QUERY_VIDEO_MEMORY_INFO::default();
            a3.QueryVideoMemoryInfo(0,DXGI_MEMORY_SEGMENT_GROUP_LOCAL,&mut info).map_err(|e|e.to_string())?;
            if found.is_some(){return Err("ambiguous RX 7600 adapters".into());}
            found=Some(Budget{budget:info.Budget,usage:info.CurrentUsage,dedicated:d.DedicatedVideoMemory as u64});
        }
        found.ok_or_else(||"RX 7600 DXGI budget not available".into())
    }
}
#[cfg(not(windows))]
pub fn rx7600_budget()->Result<Budget,String>{Err("Windows only".into())}
