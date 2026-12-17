use super::{io,Path,PathBuf,fs,valid_name,write_preferences,BTreeMap};
use serde::{Deserialize,Serialize};

#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Settings { pub speed:u8, pub double_ms:u32, pub wheel:u32 }
impl Settings {
    pub fn valid(self)->bool {
        (1..=20).contains(&self.speed) && (1..=5000).contains(&self.double_ms) &&
        (self.wheel<=100 || self.wheel==u32::MAX)
    }
    pub fn parse(speed:&str,double:&str,wheel:&str)->Option<Self> {
        let wheel=wheel.trim();
        let p=Self{speed:speed.trim().parse().ok()?,double_ms:double.trim().parse().ok()?,
            wheel:if wheel.eq_ignore_ascii_case("pantalla"){u32::MAX}else{wheel.parse().ok()?}};
        p.valid().then_some(p)
    }
    pub fn scroll_label(self)->String {
        if self.wheel==u32::MAX{"Pantalla".into()}else{self.wheel.to_string()}
    }
}
pub type Profiles=BTreeMap<String,Settings>;

// 5 perfiles predeterminados para que el usuario elija, ajuste y guarde si quiere.
pub const PRESETS:[(&str,Settings);5]=[
    ("Oficina",   Settings{speed:10,double_ms:500,wheel:3}),
    ("Precisión", Settings{speed:4, double_ms:600,wheel:1}),
    ("Gaming",    Settings{speed:14,double_ms:350,wheel:3}),
    ("Multimedia",Settings{speed:10,double_ms:500,wheel:u32::MAX}),
    ("Lectura",   Settings{speed:8, double_ms:500,wheel:1}),
];

pub fn path()->Option<PathBuf>{super::preference_path().map(|p|p.with_file_name("perfiles.json"))}
pub fn load(p:&Path)->io::Result<Profiles>{
    match fs::read(p){
        Ok(b)=>serde_json::from_slice(&b).map_err(io::Error::other),
        Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(Profiles::new()),
        Err(e)=>Err(e),
    }
}
pub fn save(p:&Path,name:&str,settings:Settings)->io::Result<()> {
    let name=name.trim();
    if name.is_empty()||!valid_name(name)||!settings.valid(){return Err(io::Error::other("Perfil no vǭlido"));}
    let mut data=load(p)?;
    if data.len()>=50 && !data.contains_key(name){return Err(io::Error::other("Mǭximo 50 perfiles"));}
    data.insert(name.into(),settings);
    write_preferences(p,&data)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn supports_page_and_disabled_scroll(){
        assert_eq!(Settings::parse("15","500","Pantalla").unwrap().wheel,u32::MAX);
        assert!(Settings::parse("1","900","0").is_some());
        assert!(Settings::parse("21","500","3").is_none());
        assert!(Settings::parse("10","0","3").is_none());
        assert!(Settings::parse("10","500","101").is_none());
    }
    #[test] fn saves_named_profiles_without_changing_others(){
        let dir=std::env::temp_dir().join(format!("pulso-profiles-{}",std::process::id()));
        let p=dir.join("test.json");
        let a=Settings::parse("10","500","3").unwrap();
        let b=Settings::parse("15","300","Pantalla").unwrap();
        save(&p,"Trabajo",a).unwrap();save(&p,"Juego",b).unwrap();save(&p,"Trabajo",b).unwrap();
        assert_eq!(load(&p).unwrap(),Profiles::from([("Juego".into(),b),("Trabajo".into(),b)]));
        fs::remove_file(p).unwrap();let _=fs::remove_dir(dir);
    }
    #[test] fn presets_are_valid(){
        for (name,s) in PRESETS { assert!(s.valid(),"{name}"); }
    }
}
