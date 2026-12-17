const FIELD:u32=rgb(28,30,36);
const FIELD2:u32=rgb(36,39,48);
const GREEN:u32=rgb(92,214,132);
const ORANGE:u32=rgb(255,170,72);
const RED:u32=rgb(255,96,96);
const MODEL:usize=117;
const BATTERY_TIMER:usize=2;
const ANIM_TIMER:usize=3;
const PRESET:usize=130; // 130..135
const MODELS:[&str;4]=["Clásico","Gaming","Ergonómico","Compacto"];
fn level(p:u8)->u32 { if p>25{GREEN}else if p>10{ORANGE}else{RED} }
use windows_sys::Win32::Graphics::GdiPlus::{GdipAddPathArc,GdipClosePathFigure,GdipCreateFromHDC,GdipCreatePath,GdipCreatePen1,GdipCreateSolidFill,GdipDeleteBrush,GdipDeleteGraphics,GdipDeletePath,GdipDeletePen,GdipDrawPath,GdipFillPath,GdipSetSmoothingMode,GdiplusStartup,GdiplusStartupInput,FillModeAlternate,SmoothingModeAntiAlias,UnitPixel};
use std::collections::BTreeMap;
use super::{inventory, Kind, Scan, View};
use std::{mem::{size_of, zeroed}, ptr::{null, null_mut}};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::DwmSetWindowAttribute, Gdi::*},
    System::LibraryLoader::GetModuleHandleW,
    UI::{Controls::{DRAWITEMSTRUCT, ODT_BUTTON, ODS_SELECTED, ODS_DISABLED, ODS_FOCUS}, HiDpi::{GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2}, Input::KeyboardAndMouse::{EnableWindow, SetFocus}, WindowsAndMessaging::*},
};

const ADD: usize = 100;
const BACK: usize = 101;
const NEXT: usize = 102;
const INK: u32 = rgb(244,246,251);
const MUTED: u32 = rgb(150,158,175);
const SURFACE: u32 = rgb(34,37,46);
const SURFACE2: u32 = rgb(40,44,56);
const BACKGROUND: u32 = rgb(18,20,27);
const LINE: u32 = rgb(58,64,82);
const BLUE: u32 = rgb(120,170,255);
const TINT: u32 = rgb(48,54,70);
const ACCENT: u32 = rgb(106,140,255);
const ACCENT2: u32 = rgb(72,200,255);
const CYAN: u32 = rgb(20,40,70);
const INV: u32 = rgb(10,12,18);
const fn rgb(r:u32,g:u32,b:u32)->u32 { r | g<<8 | b<<16 }

fn w(s: &str)->Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
const CARD:usize=200;
const TOGGLE:usize=110;
const DETAIL_BACK:usize=111;
const SAVE:usize=112;
const APPLY:usize=113;
const RECHECK:usize=114;
const PROFILE_SAVE:usize=115;
const PROFILE_LOAD:usize=116;
const COLORS:usize=120;
const TIMER:usize=1;
const EDIT_LIMIT:u32=0x00c5;
const PALETTE:[(&str,(u8,u8,u8));4]=[
    ("Azul",(71,139,255)),("Violeta",(168,104,255)),("Verde",(69,204,148)),("Blanco",(255,255,255))
];
use crate::{Device,Layout,PAGE,valid_name,preference_path,read_preferences,set_preference};
use crate::hardware::{self,Capabilities,Light};
use crate::profiles::{self,Settings};
use std::{path::PathBuf,sync::mpsc::{self,Receiver,TryRecvError}};
struct State {
    view: View, add: HWND, back: HWND, next: HWND, toggle: HWND, detail_back: HWND,
    save:HWND, apply:HWND, recheck:HWND, cards:[HWND;PAGE], colors:[HWND;4],
    alias:HWND, speed:HWND, double:HWND, wheel:HWND, profile:HWND,
    profile_save:HWND, profile_load:HWND, edit_brush:HBRUSH, font:HFONT,
    selected:Option<Device>, path:Option<PathBuf>, caps:Option<Capabilities>,
    probe:Option<(String,Receiver<Capabilities>)>, color_done:Option<Receiver<bool>>,
    notice:String,
    model:HWND, batteries:BTreeMap<String,u8>, bat_rx:Option<Receiver<BTreeMap<String,u8>>>,
    presets:[HWND;5], angle:i32, active_preset:Option<usize>,
}
struct Canvas { dc: HDC, dpi: i32 }
impl Canvas {
    fn s(&self,n:i32)->i32 { n*self.dpi/96 }
    fn px(&self,n:i32)->i32 { n*96/self.dpi }
    fn r(&self,x:i32,y:i32,w:i32,h:i32)->RECT {
        RECT {left:self.s(x),top:self.s(y),right:self.s(x+w),bottom:self.s(y+h)}
    }
    unsafe fn round(&self,x:i32,y:i32,w:i32,h:i32, radius:i32, fill:u32, edge:u32) {
        let argb=|c:u32|0xff000000|(c&255)<<16|(c&0xff00)|(c>>16)&255;
        let rr=self.r(x,y,w,h);
        let (l,t,r,b)=(rr.left as f32,rr.top as f32,(rr.right-1) as f32,(rr.bottom-1) as f32);
        let d=(self.s(radius) as f32).min(r-l).min(b-t).max(1.0);
        let mut g=null_mut(); let mut path=null_mut(); let mut brush=null_mut(); let mut pen=null_mut();
        if GdipCreateFromHDC(self.dc,&mut g)!=0{return;}
        GdipSetSmoothingMode(g,SmoothingModeAntiAlias);
        GdipCreatePath(FillModeAlternate,&mut path);
        GdipAddPathArc(path,l,t,d,d,180.0,90.0); GdipAddPathArc(path,r-d,t,d,d,270.0,90.0);
        GdipAddPathArc(path,r-d,b-d,d,d,0.0,90.0); GdipAddPathArc(path,l,b-d,d,d,90.0,90.0);
        GdipClosePathFigure(path);
        GdipCreateSolidFill(argb(fill),&mut brush); GdipFillPath(g,brush.cast(),path);
        GdipCreatePen1(argb(edge),self.s(1).max(1) as f32,UnitPixel,&mut pen); GdipDrawPath(g,pen,path);
        GdipDeletePen(pen); GdipDeleteBrush(brush.cast()); GdipDeletePath(path); GdipDeleteGraphics(g);
    }
    // Ilustración según el modelo elegido, en una caja de 72x57.
    unsafe fn mouse(&self,x:i32,y:i32,model:u8,on:bool) {
        let c=if on{BLUE}else{MUTED}; let body=rgb(70,70,70);
        self.round(x,y,72,57,8,FIELD,LINE);
        let (bx,by,bw,bh)=match model{1=>(23,5,26,47),2=>(21,7,31,44),3=>(25,14,22,32),_=>(23,7,26,43)};
        if model==1{ self.round(x+18,y+24,9,20,6,body,c); self.round(x+45,y+24,9,20,6,body,c); }
        if model==2{ self.round(x+14,y+25,17,23,14,body,c); }
        self.round(x+bx,y+by,bw,bh,if model==1{18}else{bw},body,c);
        self.line(x+36,y+by+2,x+36,y+by+bh/3,c,1);
        self.round(x+34,y+by+5,5,9,4,c,c);
        if model==1{ self.line(x+29,y+40,x+36,y+44,c,2); self.line(x+36,y+44,x+43,y+40,c,2); }
    }
    
