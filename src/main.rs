#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]

#[cfg(windows)] mod inventory;
#[cfg(windows)] mod hardware;
mod profiles;
mod mouse_preview;
#[cfg(windows)] mod native;

use serde::{Deserialize,Serialize};
use std::{collections::BTreeMap,fs,io::{self,Write},path::{Path,PathBuf},time::{SystemTime,UNIX_EPOCH}};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind { Mouse, Keyboard }
impl Kind {
    fn label(self) -> &'static str {
        match self { Self::Mouse => "Mouse", Self::Keyboard => "Teclado" }
    }
}
#[derive(Debug, Clone)]
struct Device { id: String, kind: Kind, bus: &'static str, detail: String, container: Option<[u8;16]>, connected: bool }
#[derive(Debug, Default)]
enum Scan { #[default] Waiting, Done(Vec<Device>), Failed }
#[derive(Default,Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
struct Preference { alias: Option<String>, hidden: bool, #[serde(default)] model: u8, #[serde(default)] rotating: bool }
type Preferences = BTreeMap<String,Preference>;
#[derive(Default)]
struct View { scan: Scan, page: usize, hidden_only: bool, prefs: Preferences }
const PAGE: usize = 6;
impl View {
    fn scan(&mut self, find: impl FnOnce() -> io::Result<Vec<Device>>) {
        self.page = 0;
        self.scan = match find() { Ok(mut d) => {d.retain(|a|a.kind==Kind::Mouse); Scan::Done(d)}, Err(_) => Scan::Failed };
    }
    fn all(&self) -> &[Device] { match &self.scan { Scan::Done(d) => d, _ => &[] } }
    fn hidden(&self,id:&str)->bool { self.prefs.get(id).is_some_and(|p|p.hidden) }
    fn count(&self) -> usize { self.all().iter().filter(|d|self.hidden(&d.id)==self.hidden_only).count() }
    fn hidden_count(&self) -> usize { self.all().iter().filter(|d|self.hidden(&d.id)).count() }
    fn pages(&self) -> usize { self.count().div_ceil(PAGE).max(1) }
    fn step(&mut self, direction: isize) { self.page = self.page.saturating_add_signed(direction).min(self.pages()-1); }
    fn visible(&self) -> impl Iterator<Item=&Device> {
        self.all().iter().filter(|d|self.hidden(&d.id)==self.hidden_only).skip(self.page*PAGE).take(PAGE)
    }
    fn label(&self,d:&Device)->String {
        if let Some(Some(n))=self.prefs.get(&d.id).map(|p|&p.alias) { return n.clone(); }
        let index=self.all().iter().filter(|a|a.kind==d.kind).position(|a|a.id==d.id).unwrap_or(0)+1;
        format!("{} {}",d.kind.label(),index)
    }
}
struct Layout { x:i32,w:i32,h:i32,columns:i32,card:i32 }
impl Layout {
    fn from(w:i32,h:i32)->Self {
        let content=(w-72).clamp(600,1140);
        let columns=if content>=940{3}else{2};
        Self{x:(w-content)/2,w:content,h,columns,card:(content-(columns-1)*14)/columns}
    }
    fn card(&self,i:usize)->(i32,i32,i32,i32) {
        let col=i as i32%self.columns; let row=i as i32/self.columns;
        (self.x+col*(self.card+14),239+row*106,self.card,92)
    }
    fn pair(&self)->i32 { (self.w-16)/2 }
}
fn valid_name(s:&str)->bool { s.chars().count()<=48 && !s.chars().any(char::is_control) }
fn preference_path()->Option<PathBuf> { std::env::var_os("LOCALAPPDATA").map(|s|PathBuf::from(s).join("PulsoHID").join("dispositivos.json")) }
fn read_preferences(path:&Path)->io::Result<Preferences> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(io::Error::other),
        Err(e) if e.kind()==io::ErrorKind::NotFound => Ok(Preferences::new()),
        Err(e) => Err(e),
    }
}
fn write_preferences(path:&Path,prefs:&impl Serialize)->io::Result<()> {
    let folder=path.parent().ok_or_else(||io::Error::other("Falta la carpeta local."))?;
    fs::create_dir_all(folder)?;
    let nonce=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let tmp=folder.join(format!(".dispositivos-{}-{nonce}.tmp",std::process::id()));
    let result=(||{
        let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&tmp)?;
        serde_json::to_writer_pretty(&mut f,prefs).map_err(io::Error::other)?;
        f.write_all(b"\n")?; f.sync_all()?; drop(f);
        fs::rename(&tmp,path)
    })();
    if result.is_err() { let _=fs::remove_file(tmp); }
    result
}
fn set_preference(view:&mut View,path:&Path,id:&str,change:impl FnOnce(&mut Preference))->io::Result<()> {
    // Apply only after successfully saving. Reload so a second open window cannot overwrite unrelated edits.
    let mut updated=read_preferences(path)?;
    let pref=updated.entry(id.to_string()).or_default();
    change(pref);
    updated.retain(|_,p|p.alias.is_some()||p.hidden||p.model!=0||p.rotating);
    write_preferences(path,&updated)?;
    view.prefs=updated; view.step(0);
    Ok(())
}

