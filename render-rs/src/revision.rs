//! Revision guard for async derived assets. Pure model, not yet wired to document persistence.
use std::collections::BTreeMap;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Entity{pub revision:u64,pub asset:String,pub width:u32}
#[derive(Default)]
pub struct Store{entities:BTreeMap<String,Entity>}
#[derive(Debug,PartialEq,Eq)]
pub enum Apply{Applied,Stale,Missing}
impl Store{
    pub fn insert(&mut self,id:String,entity:Entity)->bool{
        if self.entities.contains_key(&id){return false;}
        self.entities.insert(id,entity);true
    }
    pub fn get(&self,id:&str)->Option<&Entity>{self.entities.get(id)}
    pub fn edit_width(&mut self,id:&str,width:u32)->Apply{
        let Some(e)=self.entities.get_mut(id) else{return Apply::Missing;};
        let Some(rev)=e.revision.checked_add(1) else{return Apply::Stale;};
        e.width=width;e.revision=rev;Apply::Applied
    }
    /// Caller snapshots the revision before starting the bake. Stale results never replace edits.
    /// Revision is also advanced when applying a result to reject older concurrent jobs.
    pub fn apply_bake(&mut self,id:&str,expected:u64,asset:String)->Apply{
        let Some(e)=self.entities.get_mut(id) else{return Apply::Missing;};
        if e.revision!=expected{return Apply::Stale;}
        let Some(rev)=e.revision.checked_add(1) else{return Apply::Stale;};
        e.asset=asset;e.revision=rev;Apply::Applied
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn late_bake_cannot_overwrite_editor(){
        let mut s=Store::default();assert!(s.insert("actor".into(),Entity{revision:1,asset:"old".into(),width:10}));
        let rev=s.get("actor").unwrap().revision;
        assert_eq!(s.edit_width("actor",25),Apply::Applied);
        assert_eq!(s.apply_bake("actor",rev,"stale".into()),Apply::Stale);
        assert_eq!(s.get("actor").unwrap(),&Entity{revision:2,asset:"old".into(),width:25});
        assert_eq!(s.apply_bake("actor",2,"fresh".into()),Apply::Applied);
        assert_eq!(s.apply_bake("actor",2,"other".into()),Apply::Stale);
        assert_eq!(s.get("actor").unwrap().asset,"fresh");
        assert_eq!(s.apply_bake("missing",0,"asset".into()),Apply::Missing);
    }
    #[test]fn revision_overflow_is_non_destructive(){
        let mut s=Store::default();s.insert("a".into(),Entity{revision:u64::MAX,asset:"old".into(),width:10});
        assert_eq!(s.edit_width("a",30),Apply::Stale);assert_eq!(s.apply_bake("a",u64::MAX,"new".into()),Apply::Stale);
        assert_eq!(s.get("a").unwrap().width,10);assert_eq!(s.get("a").unwrap().asset,"old");
    }
}