    // Mouse 3D grande girando (proyección isométrica simple). angle en grados.
    unsafe fn mouse3d(&self,cx:i32,cy:i32,model:u8,angle:i32,on:bool) {
        let accent=if on{ACCENT2}else{MUTED};
        let body_top=rgb(78,84,102); let body_side=rgb(48,52,64); let base=rgb(38,42,52);
        // sombra
        self.round(cx-78,cy+96,156,22,20,rgb(12,13,18),rgb(12,13,18));
        // anillo
        self.round(cx-96,cy-10,192,140,28,rgb(24,27,36),LINE);

        let a=(angle as f32).to_radians();
        let cos=a.cos(); let sin=a.sin();
        let (mw,mh,md)=match model{
            1=>(62.0,88.0,56.0), // gaming
            2=>(78.0,76.0,62.0), // ergonómico
            3=>(54.0,72.0,48.0), // compacto
            _=>(64.0,82.0,54.0), // clásico
        };
        let proj=|x:f32,y:f32,z:f32|->(i32,i32){
            let rx=x*cos - z*sin;
            let rz=x*sin + z*cos;
            let px=cx as f32 + rx;
            let py=cy as f32 - y + rz*0.28;
            (px as i32, py as i32)
        };
        let quad=|s:&Canvas,p:[(i32,i32);4],fill:u32,edge:u32|{
            let (minx,maxx)=p.iter().fold((i32::MAX,i32::MIN),|a,b|(a.0.min(b.0),a.1.max(b.0)));
            let (miny,maxy)=p.iter().fold((i32::MAX,i32::MIN),|a,b|(a.0.min(b.1),a.1.max(b.1)));
            let cxq=(minx+maxx)/2; let cyq=(miny+maxy)/2;
            let wq=(maxx-minx).max(2); let hq=(maxy-miny).max(2);
            s.round(cxq-wq/2,cyq-hq/2,wq,hq,(wq.min(hq)/4).max(2),fill,edge);
        };

        let top_y = mh/2.0;
        let bot_y = -mh/2.0;
        // base
        let b=[proj(-mw/2.0,bot_y,-md/2.0),proj(mw/2.0,bot_y,-md/2.0),proj(mw/2.0,bot_y,md/2.0),proj(-mw/2.0,bot_y,md/2.0)];
        quad(self,b,base,LINE);
        // lados
        let front = sin >= 0.0;
        let right = cos >= 0.0;
        if front {
            let f=[proj(-mw/2.0,bot_y,md/2.0),proj(mw/2.0,bot_y,md/2.0),proj(mw/2.0,top_y,md/2.0),proj(-mw/2.0,top_y,md/2.0)];
            quad(self,f,body_side,LINE);
        } else {
            let bk=[proj(mw/2.0,bot_y,-md/2.0),proj(-mw/2.0,bot_y,-md/2.0),proj(-mw/2.0,top_y,-md/2.0),proj(mw/2.0,top_y,-md/2.0)];
            quad(self,bk,body_side,LINE);
        }
        if right {
            let ri=[proj(mw/2.0,bot_y,md/2.0),proj(mw/2.0,bot_y,-md/2.0),proj(mw/2.0,top_y,-md/2.0),proj(mw/2.0,top_y,md/2.0)];
            quad(self,ri,rgb(42,46,58),LINE);
        } else {
            let le=[proj(-mw/2.0,bot_y,-md/2.0),proj(-mw/2.0,bot_y,md/2.0),proj(-mw/2.0,top_y,md/2.0),proj(-mw/2.0,top_y,-md/2.0)];
            quad(self,le,rgb(42,46,58),LINE);
        }
        // tapa
        let t=[proj(-mw/2.0,top_y,-md/2.0),proj(mw/2.0,top_y,-md/2.0),proj(mw/2.0,top_y,md/2.0),proj(-mw/2.0,top_y,md/2.0)];
        quad(self,t,body_top,accent);

        // rueda y división
        let (wx,wy)=proj(0.0,top_y+1.0,md*0.1);
        self.round(wx-6,wy-16,12,22,6,accent,accent);
        self.round(wx-3,wy-13,6,10,3,INK,INK);
        let (l1x,l1y)=proj(0.0,top_y+1.0,md*0.45);
        let (l2x,l2y)=proj(0.0,top_y+1.0,-md*0.05);
        self.line(l1x,l1y,l2x,l2y,LINE,1);

        match model {
            1 => { // gaming
                let (gx,gy)=proj(0.0,bot_y+10.0,md/2.0+1.0);
                self.round(gx-18,gy-3,36,6,3,accent,accent);
                let side = if right { mw/2.0+1.0 } else { -mw/2.0-1.0 };
                let (sx,sy)=proj(side,0.0,0.0);
                self.round(sx-2,sy-10,4,20,2,accent,accent);
            }
            2 => { // ergonómico
                let side = if right { -mw/2.0-2.0 } else { mw/2.0+2.0 };
                let (tx,ty)=proj(side,-5.0,0.0);
                self.round(tx-8,ty-18,16,36,10,rgb(56,60,72),accent);
            }
            3 => { // compacto
                let (dx,dy)=proj(0.0,top_y+1.0,-md*0.25);
                self.round(dx-4,dy-2,8,4,2,accent,accent);
            }
            _ => { // clásico
                let (bx1,by1)=proj(-mw*0.22,top_y+1.0,md*0.2);
                let (bx2,by2)=proj(mw*0.22,top_y+1.0,md*0.2);
                self.round(bx1-10,by1-10,20,20,6,rgb(70,76,92),LINE);
                self.round(bx2-10,by2-10,20,20,6,rgb(70,76,92),LINE);
            }
        }

        let label=MODELS.get(model as usize).copied().unwrap_or("Mouse");
        self.text(label,cx-60,cy+118,120,22,13,700,if on{INK}else{MUTED},DT_CENTER);
        self.text("vista 3D · girando",cx-70,cy+138,140,16,10,500,MUTED,DT_CENTER);
    }unsafe fn battery(&self,x:i32,y:i32,p:u8) {
        self.round(x,y+3,28,14,5,FIELD,MUTED); self.round(x+28,y+7,3,6,2,MUTED,MUTED);
        self.round(x+2,y+5,(24*i32::from(p)/100).max(2),10,3,level(p),level(p));
        self.text(&format!("{p}%"),x+36,y,44,20,13,700,level(p),DT_LEFT);
    }
    unsafe fn line(&self,x:i32,y:i32,x2:i32,y2:i32,color:u32,weight:i32) {
        let pen=CreatePen(PS_SOLID,self.s(weight).max(1),color);
        let old=SelectObject(self.dc,pen);
        MoveToEx(self.dc,self.s(x),self.s(y),null_mut());
        LineTo(self.dc,self.s(x2),self.s(y2));
        SelectObject(self.dc,old); DeleteObject(pen);
    }
    unsafe fn text(&self,s:&str,x:i32,y:i32,width:i32,height:i32, size:i32, weight:i32, color:u32, align:u32) {
        let text=w(s);
        let face=w("Segoe UI Variable Text");
        let font=CreateFontW(-self.s(size),0,0,0,weight,0,0,0,1,0,0,5,0,face.as_ptr());
        let old=SelectObject(self.dc,font);
        SetBkMode(self.dc,TRANSPARENT as i32);
        SetTextColor(self.dc,color);
        let mut rr=self.r(x,y,width,height);
        DrawTextW(self.dc,text.as_ptr(),-1,&mut rr,DT_SINGLELINE|DT_VCENTER|DT_NOPREFIX|DT_END_ELLIPSIS|align);
        SelectObject(self.dc,old); DeleteObject(font);
    }
}