// Mouse ya encontrados: se recuerdan entre sesiones.
#[derive(Debug,Clone,Serialize,Deserialize)]
struct Known { id:String, bus:String, detail:String, container:Option<[u8;16]> }
fn known_path()->Option<PathBuf> { preference_path().map(|p|p.with_file_name("conocidos.json")) }
fn load_known()->Vec<Known> {
    known_path().and_then(|p|fs::read(p).ok()).and_then(|b|serde_json::from_slice(&b).ok()).unwrap_or_default()
}
fn merge(found:Vec<Device>,known:&[Known])->Vec<Device> {
    let mut out:Vec<Device>=known.iter().map(|k|found.iter().find(|d|d.id==k.id).cloned().unwrap_or_else(||Device{
        id:k.id.clone(),kind:Kind::Mouse,detail:k.detail.clone(),container:k.container,connected:false,
        bus:match k.bus.as_str(){"USB"=>"USB","Bluetooth"=>"Bluetooth",_=>"Conexión no identificada"},
    })).collect();
    out.extend(found.into_iter().filter(|d|d.kind==Kind::Mouse&&!known.iter().any(|k|k.id==d.id)));
    out
}
fn save_known(list:&[Device])->io::Result<()> {
    let data:Vec<Known>=list.iter().map(|d|Known{id:d.id.clone(),bus:d.bus.into(),detail:d.detail.clone(),container:d.container}).collect();
    match known_path(){Some(p)=>write_preferences(&p,&data),None=>Ok(())}
}

#[cfg(windows)]
fn main() { native::run(); }
#[cfg(not(windows))]
fn main() { eprintln!("PulsoHID requiere Windows."); }

