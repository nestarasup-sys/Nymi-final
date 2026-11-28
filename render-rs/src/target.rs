//! Windows/RX7600 qualification policy. Limits are initial tuning values, not measured guarantees.
pub const WIDTH:u32=1920;
pub const HEIGHT:u32=1080;
pub const AMD_VENDOR:u32=0x1002;
pub const MIB:u64=1024*1024;
pub const FRAME_RGBA_BYTES:u64=1920*1080*4;
pub const MAX_CACHE:u64=5*1024*MIB;
pub const READBACK_SLOTS:u64=3;
pub fn is_target_adapter(name:&str,vendor:u32,discrete:bool)->bool{
    let name=name.to_ascii_lowercase();
    vendor==AMD_VENDOR && discrete && name.split(|c:char|!c.is_ascii_alphanumeric()).collect::<Vec<_>>().windows(2).any(|w|w==["rx","7600"])
        && !name.contains("7600 xt")
}
/// Additional cache allowance given DXGI local segment budget, current process usage,
/// and bytes already committed to evictable cache. Keep 20% of budget unallocated.
pub fn additional_cache(budget:u64,usage:u64,cache:u64)->u64{
    let ceiling=budget.saturating_sub(budget/5);
    ceiling.saturating_sub(usage).min(MAX_CACHE.saturating_sub(cache))
}
/// Bound workers to leave UI/OS capacity. Values to be tuned on the real Ryzen.
pub fn workers(logical:usize,export:bool)->usize{
    let cap=if export{8}else{4};
    logical.saturating_sub(2).clamp(1,cap)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn exact_target(){
        assert!(is_target_adapter("AMD Radeon RX 7600",0x1002,true));
        for (name,vendor,discrete) in [("AMD Radeon Graphics",0x1002,false),("Microsoft Basic Render Driver",0x1414,false),("AMD Radeon RX 7600 XT",0x1002,true),("AMD Radeon RX 7600",0x1002,false),("AMD Radeon RX 7600",0x10de,true)]{assert!(!is_target_adapter(name,vendor,discrete));}
    }
    #[test]fn memory_and_workers(){
        assert_eq!(FRAME_RGBA_BYTES,8294400);
        assert_eq!(additional_cache(8*1024*MIB,7*1024*MIB,0),0);
        assert_eq!(additional_cache(8*1024*MIB,1024*MIB,4*1024*MIB),1024*MIB);
        assert_eq!(additional_cache(0,1,u64::MAX),0);
        assert_eq!(workers(12,false),4);assert_eq!(workers(12,true),8);assert_eq!(workers(1,true),1);
    }
}