pub fn run() {
    let verify=std::env::args_os().any(|p|p=="--verificar");
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let mut token=0; let mut input:GdiplusStartupInput=zeroed(); input.GdiplusVersion=1;
        GdiplusStartup(&mut token,&input,null_mut());
        let instance=GetModuleHandleW(null());
        let class=w("PulsoHID.Native");
        let icon_data=include_bytes!("../assets/window-icon.bin");
        let icon=CreateIconFromResourceEx(icon_data.as_ptr(),icon_data.len() as u32,1,0x00030000,48,48,0);
        let wc=WNDCLASSW {
            style:CS_HREDRAW|CS_VREDRAW, lpfnWndProc:Some(proc), hInstance:instance,
            hCursor:LoadCursorW(null_mut(),IDC_ARROW), hIcon:if icon.is_null(){LoadIconW(null_mut(),IDI_APPLICATION)}else{icon},
            lpszClassName:class.as_ptr(), ..zeroed()
        };
        if RegisterClassW(&wc)==0 { if verify{std::process::exit(10);} return; }
        let title=w("PulsoHID");
        let dpi=windows_sys::Win32::UI::HiDpi::GetDpiForSystem().max(96) as i32;
        let hwnd=CreateWindowExW(0,class.as_ptr(),title.as_ptr(),WS_OVERLAPPEDWINDOW|WS_CLIPCHILDREN,
            CW_USEDEFAULT,CW_USEDEFAULT,1040*dpi/96,742*dpi/96,null_mut(),null_mut(),instance,null());
        if hwnd.is_null() {
            if verify {std::process::exit(11);}
            let msg=w("No fue posible abrir la ventana de PulsoHID.");
            MessageBoxW(null_mut(),msg.as_ptr(),title.as_ptr(),MB_ICONERROR);
            return;
        }
        let dark=1i32;
        let _=DwmSetWindowAttribute(hwnd,20,(&dark as *const i32).cast(),size_of::<i32>() as u32);
        let caption=BACKGROUND;
        let _=DwmSetWindowAttribute(hwnd,35,(&caption as *const u32).cast(),size_of::<u32>() as u32);
        let corners=2i32;
        let _=DwmSetWindowAttribute(hwnd,33,(&corners as *const i32).cast(),size_of::<i32>() as u32);
        if verify {
            let p=GetWindowLongPtrW(hwnd,GWLP_USERDATA) as *const State;
            let code=if p.is_null(){12}
            else{
                SendMessageW(hwnd,WM_COMMAND,ADD,(*p).add as isize);
                match &(*p).view.scan{
                    Scan::Done(list) if !list.is_empty()&&list.iter().all(|d|d.kind==Kind::Mouse)=>{
                        SendMessageW(hwnd,WM_COMMAND,CARD,(*p).cards[0] as isize);
                        if (*p).selected.is_some()&&hardware::settings().is_some(){0}else{15}
                    },
                    Scan::Done(_)=>14,
                    _=>13,
                }
            };
            DestroyWindow(hwnd);
            std::process::exit(code);
        }
        ShowWindow(hwnd,SW_SHOWNORMAL);
        UpdateWindow(hwnd);
        let mut msg:MSG=zeroed();
        while GetMessageW(&mut msg,null_mut(),0,0)>0 {
            if msg.message==WM_KEYDOWN && msg.wParam==13 {
                let p=GetWindowLongPtrW(hwnd,GWLP_USERDATA) as *const State;
                let focused=windows_sys::Win32::UI::Input::KeyboardAndMouse::GetFocus();
                if !p.is_null() {
                    let target=if focused==(*p).alias{(*p).save}
                        else if focused==(*p).profile{(*p).profile_save}
                        else if [(*p).speed,(*p).double,(*p).wheel].contains(&focused){(*p).apply}
                        else{focused};
                    if (*p).is_button(target) {
                        SendMessageW(target,BM_CLICK,0,0);
                        continue;
                    }
                }
            }
            if IsDialogMessageW(hwnd,&msg)==0 { TranslateMessage(&msg); DispatchMessageW(&msg); }
        }
    }
}
unsafe fn button(parent:HWND,id:usize,label:&str)->HWND {
    CreateWindowExW(0,w("BUTTON").as_ptr(),w(label).as_ptr(),WS_CHILD|WS_TABSTOP|BS_OWNERDRAW as u32,
        0,0,0,0,parent,id as HMENU,GetModuleHandleW(null()),null())
}
unsafe fn dpi(hwnd:HWND)->i32 { GetDpiForWindow(hwnd).max(96) as i32 }
impl State {
    fn is_button(&self,h:HWND)->bool {
        [self.add,self.back,self.next,self.toggle,self.detail_back,self.save,self.apply,self.recheck,self.model,self.profile_save,self.profile_load].contains(&h)
            || self.cards.contains(&h)||self.colors.contains(&h)||self.presets.contains(&h)
    }
    fn edit_allowed(&self)->bool { self.path.is_some() }
}
unsafe fn hwnd_layout(hwnd:HWND)->Layout {
    let mut r:RECT=zeroed(); GetClientRect(hwnd,&mut r);
    let d=dpi(hwnd); Layout::from(r.right*96/d,r.bottom*96/d)
}
unsafe fn show(h:HWND,vis:bool){ ShowWindow(h,if vis{SW_SHOWNA}else{SW_HIDE}); }
unsafe fn edit(parent:HWND,id:usize,len:usize)->HWND {
    let h=CreateWindowExW(0,w("EDIT").as_ptr(),w("").as_ptr(),WS_CHILD|WS_TABSTOP|ES_AUTOHSCROLL as u32,
        0,0,0,0,parent,id as HMENU,GetModuleHandleW(null()),null());
    if !h.is_null(){SendMessageW(h,EDIT_LIMIT,len,0);}
    h
}
unsafe fn layout(hwnd:HWND,s:&State) {
    let l=hwnd_layout(hwnd);
    let d=dpi(hwnd);
    let detail=s.selected.is_some();
    let grid=!detail;
    let mv=|h:HWND,x:i32,y:i32,width:i32,height:i32,visible:bool| {
        MoveWindow(h,x*d/96,y*d/96,width*d/96,height*d/96,1);
        show(h,visible);
    };
    let x=l.x; let end=l.x+l.w; let cw=l.pair(); let right=x+cw+16;
    mv(s.add,end-178,104,178,44,grid);
    mv(s.toggle,end-172,164,172,34,grid&&s.view.hidden_count()>0);
    if grid {
        let label=if s.view.hidden_only{"Ver visibles".into()}else{format!("Ocultos ({})",s.view.hidden_count())};
        SetWindowTextW(s.toggle,w(&label).as_ptr());
    }
    for (i,h) in s.cards.iter().enumerate(){
        let (cx,cy,ww,hh)=l.card(i);
        let item=if grid {s.view.visible().nth(i)}else{None};
        if let Some(dev)=item {SetWindowTextW(*h,w(&s.view.label(dev)).as_ptr());}
        mv(*h,cx,cy,ww,hh,item.is_some());
    }
    let pagy=545;
    let pag=grid&&s.view.pages()>1;
    mv(s.back,end-164,pagy,76,33,pag); mv(s.next,end-81,pagy,81,33,pag);
    EnableWindow(s.back,i32::from(s.view.page>0));
    EnableWindow(s.next,i32::from(s.view.page+1<s.view.pages()));

    // Detalle: cabecera
    mv(s.detail_back,end-120,104,120,42,detail);
    mv(s.model,end-290,104,160,42,detail);

    // Columna izquierda: ajustes + perfiles
    mv(s.speed,x+cw-96,251,76,30,detail);
    mv(s.double,x+cw-96,293,76,30,detail);
    mv(s.wheel,x+cw-96,335,76,30,detail);
    mv(s.apply,x+20,384,cw-40,38,detail);
    // 5 perfiles predeterminados como chips
    let chip_w=(cw-40-16)/5;
    for (i,h) in s.presets.iter().enumerate(){
        mv(*h,x+20+i as i32*(chip_w+4),475,chip_w,34,detail);
    }
    mv(s.profile,x+20,520,cw-40,32,detail);
    let half=(cw-46)/2;
    mv(s.profile_save,x+20,559,half,34,detail);
    mv(s.profile_load,x+26+half,559,half,34,detail);
    EnableWindow(s.profile_save,i32::from(s.path.is_some()));
    EnableWindow(s.profile_load,i32::from(s.path.is_some()));

    // Columna derecha: vista 3D + nombre + batería + RGB
    mv(s.alias,right+20,417,cw-123,34,detail); mv(s.save,right+cw-94,416,75,36,detail);
    EnableWindow(s.save,i32::from(s.edit_allowed()));
    mv(s.recheck,right+20,500,154,31,detail);
    EnableWindow(s.recheck,i32::from(s.probe.is_none()));
    let ready=s.caps.as_ref().is_some_and(|c|matches!(c.light,Light::Ready(_)));
    let cchip=(cw-51)/4;
    for (i,h) in s.colors.iter().enumerate(){
        mv(*h,right+19+i as i32*(cchip+4),596,cchip,34,detail&&ready);
        EnableWindow(*h,i32::from(s.color_done.is_none()));
    }
}