#[cfg(test)]
mod tests {
    use super::*;
    fn devices(count:usize)->Vec<Device>{
        (0..count).map(|n|Device{id:n.to_string(),kind:Kind::Mouse,bus:"",detail:String::new(),container:None,connected:true}).collect()
    }
    #[test] fn starts_empty_until_scan() {
        let mut v=View::default(); assert!(matches!(v.scan,Scan::Waiting)); assert_eq!(v.visible().count(),0);
        v.scan(||Ok(devices(2))); assert_eq!(v.count(),2);
    }
    #[test] fn only_mice_appear_even_with_keyboards_in_inventory() {
        let mut v=View::default(); let mut list=devices(2); list[1].kind=Kind::Keyboard;
        v.scan(||Ok(list));
        assert_eq!(v.count(),1);
        assert_eq!(v.visible().next().unwrap().kind,Kind::Mouse);
    }
    #[test] fn refreshing_replaces_old_devices_and_resets_page() {
        let mut v=View::default(); v.scan(||Ok(devices(7))); v.step(1); v.step(1);
        assert_eq!(v.visible().next().unwrap().id,"6"); assert_eq!(v.pages(),2);
        v.scan(||Ok(vec![])); assert_eq!(v.page,0); assert_eq!(v.count(),0);
    }
    #[test] fn distinguishes_failure_from_empty_result() {
        let mut v=View::default(); v.scan(||Err(io::Error::other("test"))); assert!(matches!(v.scan,Scan::Failed));
        v.scan(||Ok(vec![])); assert!(matches!(v.scan,Scan::Done(_)));
    }
    #[test] fn alias_hide_and_restore_persist() {
        let root=std::env::temp_dir().join(format!("pulso-test-{}-{:?}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        let path=root.join("dispositivos.json");
        let mut v=View::default(); v.scan(||Ok(devices(2)));
        set_preference(&mut v,&path,"0",|p|p.alias=Some("Mi mouse".into())).unwrap();
        set_preference(&mut v,&path,"0",|p|p.hidden=true).unwrap();
        assert_eq!(v.visible().next().unwrap().id,"1");
        let mut restarted=View{prefs:read_preferences(&path).unwrap(),hidden_only:true,..View::default()};
        restarted.scan(||Ok(devices(2)));
        assert_eq!(restarted.label(restarted.visible().next().unwrap()),"Mi mouse");
        set_preference(&mut restarted,&path,"0",|p|p.hidden=false).unwrap();
        assert_eq!(restarted.count(),0);
        assert_eq!(read_preferences(&path).unwrap()["0"].alias.as_deref(),Some("Mi mouse"));
        fs::remove_file(&path).unwrap(); fs::remove_dir(root).unwrap();
    }
    #[test] fn maximized_layout_centers_and_keeps_cards_compact() {
        let window=Layout::from(704,630);
        let max=Layout::from(1920,1010);
        assert_eq!(window.columns,2);
        assert_eq!(max.columns,3);
        assert_eq!(max.x*2+max.w,1920);
        assert!(max.w<=1140);
        assert!((0..PAGE).all(|i| {
            let (x,y,w,h)=max.card(i);
            x>=max.x && x+w<=max.x+max.w && y+h<max.h
        }));
    }
    #[test] fn device_preview_preference_survives_reload() {
        let root=std::env::temp_dir().join(format!("pulse-view-test-{}",std::process::id()));
        let path=root.join("dispositivos.json");
        let mut v=View::default();
        set_preference(&mut v,&path,"mouse-1",|p|p.rotating=true).unwrap();
        set_preference(&mut v,&path,"mouse-2",|p|p.model=2).unwrap();
        let mut restored=View{prefs:read_preferences(&path).unwrap(),..View::default()};
        assert!(restored.prefs["mouse-1"].rotating);
        assert_eq!(restored.prefs["mouse-1"].model,0);
        assert!(!restored.prefs["mouse-2"].rotating);
        assert_eq!(restored.prefs["mouse-2"].model,2);
        set_preference(&mut restored,&path,"mouse-1",|p|p.rotating=false).unwrap();
        assert!(!read_preferences(&path).unwrap().contains_key("mouse-1"));
        let old:Preference=serde_json::from_str(r#"{"alias":"Mi mouse","hidden":false,"model":1}"#).unwrap();
        assert_eq!(old.model,1);assert!(!old.rotating);
        fs::remove_file(path).unwrap();fs::remove_dir(root).unwrap();
    }
    #[test] fn label_constraints_allow_accents_but_no_control_codes() {
        assert!(valid_name("Teclado de Norvy")); assert!(valid_name("Ratón")); assert!(!valid_name("a\nb"));
        assert!(!valid_name(&"a".repeat(49)));
    }
}
