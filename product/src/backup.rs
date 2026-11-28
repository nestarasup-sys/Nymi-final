//! Offline snapshot copy with per-file digests, never restore in-place.
use crate::*;
const ROOTS:&[&str]=&["assets","revisions","library-generations","workspace-generations","videos","av-media"];
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry{pub path:String,pub size:u64,pub sha256:String}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest{pub version:u32,pub files:Vec<Entry>,pub bytes:u64}
fn safe_meta(p:&Path)->Result<fs::Metadata>{let m=fs::symlink_metadata(p)?;if m.file_type().is_symlink()||(!m.is_dir()&&!m.is_file()){return Err(bad("backup refuses links and special files"));}
    #[cfg(windows)]{use std::os::windows::fs::MetadataExt;if m.file_attributes()&0x400!=0{return Err(bad("backup refuses reparse points"));}}Ok(m)}
fn path_ok(p:&str)->bool{let mut parts=p.split('/');let Some(root)=parts.next()else{return false};if !ROOTS.contains(&root){return false;}let parts=parts.collect::<Vec<_>>();parts.len()==1&&parts.iter().all(|x|!x.is_empty()&&x.len()<=200&&!x.starts_with('.')&&!x.ends_with('.')&&!x.ends_with(' ')&&x.bytes().all(|c|c.is_ascii_alphanumeric()||matches!(c,b'-'|b'_'|b'.')))}
fn list(root:&Path)->Result<Vec<Entry>>{
    if !safe_meta(root)?.is_dir(){return Err(bad("backup root"));}
    match fs::symlink_metadata(root.join(".publish.lock")){Ok(_)=>return Err(bad("project publication in progress")),Err(e)if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e.into())}
    let mut out=vec![];for r in ROOTS{let folder=root.join(r);if !folder.exists(){continue;}if !safe_meta(&folder)?.is_dir(){return Err(bad("backup root folder"));}
        for item in fs::read_dir(&folder)?{let item=item?;let name=item.file_name().into_string().map_err(|_|bad("backup file name"))?;
            if name.starts_with('.') {if name==".publish.lock"{return Err(bad("publication in progress"));}continue;}
            let p=format!("{r}/{name}");if !path_ok(&p)||!safe_meta(&item.path())?.is_file(){return Err(bad("unexpected backup path"));}
            let(size,sha256)=audiovisual::digest_file(&item.path())?;out.push(Entry{path:p,size,sha256});if out.len()>200000{return Err(bad("backup file count"));}
        }
    }out.sort_by(|a,b|a.path.cmp(&b.path));Ok(out)
}
fn manifest(files:Vec<Entry>)->Result<Manifest>{let bytes=files.iter().try_fold(0u64,|n,f|n.checked_add(f.size).ok_or_else(||bad("backup bytes")))?;Ok(Manifest{version:1,files,bytes})}
fn read_manifest(root:&Path)->Result<Manifest>{let p=root.join("manifest.json");if !safe_meta(&p)?.is_file(){return Err(bad("manifest"));}let m:Manifest=serde_json::from_slice(&read_bounded(&p,MAX_JSON)?)?;
    if m.version!=1||m.files.len()>200000||m.files.iter().any(|e|!path_ok(&e.path)||!valid_hash(&e.sha256))||m.files.windows(2).any(|e|e[0].path>=e[1].path)||manifest(m.files.clone())?!=m{return Err(bad("backup manifest"));}Ok(m)}
pub fn verify(root:&Path)->Result<Manifest>{if !safe_meta(root)?.is_dir(){return Err(bad("backup root"));}let m=read_manifest(root)?;if list(&root.join("payload"))?!=m.files{return Err(bad("backup content mismatch"));}Ok(m)}
fn copy_checked(source:&Path,dest:&Path,e:&Entry)->Result<()>{
    let p=source.join(&e.path);if !safe_meta(&p)?.is_file(){return Err(bad("backup source"));}let target=dest.join(&e.path);fs::create_dir_all(target.parent().unwrap())?;
    let mut f=OpenOptions::new().write(true).create_new(true).open(&target)?;let n=io::copy(&mut File::open(&p)?.take(e.size+1),&mut f)?;f.sync_all()?;drop(f);if n!=e.size||audiovisual::digest_file(&target)?!=(e.size,e.sha256.clone()){return Err(bad("backup copy mismatch"));}Ok(())
}
fn new_dir(dest:&Path)->Result<PathBuf>{
    if dest.exists(){return Err(bad("choose a new backup/restore destination"));}
    let parent=dest.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new(".")).canonicalize()?;
    let p=parent.join(dest.file_name().ok_or_else(||bad("destination"))?);fs::create_dir(&p)?;Ok(p)
}
struct Cleanup{p:PathBuf,keep:bool}impl Drop for Cleanup{fn drop(&mut self){if !self.keep{let _=fs::remove_dir_all(&self.p);}}}
pub fn create(source:&Path,dest:&Path)->Result<Manifest>{
    safe_meta(source)?;let source=source.canonicalize()?;let parent=dest.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new(".")).canonicalize()?;
    if parent.starts_with(&source){return Err(bad("backup must be outside source"));}
    let files=list(&source)?;let m=manifest(files)?;let d=new_dir(dest)?;let mut guard=Cleanup{p:d.clone(),keep:false};let payload=d.join("payload");fs::create_dir(&payload)?;
    for e in &m.files{copy_checked(&source,&payload,e)?;}
    // Detect mutations during copy, including newly published generations. No live database.
    if list(&source)?!=m.files{return Err(bad("source changed during backup; retry with edits stopped"));}
    let mut f=OpenOptions::new().create_new(true).write(true).open(d.join("manifest.json"))?;f.write_all(&serde_json::to_vec_pretty(&m)?)?;f.sync_all()?;drop(f);verify(&d)?;guard.keep=true;Ok(m)
}
pub fn restore(backup:&Path,dest:&Path)->Result<Manifest>{
    safe_meta(backup)?;let backup=backup.canonicalize()?;let m=verify(&backup)?;let parent=dest.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new(".")).canonicalize()?;
    if parent.starts_with(&backup){return Err(bad("restore must be outside backup"));}
    let d=new_dir(dest)?;let mut guard=Cleanup{p:d.clone(),keep:false};for e in &m.files{copy_checked(&backup.join("payload"),&d,e)?;}
    if list(&d)?!=m.files{return Err(bad("restored content mismatch"));}guard.keep=true;Ok(m)
}