unsafe fn paint(hwnd:HWND,s:&State) {
    let mut ps:PAINTSTRUCT=zeroed(); let target=BeginPaint(hwnd,&mut ps);
    let mut r:RECT=zeroed(); GetClientRect(hwnd,&mut r);
    let dc=CreateCompatibleDC(target);
    let bitmap=CreateCompatibleBitmap(target,r.right.max(1),r.bottom.max(1));
    let buffered=!dc.is_null()&&!bitmap.is_null();
    let old=if buffered{SelectObject(dc,bitmap)}else{null_mut()};
    let c=Canvas{dc:if buffered{dc}else{target},dpi:dpi(hwnd)};
    let l=Layout::from(c.px(r.right),c.px(r.bottom)); let x=l.x; let end=x+l.w;
    let bg=CreateSolidBrush(BACKGROUND); FillRect(c.dc,&r,bg); DeleteObject(bg);

    // Header premium
    c.round(x,18,44,44,14,ACCENT,ACCENT);
    c.line(x+10,40,x+16,40,INV,2); c.line(x+16,40,x+20,32,INV,2);
    c.line(x+20,32,x+26,48,CYAN,2); c.line(x+26,48,x+31,39,CYAN,2); c.line(x+31,39,x+36,39,INV,2);
    c.text("PulsoHID",x+56,20,200,34,24,700,INK,DT_LEFT);
    c.text("Control premium para tu mouse",x+56,52,320,20,12,400,MUTED,DT_LEFT);
    c.round(end-140,24,140,30,12,TINT,LINE);
    c.text("WINDOWS  ·  v0.5",end-135,26,130,26,10,700,BLUE,DT_CENTER);
    c.line(x,82,end,82,LINE,1);

    if let Some(dev)=&s.selected {
        let title=s.view.label(dev);
        let cw=l.pair(); let right=x+cw+16;
        // hero area
        c.text(&title,x+96,96,l.w-420,44,30,700,INK,DT_LEFT);
        let status=if dev.connected{"Conectado"}else{"Desconectado"};
        c.round(x+96,142,110,24,10,TINT,LINE);
        c.text(status,x+96,142,110,24,11,600,if dev.connected{GREEN}else{ORANGE},DT_CENTER);
        c.text(&format!("{}  ·  {}",dev.bus,dev.detail),x+214,142,l.w-520,24,12,400,MUTED,DT_LEFT);
        c.mouse(x,100,s.view.prefs.get(&dev.id).map_or(0,|p|p.model),dev.connected);

        // Paneles
        c.round(x,186,cw,250,18,SURFACE,LINE);      // ajustes
        c.round(x,448,cw,192,18,SURFACE,LINE);      // perfiles
        c.round(right,186,cw,266,18,SURFACE,LINE);  // vista 3D
        c.round(right,464,cw,80,18,SURFACE,LINE);   // batería
        c.round(right,556,cw,84,18,SURFACE,LINE);   // RGB

        // Campos
        for h in [s.alias,s.speed,s.double,s.wheel,s.profile]{
            let mut b:RECT=zeroed(); GetWindowRect(h,&mut b);
            let mut p=POINT{x:b.left,y:b.top}; ScreenToClient(hwnd,&mut p);
            let (fx,fy,fw,fh)=(c.px(p.x),c.px(p.y),c.px(b.right-b.left),c.px(b.bottom-b.top));
            c.round(fx-8,fy-3,fw+16,fh+6,8,FIELD,LINE);
            c.line(fx-6,fy+fh+2,fx+fw+6,fy+fh+2,ACCENT2,1);
        }

        // Ajustes
        c.text("Ajustes del mouse",x+20,198,cw-40,28,20,700,INK,DT_LEFT);
        c.text("Cambios globales de Windows. El DPI físico no se modifica.",x+20,224,cw-40,18,12,400,MUTED,DT_LEFT);
        for (title,caption,y) in [
            ("Velocidad del puntero","1 a 20 · sensibilidad del sistema",251),
            ("Doble clic","Milisegundos · menor = más rápido",293),
            ("Rueda vertical","Líneas (0-100) o “Pantalla”",335),
        ]{
            c.text(title,x+20,y,cw-140,18,14,650,INK,DT_LEFT);
            c.text(caption,x+20,y+18,cw-140,16,11,400,MUTED,DT_LEFT);
        }

        // Perfiles
        c.text("Perfiles rápidos",x+20,458,cw-40,28,20,700,INK,DT_LEFT);
        c.text("Elige uno, ajústalo y guarda si quieres. Aplicar no se hace solo.",x+20,484,cw-160,16,11,400,MUTED,DT_LEFT);
        c.text("Nombre del perfil",x+20,512,cw-40,15,11,500,MUTED,DT_LEFT);

        // Vista 3D
        c.text("Modelo del mouse",right+20,198,cw-40,28,20,700,INK,DT_LEFT);
        c.text("Vista previa según el tipo. Cambia el modelo con el botón.",right+20,224,cw-40,18,12,400,MUTED,DT_LEFT);
        let model=s.view.prefs.get(&dev.id).map_or(0,|p|p.model);
        c.mouse3d(right+cw/2,320,model,s.angle,dev.connected);
        c.text("Nombre en PulsoHID",right+20,392,cw-40,22,15,650,INK,DT_LEFT);
        c.text("Vacío para volver al nombre genérico.",right+20,442,cw-40,18,11,400,MUTED,DT_LEFT);

        // Batería
        c.text("Batería",right+20,472,cw-40,24,18,700,INK,DT_LEFT);
        match s.caps.as_ref().and_then(|c2|c2.battery) {
            Some(p)=>{
                c.battery(right+20,500,p);
                c.text(if p>25{"Buen nivel"}else if p>10{"Batería baja"}else{"Cargar pronto"},right+120,500,cw-150,20,12,600,level(p),DT_LEFT);
                c.round(right+20,526,cw-40,8,6,FIELD,FIELD);
                c.round(right+20,526,((cw-40)*i32::from(p)/100).max(8),8,6,level(p),level(p));
            }
            None=>c.text(if s.probe.is_some(){"Comprobando..."}else{"Windows no reporta porcentaje para este mouse."},right+20,502,cw-40,26,12,400,MUTED,DT_LEFT),
        }

        // RGB
        c.text("Iluminación RGB",right+20,564,cw-40,24,18,700,INK,DT_LEFT);
        let light= match s.caps.as_ref().map(|c2|&c2.light){
           Some(Light::Ready(_))=>"Disponible por Iluminación dinámica de Windows.",
           Some(Light::Disabled)=>"Compatible, pero Windows no permite controlarla ahora.",
           None if s.probe.is_some()=>"Buscando interfaz de iluminación...",
           _=>"Windows no expone control RGB para este dispositivo.",
        };
        c.text(light,right+20,586,cw-40,16,11,400,MUTED,DT_LEFT);
    } else {
        c.text("Mis mouse",x,96,l.w-220,54,40,700,INK,DT_LEFT);
        c.text("Un centro limpio y premium para detectar, nombrar y ajustar tus mouse.",x,150,l.w-220,26,15,400,MUTED,DT_LEFT);
        let label=if s.view.hidden_only{"OCULTOS EN PULSOHID"}else{"MOUSE DETECTADOS"};
        c.text(label,x,190,l.w-210,22,11,700,ACCENT2,DT_LEFT);
        let empty=match &s.view.scan {
            Scan::Waiting=>Some(("Empieza con Buscar mouse","PulsoHID solo busca dispositivos cuando tú lo indicas.")),
            Scan::Failed=>Some(("No pudimos buscar dispositivos","Revisa la conexión y vuelve a intentarlo.")),
            Scan::Done(_) if s.view.count()==0&&s.view.hidden_only=>Some(("No hay periféricos ocultos","Vuelve a la lista de visibles.")),
            Scan::Done(_) if s.view.count()==0=>Some(("No hay mouse visibles","Conecta un mouse o revisa la lista de ocultos.")),
            _=>None,
        };
        if let Some((a,b))=empty {
            let dy=((l.h-660)/3).clamp(0,125);
            c.round(x,220+dy,l.w,280,22,SURFACE,LINE);
            let mx=x+l.w/2;
            c.round(mx-34,262+dy,68,68,20,TINT,LINE);
            c.line(mx-14,296+dy,mx+14,296+dy,ACCENT2,2);c.line(mx,282+dy,mx,310+dy,ACCENT2,2);
            c.text(a,x+20,344+dy,l.w-40,42,26,700,INK,DT_CENTER);
            c.text(b,x+20,388+dy,l.w-40,32,14,400,MUTED,DT_CENTER);
        } else {
            let count=s.view.count();
            c.text(&format!("{count} dispositivos  ·  Página {} de {}",s.view.page+1,s.view.pages()),x,548,l.w-180,29,13,500,MUTED,DT_LEFT);
        }
    }
    let bottom=(l.h-46).max(610);
    c.line(x,bottom,end,bottom,LINE,1);
    let hint=if !s.notice.is_empty(){&s.notice}
        else if s.selected.is_some(){"Los perfiles rápidos cargan valores al instante; solo “Aplicar a Windows” cambia el sistema."}
        else{"Clic para configurar · Clic derecho para renombrar u ocultar."};
    c.text(hint,x,bottom+8,l.w,24,12,500,MUTED,DT_LEFT);
    if buffered { BitBlt(target,0,0,r.right,r.bottom,dc,0,0,SRCCOPY); SelectObject(dc,old); }
    if !bitmap.is_null(){DeleteObject(bitmap);}
    if !dc.is_null(){DeleteDC(dc);}
    EndPaint(hwnd,&ps);
}
unsafe fn field(h:HWND)->String {
    let n=GetWindowTextLengthW(h).clamp(0,150);
    let mut text=vec![0u16;n as usize+1];
    let got=GetWindowTextW(h,text.as_mut_ptr(),n+1).max(0);
    String::from_utf16_lossy(&text[..got as usize])
}
unsafe fn put_values(s:&State,p:Settings){
    for (h,value) in [(s.speed,p.speed.to_string()),(s.double,p.double_ms.to_string()),(s.wheel,p.scroll_label())]{
        SetWindowTextW(h,w(&value).as_ptr());
    }
}
unsafe fn values(s:&State)->Option<Settings>{Settings::parse(&field(s.speed),&field(s.double),&field(s.wheel))}
unsafe fn load_profile(hwnd:HWND,s:&mut State){
    let Some(path)=profiles::path() else{return;};
    let data=match profiles::load(&path){
        Ok(data)=>data,Err(_)=>{s.notice="No se pudieron leer los perfiles.".into();return;}
    };
    if data.is_empty(){s.notice="Aún no hay perfiles guardados.".into();return;}
    let menu=CreatePopupMenu();if menu.is_null(){return;}
    for (i,name) in data.keys().enumerate(){AppendMenuW(menu,MF_STRING,i+1,w(&name.replace('&',"&&")).as_ptr());}
    let mut rect:RECT=zeroed();GetWindowRect(s.profile_load,&mut rect);
    let choice=TrackPopupMenu(menu,TPM_RETURNCMD,rect.left,rect.bottom,0,hwnd,null());
    DestroyMenu(menu);
    if choice>0{
        if let Some((name,p))=data.iter().nth(choice as usize-1){
            if !p.valid(){s.notice="Ese perfil tiene valores no válidos.".into();return;}
            SetWindowTextW(s.profile,w(name).as_ptr());put_values(s,*p);
            s.notice=format!("Perfil «{name}» cargado. Pulsa Aplicar para usarlo.");
        }
    }
}
unsafe fn start_probe(hwnd:HWND,s:&mut State) {
    if s.probe.is_some(){return;}
    let Some(d)=s.selected.clone() else{return;};
    let id=d.id.clone();
    let (tx,rx)=mpsc::channel();
    s.probe=Some((id,rx));
    std::thread::spawn(move||hardware::probe(&d,|result|{let _=tx.send(result);}));
    SetTimer(hwnd,TIMER,110,None);
}
unsafe fn refresh(hwnd:HWND,s:&mut State) {
    let page=s.view.page;
    let found=inventory::devices();
    s.view.scan(||found.map(|f|crate::merge(f,&crate::load_known())));
    s.view.step(page as isize);
    if let Scan::Done(list)=&s.view.scan{
        if crate::save_known(list).is_err(){s.notice="No se pudo guardar la lista de mouse.".into();}
    }
    start_batteries(hwnd,s);
}
unsafe fn start_batteries(hwnd:HWND,s:&mut State) {
    if s.bat_rx.is_some(){return;}
    let list:Vec<Device>=s.view.all().iter().filter(|d|d.connected).cloned().collect();
    let (tx,rx)=mpsc::channel(); s.bat_rx=Some(rx);
    std::thread::spawn(move||{let _=tx.send(list.iter().filter_map(|d|hardware::battery_of(d).map(|p|(d.id.clone(),p))).collect());});
    SetTimer(hwnd,TIMER,110,None);
}
unsafe fn open(hwnd:HWND,s:&mut State,dev:Device,focus_alias:bool) {
    s.notice.clear(); s.caps=None;
    let alias=s.view.prefs.get(&dev.id).and_then(|p|p.alias.as_deref()).unwrap_or("");
    SetWindowTextW(s.alias,w(alias).as_ptr());
    if let Some(values)=hardware::settings(){ put_values(s,values); }
    else{for h in [s.speed,s.double,s.wheel]{SetWindowTextW(h,w("").as_ptr());}}
    SetWindowTextW(s.profile,w("").as_ptr());
    s.selected=Some(dev);
    start_probe(hwnd,s); layout(hwnd,s);
    SetFocus(if focus_alias{s.alias}else{s.detail_back});
}
unsafe fn set_hidden(s:&mut State,dev:&Device,hidden:bool) {
    let Some(path)=s.path.as_ref() else{s.notice="No se encontró la carpeta de datos del usuario.".into();return;};
    match set_preference(&mut s.view,path,&dev.id,|p|p.hidden=hidden) {
        Ok(())=>{s.notice=if hidden{"Oculto en PulsoHID. No se quitó de Windows.".into()}
            else{"Periférico restaurado en la lista de visibles.".into()}; if s.view.hidden_count()==0{s.view.hidden_only=false;}},
        Err(_)=>s.notice="No se pudo guardar el cambio. La lista quedó intacta.".into(),
    }
}
unsafe fn sync(s:&mut State,hwnd:HWND) {
    if let Some((id,rx))=&s.probe {
        let got=match rx.try_recv(){
            Ok(c)=>Some(c),Err(TryRecvError::Disconnected)=>Some(Capabilities::default()),_=>None,
        };
        if let Some(result)=got{
            let same=s.selected.as_ref().is_some_and(|d|d.id==*id);
            s.probe=None;
            if same{s.caps=Some(result);}
            else if s.selected.is_some(){start_probe(hwnd,s);}
            layout(hwnd,s); InvalidateRect(hwnd,null(),0);
        }
    }
    if let Some(rx)=&s.color_done {
        let got=match rx.try_recv(){Ok(b)=>Some(b),Err(TryRecvError::Disconnected)=>Some(false),_=>None};
        if let Some(ok)=got{
            s.color_done=None;
            if s.selected.is_some(){s.notice=if ok{"Color enviado al dispositivo.".into()}
                else{"Windows no permitió cambiar el color. Revisa Iluminación dinámica.".into()};}
            layout(hwnd,s); InvalidateRect(hwnd,null(),0);
        }
    }
    if let Some(rx)=&s.bat_rx {
        let got=match rx.try_recv(){Ok(b)=>Some(b),Err(TryRecvError::Disconnected)=>Some(BTreeMap::new()),_=>None};
        if let Some(found)=got{s.batteries=found;s.bat_rx=None;layout(hwnd,s);InvalidateRect(hwnd,null(),0);
            for h in s.cards{InvalidateRect(h,null(),0);}}
    }
    if s.probe.is_none()&&s.color_done.is_none()&&s.bat_rx.is_none(){KillTimer(hwnd,TIMER);}
}

