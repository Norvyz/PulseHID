use super::{io,Path,PathBuf,fs,write_preferences,BTreeMap};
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

// Fixed slots are stored separately so previously named profiles remain untouched.
pub fn path()->Option<PathBuf>{
    super::preference_path().map(|p|p.with_file_name("perfiles-fijos.json"))
}
fn load(p:&Path)->io::Result<Profiles>{
    match fs::read(p){
        Ok(b)=>serde_json::from_slice(&b).map_err(io::Error::other),
        Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(Profiles::new()),
        Err(e)=>Err(e),
    }
}
const KEYS:[&str;5]=["office","precision","gaming","media","reading"];
pub fn preset(p:Option<&Path>,index:usize)->io::Result<Settings>{
    let (_,default)=*PRESETS.get(index).ok_or_else(||io::Error::other("Perfil no válido"))?;
    let Some(path)=p else{return Ok(default)};
    let saved=load(path)?;
    Ok(saved.get(KEYS[index]).copied().filter(|value|value.valid()).unwrap_or(default))
}
pub fn save(p:&Path,index:usize,settings:Settings)->io::Result<()> {
    let key=*KEYS.get(index).filter(|_|settings.valid()).ok_or_else(||io::Error::other("Perfil no válido"))?;
    let mut data=load(p)?;
    data.insert(key.into(),settings);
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
    #[test] fn saves_only_the_selected_preset_and_preserves_legacy(){
        let dir=std::env::temp_dir().join(format!("pulso-fixed-{}",std::process::id()));
        let p=dir.join("perfiles-fijos.json");
        let legacy=dir.join("perfiles.json");
        fs::create_dir_all(&dir).unwrap();
        fs::write(&legacy,b"datos anteriores").unwrap();
        let a=Settings::parse("10","500","3").unwrap();
        let b=Settings::parse("15","300","Pantalla").unwrap();
        assert_eq!(preset(Some(&p),2).unwrap(),PRESETS[2].1);
        save(&p,2,a).unwrap();save(&p,0,a).unwrap();save(&p,2,b).unwrap();
        assert_eq!(preset(Some(&p),0).unwrap(),a);
        assert_eq!(preset(Some(&p),2).unwrap(),b);
        assert_eq!(preset(Some(&p),1).unwrap(),PRESETS[1].1);
        assert!(save(&p,50,b).is_err());
        assert_eq!(fs::read(&legacy).unwrap(),b"datos anteriores");
        fs::remove_file(p).unwrap();fs::remove_file(legacy).unwrap();let _=fs::remove_dir(dir);
    }
    #[test] fn presets_are_valid(){
        for (name,s) in PRESETS { assert!(s.valid(),"{name}"); }
    }
}