unsafe fn context(hwnd:HWND,s:&mut State,target:HWND,point:LPARAM) {
    if s.selected.is_some(){return;}
    let mut pos:POINT=zeroed();
    let index=if let Some(i)=s.cards.iter().position(|h|*h==target){Some(i)}
    else if point!=-1{
        pos.x=(point & 0xffff) as i16 as i32; pos.y=((point>>16)&0xffff) as i16 as i32;
        s.cards.iter().position(|h| {
            if IsWindowVisible(*h)==0{return false;}
            let mut b:RECT=zeroed(); GetWindowRect(*h,&mut b); PtInRect(&b,pos)!=0
        })
    }else{None};
    let Some(i)=index else{return;};
    let Some(dev)=s.view.visible().nth(i).cloned() else{return;};
    if point==-1{let mut b:RECT=zeroed();GetWindowRect(s.cards[i],&mut b); pos=POINT{x:b.left+10,y:b.bottom-4};}
    else{pos.x=(point & 0xffff) as i16 as i32;pos.y=((point>>16)&0xffff) as i16 as i32;}
    let menu=CreatePopupMenu(); if menu.is_null(){return;}
    AppendMenuW(menu,MF_STRING,1,w("Cambiar nombre…").as_ptr());
    AppendMenuW(menu,MF_STRING,2,w(if s.view.hidden(&dev.id){"Restaurar en PulsoHID"}else{"Quitar de PulsoHID"}).as_ptr());
    let choice=TrackPopupMenu(menu,TPM_RETURNCMD|TPM_RIGHTBUTTON,pos.x,pos.y,0,hwnd,null());
    DestroyMenu(menu);
    match choice{
        1=>open(hwnd,s,dev,true),
        2=>{let hidden=!s.view.hidden(&dev.id);set_hidden(s,&dev,hidden);layout(hwnd,s);SetFocus(s.add);},
        _=>{},
    }
    InvalidateRect(hwnd,null(),0);
}

unsafe fn owner(hwnd:HWND,s:&State,di:&DRAWITEMSTRUCT)->LRESULT {
    if di.CtlType!=ODT_BUTTON{return 0;}
    let c=Canvas{dc:di.hDC,dpi:dpi(hwnd)}; let r=di.rcItem;
    let bg=CreateSolidBrush(BACKGROUND); FillRect(c.dc,&r,bg); DeleteObject(bg);
    let ww=c.px(r.right-r.left); let hh=c.px(r.bottom-r.top);
    let active=di.itemState&ODS_SELECTED!=0;
    let disabled=di.itemState&ODS_DISABLED!=0;
    let focus=di.itemState&ODS_FOCUS!=0;
    let id=di.CtlID as usize;
    if (CARD..CARD+PAGE).contains(&id) {
        if let Some(dev)=s.view.visible().nth(id-CARD){
            let color=if active{TINT}else{SURFACE};
            c.round(0,0,ww,hh,16,color,if focus{ACCENT2}else{LINE});
            c.mouse(14,18,s.view.prefs.get(&dev.id).map_or(0,|p|p.model),dev.connected);
            if let Some(p)=s.batteries.get(&dev.id){c.battery(ww-96,66,*p);}
            c.text(&s.view.label(dev),100,12,ww-120,31,19,700,INK,DT_LEFT);
            c.text(if dev.connected{dev.detail.as_str()}else{"Desconectado"},100,46,ww-120,19,12,400,MUTED,DT_LEFT);
            let pill=if s.view.hidden(&dev.id){"Oculto"}else{dev.bus};
            let pillc=if dev.connected{ACCENT2}else{ORANGE};
            c.text(pill,100,68,ww-200,18,11,700,pillc,DT_LEFT);
        }
        return 1;
    }
    // chips de perfiles predeterminados
    if (PRESET..PRESET+5).contains(&id) {
        let idx=id-PRESET;
        let selected=s.active_preset==Some(idx);
        let color=if active{TINT}else if selected{rgb(44,58,96)}else{SURFACE2};
        let edge=if selected||focus{ACCENT2}else{LINE};
        c.round(0,0,ww,hh,10,color,edge);
        let label=profiles::PRESETS[idx].0;
        c.text(label,4,0,ww-8,hh,11,700,if selected{INK}else{MUTED},DT_CENTER);
        return 1;
    }
    let primary=id==ADD||id==SAVE||id==APPLY;
    let color=if disabled{rgb(26,28,34)}else if active{TINT}else if primary{ACCENT}else{SURFACE2};
    let edge=if focus{ACCENT2}else if primary&&!disabled{color}else{LINE};
    c.round(0,0,ww,hh,10,color,edge);
    let (label,start)=if id==ADD{
        c.line(14,hh/2,28,hh/2,INV,2); c.line(21,hh/2-7,21,hh/2+7,INV,2);
        ("Buscar mouse".to_string(),34)
    }else if (COLORS..COLORS+4).contains(&id) {
        let (name,(red,green,blue))=PALETTE[id-COLORS];
        let hue=rgb(red.into(),green.into(),blue.into());
        c.round(8,hh/2-5,10,10,6,hue,hue);(name.to_string(),22)
    }else{(field(di.hwndItem),4)};
    c.text(&label,start,0,ww-start-4,hh,if id==ADD{14}else{12},700,
        if disabled{MUTED}else if primary{INV}else{INK},if id==ADD||(COLORS..COLORS+4).contains(&id){DT_LEFT}else{DT_CENTER});
    1
}

unsafe extern "system" fn proc(hwnd:HWND,msg:u32,wp:WPARAM,lp:LPARAM)->LRESULT {
    let p=GetWindowLongPtrW(hwnd,GWLP_USERDATA) as *mut State;
    match msg{
        WM_CREATE=>{
            let path=preference_path();
            let mut view=View::default();
            let mut notice=String::new();
            if let Some(path)=&path{match read_preferences(path){
                Ok(prefs)=>view.prefs=prefs,Err(_)=>notice="No se pudieron leer los nombres y ocultos guardados.".into(),
            }}
            let font=CreateFontW(-(15*dpi(hwnd)/96),0,0,0,400,0,0,0,1,0,0,5,0,w("Segoe UI Variable Text").as_ptr());
                        let state=Box::new(State{view,path,notice,
                add:button(hwnd,ADD,"+ Buscar mouse"),back:button(hwnd,BACK,"Anterior"),
                next:button(hwnd,NEXT,"Siguiente"),toggle:button(hwnd,TOGGLE,"Ocultos"),
                detail_back:button(hwnd,DETAIL_BACK,"← Volver"),save:button(hwnd,SAVE,"Guardar"),
                apply:button(hwnd,APPLY,"Aplicar a Windows"),recheck:button(hwnd,RECHECK,"Comprobar de nuevo"),
                cards:std::array::from_fn(|i|button(hwnd,CARD+i,"Dispositivo")),
                colors:std::array::from_fn(|i|button(hwnd,COLORS+i,PALETTE[i].0)),
                alias:edit(hwnd,300,96),speed:edit(hwnd,301,2),double:edit(hwnd,302,4),wheel:edit(hwnd,303,8),profile:edit(hwnd,304,96),
                profile_save:button(hwnd,PROFILE_SAVE,"Guardar perfil"),profile_load:button(hwnd,PROFILE_LOAD,"Cargar perfil"),
                edit_brush:CreateSolidBrush(FIELD),font,
                selected:None,caps:None,probe:None,color_done:None,
                model:button(hwnd,MODEL,"Cambiar modelo"),batteries:BTreeMap::new(),bat_rx:None,
                presets:std::array::from_fn(|i|button(hwnd,PRESET+i,profiles::PRESETS[i].0)),
                angle:0,active_preset:None});
            if [state.add,state.alias,state.speed,state.double,state.wheel,state.profile,state.profile_save,state.profile_load].iter().any(|h|h.is_null()){return -1;}
            for h in [state.alias,state.speed,state.double,state.wheel,state.profile]{SendMessageW(h,WM_SETFONT,font as usize,1);}
            let state=Box::into_raw(state);
            SetWindowLongPtrW(hwnd,GWLP_USERDATA,state as isize);
            if !crate::load_known().is_empty(){refresh(hwnd,&mut *state);}
            SetTimer(hwnd,BATTERY_TIMER,60000,None);
            SetTimer(hwnd,ANIM_TIMER,45,None);
            layout(hwnd,&*state);
            0
        }
        WM_SETFOCUS if !p.is_null()=>{SetFocus(if (*p).selected.is_some(){(*p).detail_back}else{(*p).add});0}
        WM_GETMINMAXINFO=>{
            let mm=&mut *(lp as *mut MINMAXINFO);let d=dpi(hwnd);
            mm.ptMinTrackSize.x=980*d/96;mm.ptMinTrackSize.y=760*d/96;0
        }
        WM_DPICHANGED if !p.is_null()=>{
            let r=&*(lp as *const RECT);
            SetWindowPos(hwnd,null_mut(),r.left,r.top,r.right-r.left,r.bottom-r.top,SWP_NOZORDER|SWP_NOACTIVATE);
            let new=CreateFontW(-(15*dpi(hwnd)/96),0,0,0,400,0,0,0,1,0,0,5,0,w("Segoe UI Variable Text").as_ptr());
            for h in [(*p).alias,(*p).speed,(*p).double,(*p).wheel,(*p).profile]{SendMessageW(h,WM_SETFONT,new as usize,1);}
            DeleteObject((*p).font);(*p).font=new;
            layout(hwnd,&*p);InvalidateRect(hwnd,null(),0);0
        }
        WM_SIZE if !p.is_null()=>{layout(hwnd,&*p);InvalidateRect(hwnd,null(),0);0}
        WM_COMMAND if !p.is_null()&&lp!=0&&(wp>>16)==0=>{
            let s=&mut *p;let id=wp&65535;
            match id{
                ADD=>{s.notice.clear();refresh(hwnd,s);if s.view.hidden_count()==0{s.view.hidden_only=false;}},
                BACK=>s.view.step(-1),
                NEXT=>s.view.step(1),
                TOGGLE=>{s.view.hidden_only=!s.view.hidden_only;s.view.page=0;s.notice.clear();},
                DETAIL_BACK=>{s.selected=None;s.caps=None;s.notice.clear();layout(hwnd,s);SetFocus(s.add);},
                RECHECK=>{if s.probe.is_none(){s.caps=None;s.notice.clear();start_probe(hwnd,s);}},
                MODEL=>{
                    if let (Some(d),Some(path))=(&s.selected,&s.path){
                        let next=(s.view.prefs.get(&d.id).map_or(0,|p|p.model)+1)%4;
                        s.notice=if set_preference(&mut s.view,path,&d.id,|p|p.model=next).is_ok(){format!("Modelo: {}",MODELS[next as usize])}
                            else{"No se pudo guardar el modelo.".into()};
                    }
                }
                SAVE=>{
                    if let (Some(d),Some(path))=(&s.selected,&s.path){
                        let raw=field(s.alias); let label=raw.trim();
                        if valid_name(label){
                            let new=(!label.is_empty()).then(||label.to_string());
                            s.notice=if set_preference(&mut s.view,path,&d.id,|p|p.alias=new).is_ok(){"Nombre actualizado.".into()}
                                else{"No se pudo guardar el nombre.".into()};
                        }else{s.notice="Usa como máximo 48 caracteres y evita saltos de línea.".into();}
                    }
                }
                APPLY=>{
                    s.notice=match values(s){
                        Some(p)=>match hardware::apply_settings(p){ Ok(())=>"Ajustes globales de Windows aplicados.".into(),Err(e)=>e.into() },
                        None=>"Revisa los valores: puntero 1–20; doble clic 1–5000 ms; rueda 0–100 o Pantalla.".into()
                    };
                }
                PROFILE_SAVE=>{
                    let name=field(s.profile);
                    s.notice=match (profiles::path(),values(s)){
                        (_,_) if name.trim().is_empty()||!valid_name(name.trim())=>"Ponle un nombre de máximo 48 caracteres.".into(),
                        (Some(path),Some(p))=>match profiles::save(&path,&name,p){
                            Ok(())=>format!("Perfil «{}» guardado. Windows no cambió.",name.trim()),
                            Err(e)=>format!("No se pudo guardar el perfil: {e}")
                        },
                        (_,None)=>"Corrige los valores de puntero, doble clic y rueda.".into(),
                        _=>"No se encontró la carpeta local de perfiles.".into()
                    };
                }
                PROFILE_LOAD=>load_profile(hwnd,s),
                PRESET..=134=>{
                    let idx=id-PRESET;
                    let (name,p)=profiles::PRESETS[idx];
                    put_values(s,p);
                    SetWindowTextW(s.profile,w(name).as_ptr());
                    s.active_preset=Some(idx);
                    s.notice=format!("Perfil \"{}\" cargado. Ajusta lo que quieras y pulsa Aplicar.",name);
                }
                COLORS..=123=>{
                    if s.color_done.is_none(){
                        if let Some(Capabilities{light:Light::Ready(lamp),..})=&s.caps{
                            let lamp=lamp.clone(); let color=PALETTE[id-COLORS].1;
                            let (tx,rx)=mpsc::channel();
                            s.color_done=Some(rx);SetTimer(hwnd,TIMER,110,None);
                            std::thread::spawn(move||{let _=tx.send(hardware::color(&lamp,color));});
                        }
                    }
                }
                CARD..=205=>{
                    let d=s.view.visible().nth(id-CARD).cloned();
                    if let Some(d)=d{open(hwnd,s,d,false);}
                }
                _=>return DefWindowProcW(hwnd,msg,wp,lp),
            }
            layout(hwnd,s);InvalidateRect(hwnd,null(),0);0
        }
        WM_CONTEXTMENU if !p.is_null()=>{context(hwnd,&mut *p,wp as HWND,lp);0}
        WM_TIMER if !p.is_null()&&wp==BATTERY_TIMER=>{start_batteries(hwnd,&mut *p);0}
        WM_TIMER if !p.is_null()&&wp==ANIM_TIMER=>{
            let s=&mut *p;
            if s.selected.is_some(){ s.angle=(s.angle+3)%360; InvalidateRect(hwnd,null(),0); }
            0
        }
        WM_DEVICECHANGE if !p.is_null()&&wp==7=>{
            let s=&mut *p;
            if matches!(s.view.scan,Scan::Done(_)){
                refresh(hwnd,s);
                if let Some(sel)=&mut s.selected{if let Some(d)=s.view.all().iter().find(|d|d.id==sel.id){*sel=d.clone();}}
                layout(hwnd,s);InvalidateRect(hwnd,null(),0);
            }
            1
        }
        WM_TIMER if !p.is_null()&&wp==TIMER=>{sync(&mut *p,hwnd);0}
        WM_DRAWITEM if !p.is_null()&&lp!=0=>owner(hwnd,&*p,&*(lp as *const DRAWITEMSTRUCT)),
        WM_CTLCOLOREDIT if !p.is_null()=>{
            let dc=wp as HDC;SetTextColor(dc,INK);SetBkColor(dc,FIELD);(*p).edit_brush as isize
        }
        WM_PAINT if !p.is_null()=>{paint(hwnd,&*p);0}
        WM_ERASEBKGND=>1,
        WM_DESTROY=>{PostQuitMessage(0);0}
        WM_NCDESTROY=>{
            if !p.is_null(){
                SetWindowLongPtrW(hwnd,GWLP_USERDATA,0);let s=Box::from_raw(p);
                DeleteObject(s.font); DeleteObject(s.edit_brush);
            }
            DefWindowProcW(hwnd,msg,wp,lp)
        }
        _=>DefWindowProcW(hwnd,msg,wp,lp),
    }
}
