const FIELD:u32=rgb(16,21,31);
const GREEN:u32=rgb(101,213,161);
const ORANGE:u32=rgb(248,186,117);
const RED:u32=rgb(255,96,96);
const MODEL:usize=117;
const ROTATE:usize=118;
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
    UI::{Controls::{DRAWITEMSTRUCT, ODT_BUTTON, ODS_SELECTED, ODS_DISABLED, ODS_FOCUS}, HiDpi::{GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2}, Input::KeyboardAndMouse::{EnableWindow, GetFocus, SetFocus, TrackMouseEvent, TRACKMOUSEEVENT, TME_LEAVE}, WindowsAndMessaging::*},
};

const ADD: usize = 100;
const BACK: usize = 101;
const NEXT: usize = 102;
const INK: u32 = rgb(237,243,253);
const MUTED: u32 = rgb(167,180,202);
const SURFACE: u32 = rgb(22,29,42);
const SURFACE2: u32 = rgb(31,40,57);
const BACKGROUND: u32 = rgb(13,18,28);
const LINE: u32 = rgb(39,50,70);
const BLUE: u32 = rgb(139,188,255);
const TINT: u32 = rgb(37,52,78);
const ACCENT: u32 = rgb(132,181,252);
const ACCENT2: u32 = rgb(101,166,255);
const CYAN: u32 = rgb(160,212,255);
const INV: u32 = rgb(9,21,38);
const fn rgb(r:u32,g:u32,b:u32)->u32 { r | g<<8 | b<<16 }
const CAPTION:u32=rgb(15,21,32);
const SELECTED:u32=rgb(36,65,103);
const BUTTON_HOVER:u32=rgb(43,58,80);
const WM_LEAVE:u32=0x02a3;
fn blend(a:u32,b:u32,n:u32,d:u32)->u32{
    let f=|shift:u32| ((((a>>shift)&255)*(d-n)+((b>>shift)&255)*n)/d)<<shift;
    f(0)|f(8)|f(16)
}
// comctl32 keeps the standard keyboard/UI automation behavior of our BUTTON controls.
type ButtonSubclass=unsafe extern "system" fn(HWND,u32,WPARAM,LPARAM,usize,usize)->LRESULT;
#[link(name="comctl32")]
extern "system"{
    fn SetWindowSubclass(hwnd:HWND,proc:Option<ButtonSubclass>,id:usize,reference:usize)->i32;
    fn RemoveWindowSubclass(hwnd:HWND,proc:Option<ButtonSubclass>,id:usize)->i32;
    fn DefSubclassProc(hwnd:HWND,msg:u32,wp:WPARAM,lp:LPARAM)->LRESULT;
}
unsafe extern "system" fn button_mouse(hwnd:HWND,msg:u32,wp:WPARAM,lp:LPARAM,id:usize,_:usize)->LRESULT{
    match msg {
        WM_MOUSEMOVE if GetWindowLongPtrW(hwnd,GWLP_USERDATA)==0=>{
            let mut track=TRACKMOUSEEVENT{cbSize:size_of::<TRACKMOUSEEVENT>() as u32,dwFlags:TME_LEAVE,hwndTrack:hwnd,dwHoverTime:0};
            if TrackMouseEvent(&mut track)!=0 {
                SetWindowLongPtrW(hwnd,GWLP_USERDATA,1);
                InvalidateRect(hwnd,null(),0);
            }
        }
        WM_LEAVE|WM_SHOWWINDOW if msg==WM_LEAVE||wp==0=>{
            SetWindowLongPtrW(hwnd,GWLP_USERDATA,0);
            InvalidateRect(hwnd,null(),0);
        }
        WM_NCDESTROY=>{RemoveWindowSubclass(hwnd,Some(button_mouse),id);}
        _=>{}
    }
    DefSubclassProc(hwnd,msg,wp,lp)
}

fn w(s: &str)->Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
const CARD:usize=200;
const TOGGLE:usize=110;
const DETAIL_BACK:usize=111;
const SAVE:usize=112;
const APPLY:usize=113;
const RECHECK:usize=114;
const PROFILE_SAVE:usize=115;
const COLORS:usize=120;
const TIMER:usize=1;
const EDIT_LIMIT:u32=0x00c5;
const EM_SETMARGINS_LOCAL:u32=0x00d3;
const PALETTE:[(&str,(u8,u8,u8));4]=[
    ("Azul",(71,139,255)),("Violeta",(168,104,255)),("Verde",(69,204,148)),("Blanco",(255,255,255))
];
use crate::{Device,Layout,PAGE,valid_name,preference_path,read_preferences,set_preference};
use crate::hardware::{self,Capabilities,Light};
use crate::profiles::{self,Settings};
use crate::mouse_preview::{self, Shape};
use std::{path::PathBuf,sync::mpsc::{self,Receiver,TryRecvError}};
struct State {
    view: View, add: HWND, back: HWND, next: HWND, toggle: HWND, detail_back: HWND,
    save:HWND, apply:HWND, recheck:HWND, cards:[HWND;PAGE], colors:[HWND;4],
    alias:HWND, speed:HWND, double:HWND, wheel:HWND,
    profile_save:HWND, rotate:HWND, edit_brush:HBRUSH, font:HFONT,
    selected:Option<Device>, path:Option<PathBuf>, caps:Option<Capabilities>,
    probe:Option<(String,Receiver<Capabilities>)>, color_done:Option<Receiver<bool>>,
    notice:String,
    model:HWND, batteries:BTreeMap<String,u8>, bat_rx:Option<Receiver<BTreeMap<String,u8>>>,
    presets:[HWND;5], angle:f32, rotating:bool, active_preset:Option<usize>,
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
    unsafe fn panel(&self,x:i32,y:i32,w:i32,h:i32){
        self.round(x,y+3,w,h,19,rgb(9,14,23),rgb(9,14,23));
        self.round(x,y,w,h,19,SURFACE,LINE);
    }
    unsafe fn gradient(&self, x:i32,y:i32,w:i32,h:i32,radius:i32,left:u32,right:u32){
        let r=self.r(x,y,w,h);
        let save=SaveDC(self.dc);
        if save==0{self.round(x,y,w,h,radius,left,left);return;}
        let clip=CreateRoundRectRgn(r.left,r.top,r.right+1,r.bottom+1,self.s(radius),self.s(radius));
        if clip.is_null(){RestoreDC(self.dc,save);self.round(x,y,w,h,radius,left,left);return;}
        ExtSelectClipRgn(self.dc,clip,RGN_AND);
        for i in 0..36 {
            let brush=CreateSolidBrush(blend(left,right,i as u32,35));
            let strip=RECT{left:r.left+(r.right-r.left)*i/36,
                right:r.left+(r.right-r.left)*(i+1)/36,top:r.top,bottom:r.bottom};
            FillRect(self.dc,&strip,brush);DeleteObject(brush);
        }
        RestoreDC(self.dc,save);DeleteObject(clip);
    }
    unsafe fn input_box(&self,handle:HWND,x:i32,y:i32,w:i32,h:i32){
        let focused=GetFocus()==handle;
        self.round(x,y,w,h,10,FIELD,if focused{ACCENT2}else{LINE});
        if focused{self.line(x+8,y+h-2,x+w-8,y+h-2,ACCENT2,1);}
    }
    unsafe fn badge(&self,text:&str,x:i32,y:i32,w:i32,color:u32){
        self.round(x,y,w,24,12,blend(color,FIELD,8,10),blend(color,FIELD,7,10));
        self.text(text,x+5,y,w-10,24,11,650,color,DT_CENTER);
    }
    // Ilustración según el modelo elegido, en una caja de 72x57.
    unsafe fn mouse(&self,x:i32,y:i32,model:u8,on:bool) {
        let c=if on{BLUE}else{MUTED}; let body=rgb(35,52,78);
        self.round(x,y,72,57,15,TINT,TINT);
        let (bx,by,bw,bh)=match model{1=>(23,5,26,47),2=>(21,7,31,44),3=>(25,14,22,32),_=>(23,7,26,43)};
        if model==1{ self.round(x+18,y+24,9,20,6,body,c); self.round(x+45,y+24,9,20,6,body,c); }
        if model==2{ self.round(x+14,y+25,17,23,14,body,c); }
        self.round(x+bx,y+by,bw,bh,if model==1{18}else{bw},body,c);
        self.line(x+36,y+by+2,x+36,y+by+bh/3,c,1);
        self.round(x+34,y+by+5,5,9,4,c,c);
        if model==1{ self.line(x+29,y+40,x+36,y+44,c,2); self.line(x+36,y+44,x+43,y+40,c,2); }
    }
    
    unsafe fn model(&self, rect:(i32,i32,i32,i32), model:u8, angle:f32) {
        let (x,y,width,height)=rect;
        self.gradient(x,y,width,height,16,rgb(15,22,36),rgb(24,36,57));
        let cx=x+width/2;
        for i in 0..4{
            let half=width*(15+i*8)/100;
            self.line(cx-half,y+height-18+i*3,cx+half,y+height-18+i*3,rgb(32,48,72),1);
        }
        let shape=match model{1=>Shape::Gaming,2=>Shape::Ergonomic,_=>Shape::Classic};
        let inset=if model==3{18}else{0};
        let pen=SelectObject(self.dc,GetStockObject(NULL_PEN));
        mouse_preview::draw(shape,angle,(x+8+inset,y+4+inset/2,width-16-2*inset,height-8-inset),|points,(r,g,b)|{
            let mut polygon=[POINT{x:0,y:0};16];
            if points.len()>polygon.len(){return;}
            for (dst,&(px,py)) in polygon.iter_mut().zip(points){
                *dst=POINT{x:self.s(px),y:self.s(py)};
            }
            let brush=CreateSolidBrush(rgb(r.into(),g.into(),b.into()));
            if !brush.is_null(){
                let previous=SelectObject(self.dc,brush);
                Polygon(self.dc,polygon.as_ptr(),points.len() as i32);
                SelectObject(self.dc,previous);
                DeleteObject(brush);
            }
        });
        SelectObject(self.dc,pen);
    }
    unsafe fn battery(&self,x:i32,y:i32,p:u8) {
        self.round(x,y+3,28,14,5,FIELD,MUTED); self.round(x+28,y+7,3,6,2,MUTED,MUTED);
        if p>0{self.round(x+2,y+5,(24*i32::from(p)/100).max(1),10,3,level(p),level(p));}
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
        let title=w("PulseHID");
        let dpi=windows_sys::Win32::UI::HiDpi::GetDpiForSystem().max(96) as i32;
        let hwnd=CreateWindowExW(0,class.as_ptr(),title.as_ptr(),WS_OVERLAPPEDWINDOW|WS_CLIPCHILDREN,
            CW_USEDEFAULT,CW_USEDEFAULT,1060*dpi/96,735*dpi/96,null_mut(),null_mut(),instance,null());
        if hwnd.is_null() {
            if verify {std::process::exit(11);}
            let msg=w("No fue posible abrir la ventana de PulsoHID.");
            MessageBoxW(null_mut(),msg.as_ptr(),title.as_ptr(),MB_ICONERROR);
            return;
        }
        let dark=1i32;
        let _=DwmSetWindowAttribute(hwnd,20,(&dark as *const i32).cast(),size_of::<i32>() as u32);
        // Windows 11 keeps its standard snap and caption buttons.
        let _=DwmSetWindowAttribute(hwnd,35,(&CAPTION as *const u32).cast(),size_of::<u32>() as u32);
        let _=DwmSetWindowAttribute(hwnd,36,(&INK as *const u32).cast(),size_of::<u32>() as u32);
        let _=DwmSetWindowAttribute(hwnd,34,(&LINE as *const u32).cast(),size_of::<u32>() as u32);
        let corners=2i32;
        let _=DwmSetWindowAttribute(hwnd,33,(&corners as *const i32).cast(),size_of::<i32>() as u32);
        if verify {
            let p=GetWindowLongPtrW(hwnd,GWLP_USERDATA) as *mut State;
            let code=if p.is_null(){12}
            else{
                SendMessageW(hwnd,WM_COMMAND,ADD,(*p).add as isize);
                match &(*p).view.scan{
                    Scan::Done(list) if !list.is_empty()&&list.iter().all(|d|d.kind==Kind::Mouse)=>{
                        SendMessageW(hwnd,WM_COMMAND,CARD,(*p).cards[0] as isize);
                        if (*p).selected.is_none()||hardware::settings().is_none(){15}
                        else {
                            SendMessageW(hwnd,WM_COMMAND,PRESET+2,(*p).presets[2] as isize);
                            let first=(*p).active_preset==Some(2);
                            SendMessageW(hwnd,WM_COMMAND,PRESET+1,(*p).presets[1] as isize);
                            if !first||(*p).active_preset!=Some(1)||values(&*p).is_none(){16}
                            else {
                                if !verify_preview_preferences(hwnd,p){17}
                                else if !control_bounds(hwnd,&*p){18}
                                else {
                                    let d=GetDpiForWindow(hwnd).max(96) as i32;
                                    SetWindowPos(hwnd,null_mut(),0,0,745*d/96,675*d/96,SWP_NOMOVE|SWP_NOZORDER|SWP_NOACTIVATE);
                                    if control_bounds(hwnd,&*p){0}else{19}
                                }
                            }
                        }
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
    let h=CreateWindowExW(0,w("BUTTON").as_ptr(),w(label).as_ptr(),WS_CHILD|WS_TABSTOP|BS_OWNERDRAW as u32,
        0,0,0,0,parent,id as HMENU,GetModuleHandleW(null()),null());
    if !h.is_null(){SetWindowSubclass(h,Some(button_mouse),1,0);}
    h
}
unsafe fn dpi(hwnd:HWND)->i32 { GetDpiForWindow(hwnd).max(96) as i32 }
impl State {
    fn is_button(&self,h:HWND)->bool {
        [self.add,self.back,self.next,self.toggle,self.detail_back,self.save,self.apply,self.recheck,self.model,self.profile_save,self.rotate].contains(&h)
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
    mv(s.add,end-193,120,172,42,grid);
    mv(s.toggle,end-138,200,138,29,grid&&s.view.hidden_count()>0);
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
    let pagy=553;
    let pag=grid&&s.view.pages()>1;
    mv(s.back,end-164,pagy,76,33,pag); mv(s.next,end-81,pagy,81,33,pag);
    EnableWindow(s.back,i32::from(s.view.page>0));
    EnableWindow(s.next,i32::from(s.view.page+1<s.view.pages()));

    // The same grid is used by controls and painted cards.
    mv(s.detail_back,end-130,107,112,37,detail);
    for (i,h) in s.presets.iter().enumerate(){
        let (count,col,y)=if i<3{(3,i as i32,219)}else{(2,(i-3) as i32,256)};
        let width=(cw-36-(count-1)*6)/count;
        mv(*h,x+18+col*(width+6),y,width,31,detail);
    }

    for (h,y) in [(s.speed,369),(s.double,417),(s.wheel,465)] {
        mv(h,x+cw-118,y+6,87,23,detail);
        SendMessageW(h,EM_SETMARGINS_LOCAL,3,7|(7<<16));
    }
    let action=(cw-42)/2;
    mv(s.profile_save,x+18,524,action,36,detail);
    mv(s.apply,x+24+action,524,cw-42-action,36,detail);
    EnableWindow(s.profile_save,i32::from(s.active_preset.is_some()&&s.path.is_some()));

    let half=(cw-42)/2;
    mv(s.model,right+18,377,half,32,detail);
    mv(s.rotate,right+24+half,377,cw-42-half,32,detail);
    SetWindowTextW(s.rotate,w(if s.rotating{"Pausar giro"}else{"Girar modelo"}).as_ptr());
    EnableWindow(s.model,i32::from(s.path.is_some()));
    EnableWindow(s.rotate,i32::from(s.path.is_some()));
    mv(s.alias,right+23,469,cw-136,23,detail);
    SendMessageW(s.alias,EM_SETMARGINS_LOCAL,3,7|(7<<16));
    mv(s.save,right+cw-96,463,78,34,detail);
    EnableWindow(s.save,i32::from(s.edit_allowed()));
    mv(s.recheck,right+cw-112,510,94,28,detail);
    EnableWindow(s.recheck,i32::from(s.probe.is_none()&&s.selected.as_ref().is_some_and(|d|d.connected)));
    let ready=s.caps.as_ref().is_some_and(|c|matches!(c.light,Light::Ready(_)));
    let cchip=(cw-76-12)/4;
    for (i,h) in s.colors.iter().enumerate(){
        mv(*h,right+58+i as i32*(cchip+4),552,cchip,29,detail&&ready);
        EnableWindow(*h,i32::from(s.color_done.is_none()));
    }
}

unsafe fn paint(hwnd:HWND,s:&State) {
    let mut ps:PAINTSTRUCT=zeroed(); let target=BeginPaint(hwnd,&mut ps);
    let l=hwnd_layout(hwnd);
    if let Some(dev)=&s.selected {
        let clip=preview_rect(&l,dpi(hwnd));
        let r=ps.rcPaint;
        if r.left>=clip.left&&r.top>=clip.top&&r.right<=clip.right&&r.bottom<=clip.bottom {
            let width=clip.right-clip.left;let height=clip.bottom-clip.top;
            let dc=CreateCompatibleDC(target);let bitmap=CreateCompatibleBitmap(target,width,height);
            if !dc.is_null()&&!bitmap.is_null(){
                let old=SelectObject(dc,bitmap);
                let b=CreateSolidBrush(SURFACE);
                let rect=RECT{left:0,top:0,right:width,bottom:height};
                FillRect(dc,&rect,b);DeleteObject(b);
                let c=Canvas{dc,dpi:dpi(hwnd)};
                c.model((0,0,c.px(width),c.px(height)),
                    s.view.prefs.get(&dev.id).map_or(0,|p|p.model),s.angle);
                BitBlt(target,clip.left,clip.top,width,height,dc,0,0,SRCCOPY);
                SelectObject(dc,old);DeleteObject(bitmap);DeleteDC(dc);
                EndPaint(hwnd,&ps);return;
            }
            if !bitmap.is_null(){DeleteObject(bitmap);}
            if !dc.is_null(){DeleteDC(dc);}
        }
    }

    let mut r:RECT=zeroed(); GetClientRect(hwnd,&mut r);
    let dc=CreateCompatibleDC(target);
    let bitmap=CreateCompatibleBitmap(target,r.right.max(1),r.bottom.max(1));
    let buffered=!dc.is_null()&&!bitmap.is_null();
    let old=if buffered{SelectObject(dc,bitmap)}else{null_mut()};
    let c=Canvas{dc:if buffered{dc}else{target},dpi:dpi(hwnd)};
    let l=Layout::from(c.px(r.right),c.px(r.bottom));
    scene(s,&c,&l,&r);
    if buffered { BitBlt(target,0,0,r.right,r.bottom,dc,0,0,SRCCOPY); SelectObject(dc,old); }
    if !bitmap.is_null(){DeleteObject(bitmap);}
    if !dc.is_null(){DeleteDC(dc);}
    EndPaint(hwnd,&ps);
}
unsafe fn scene(s:&State,c:&Canvas,l:&Layout,r:&RECT){
    let x=l.x;let end=x+l.w;
    let bg=CreateSolidBrush(BACKGROUND); FillRect(c.dc,r,bg); DeleteObject(bg);

    let header=CreateSolidBrush(CAPTION);
    let top=c.r(0,0,c.px(r.right)+1,71);
    FillRect(c.dc,&top,header);DeleteObject(header);
    c.gradient(x,17,37,37,12,rgb(124,189,255),rgb(105,134,236));
    c.line(x+7,36,x+13,36,INV,2); c.line(x+13,36,x+17,28,INV,2);
    c.line(x+17,28,x+22,43,INV,2); c.line(x+22,43,x+26,35,INV,2); c.line(x+26,35,x+31,35,INV,2);
    c.text("PulseHID",x+49,15,114,39,22,700,INK,DT_LEFT);
    c.line(x+153,25,x+153,47,LINE,1);
    c.text("Dispositivos",x+165,17,120,37,13,600,MUTED,DT_LEFT);
    c.badge("VISTA PREVIA",end-102,24,102,BLUE);
    c.line(0,70,c.px(r.right),70,LINE,1);

    if let Some(dev)=&s.selected {
        let title=s.view.label(dev);
        let cw=l.pair(); let right=x+cw+16;
        let status=if dev.connected{"Conectado"}else{"Desconectado"};
        c.gradient(x,85,l.w,73,18,rgb(23,35,55),rgb(30,43,68));
        c.mouse(x+13,93,s.view.prefs.get(&dev.id).map_or(0,|p|p.model),dev.connected);
        c.text(&title,x+100,91,l.w-255,35,28,700,INK,DT_LEFT);
        c.badge(status,x+100,126,96,if dev.connected{GREEN}else{ORANGE});
        c.text(&format!("{}  ·  {}",dev.bus,dev.detail),x+205,125,l.w-350,24,12,400,MUTED,DT_LEFT);

        c.panel(x,169,cw,145);
        c.panel(x,326,cw,262);
        c.panel(right,169,cw,253);
        c.panel(right,434,cw,154);

        c.text("Perfiles",x+18,181,cw-36,27,20,700,INK,DT_LEFT);
        c.text("MODO DE USO",x+cw-118,183,100,24,10,650,BLUE,DT_RIGHT);
        c.text("Elige un perfil como punto de partida.",x+18,289,cw-36,18,12,400,MUTED,DT_LEFT);

        let label=s.active_preset.map(|i|profiles::PRESETS[i].0).unwrap_or("Valores de Windows");
        c.text(label,x+18,334,cw-36,30,20,700,INK,DT_LEFT);
        for ((title,caption),y) in [
            ("Velocidad del puntero","1 a 20"),
            ("Doble clic","Milisegundos, 1 a 5000"),
            ("Rueda vertical","0 a 100 líneas o Pantalla"),
        ].into_iter().zip([369,417,465]){
            let h=match y{369=>s.speed,417=>s.double,_=>s.wheel};
            c.text(title,x+18,y,cw-150,18,14,650,INK,DT_LEFT);
            c.text(caption,x+18,y+18,cw-150,17,11,400,MUTED,DT_LEFT);
            c.input_box(h,x+cw-125,y-1,107,35);
            c.line(x+18,y+42,x+cw-18,y+42,LINE,1);
        }
        c.text("Aplicar cambia Windows, no el DPI del sensor.",x+18,563,cw-36,19,11,400,MUTED,DT_LEFT);

        let model=s.view.prefs.get(&dev.id).map_or(0,|p|p.model);
        c.text("Vista 3D",right+18,181,cw/2,27,20,700,INK,DT_LEFT);
        c.text(MODELS.get(model as usize).copied().unwrap_or(MODELS[0]),right+cw/2,185,cw/2-18,22,12,650,ACCENT2,DT_RIGHT);
        c.model(preview_box(&l),model,s.angle);

        c.text("Nombre del dispositivo",right+18,442,cw-36,20,13,650,INK,DT_LEFT);
        c.input_box(s.alias,right+18,462,cw-125,35);
        c.line(right+18,504,right+cw-18,504,LINE,1);
        c.text("Batería",right+18,513,49,22,12,700,INK,DT_LEFT);
        let battery=if dev.connected{
            s.caps.as_ref().and_then(|p|p.battery).or_else(||s.batteries.get(&dev.id).copied())
        }else{None};
        if let Some(p)=battery{
            c.battery(right+74,514,p);
        }else{
            let msg=if !dev.connected{"Sin conexión"}else if s.probe.is_some(){"Consultando…"}else{"No disponible"};
            c.text(msg,right+74,514,cw-186,20,11,400,MUTED,DT_LEFT);
        }
        c.line(right+18,545,right+cw-18,545,LINE,1);
        c.text("RGB",right+18,551,35,27,12,700,INK,DT_LEFT);
        let light=match s.caps.as_ref().map(|p|&p.light){
            Some(Light::Ready(_))=>None,
            Some(Light::Disabled)=>Some("Windows no permite el control ahora."),
            None if s.probe.is_some()=>Some("Consultando…"),
            _=>Some("No disponible para este mouse."),
        };
        if let Some(msg)=light{c.text(msg,right+58,551,cw-76,27,11,400,MUTED,DT_LEFT);}
    } else {
        c.gradient(x,87,l.w,101,22,rgb(24,35,58),rgb(45,66,105));
        c.text("ESPACIO DE TRABAJO",x+22,98,l.w-245,17,10,700,CYAN,DT_LEFT);
        c.text(if s.view.hidden_only{"Mouse ocultos"}else{"Mis mouse"},x+22,115,l.w-245,38,30,700,INK,DT_LEFT);
        c.text("Encuentra y ajusta tus mouse conectados.",x+22,153,l.w-248,23,13,400,MUTED,DT_LEFT);
        let label=if s.view.hidden_only{"OCULTOS"}else{"DISPOSITIVOS"};
        c.text(label,x,205,140,21,11,700,MUTED,DT_LEFT);
        if matches!(s.view.scan,Scan::Done(_)){
            c.badge(&s.view.count().to_string(),x+118,203,32,BLUE);
        }
        let empty=match &s.view.scan {
            Scan::Waiting=>Some(("Empieza con Buscar mouse","PulsoHID solo busca dispositivos cuando tú lo indicas.")),
            Scan::Failed=>Some(("No pudimos buscar dispositivos","Revisa la conexión y vuelve a intentarlo.")),
            Scan::Done(_) if s.view.count()==0&&s.view.hidden_only=>Some(("No hay periféricos ocultos","Vuelve a la lista de visibles.")),
            Scan::Done(_) if s.view.count()==0=>Some(("No hay mouse visibles","Conecta un mouse o revisa la lista de ocultos.")),
            _=>None,
        };
        if let Some((a,b))=empty {
            let dy=((l.h-660)/3).clamp(0,125);
            c.panel(x,239+dy,l.w,251);
            let mx=x+l.w/2;
            c.mouse(mx-36,267+dy,0,true);
            c.text(a,x+20,341+dy,l.w-40,38,24,700,INK,DT_CENTER);
            c.text(b,x+20,382+dy,l.w-40,32,13,400,MUTED,DT_CENTER);
        } else {
            let count=s.view.count();
            c.text(&format!("{count} dispositivos  ·  Página {} de {}",s.view.page+1,s.view.pages()),x,553,l.w-180,32,12,500,MUTED,DT_LEFT);
        }
    }
    let bottom=(l.h-38).max(596);
    let footer=CreateSolidBrush(CAPTION);
    let area=c.r(0,bottom,c.px(r.right)+1,(l.h-bottom).max(0));
    FillRect(c.dc,&area,footer);DeleteObject(footer);
    c.line(0,bottom,c.px(r.right),bottom,LINE,1);
    let hint=if !s.notice.is_empty(){&s.notice}
        else if s.selected.is_some(){"Actualizar guarda el perfil seleccionado. Aplicar cambia Windows."}
        else{"Clic para configurar · Clic derecho para renombrar u ocultar."};
    let notify=!s.notice.is_empty();
    c.round(x,bottom+14,7,7,7,if notify{ACCENT2}else{LINE},if notify{ACCENT2}else{LINE});
    c.text(hint,x+16,bottom+4,l.w-16,27,12,500,if notify{INK}else{MUTED},DT_LEFT);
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
unsafe fn verify_preview_preferences(hwnd:HWND,p:*mut State)->bool{
    // Exercise the real handlers but never replace the user's preference file.
    let mut path=std::env::temp_dir();
    path.push(format!("pulse-smoke-{}-{}.json",std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
    let old_path=std::mem::replace(&mut (*p).path,Some(path.clone()));
    let card=(*p).cards[0];
    let (model,rotate,back)=((*p).model,(*p).rotate,(*p).detail_back);
    let id=(*p).selected.as_ref().unwrap().id.clone();
    SendMessageW(hwnd,WM_COMMAND,MODEL,model as isize);
    SendMessageW(hwnd,WM_COMMAND,ROTATE,rotate as isize);
    let before=(*p).angle;
    SendMessageW(hwnd,WM_TIMER,ANIM_TIMER,0);
    let advanced=(*p).angle!=before;
    SendMessageW(hwnd,WM_COMMAND,DETAIL_BACK,back as isize);
    let saved=read_preferences(&path).unwrap_or_default();
    let correct=saved.get(&id).is_some_and(|x|x.model!=0&&x.rotating);
    (*p).view.prefs=saved;
    SendMessageW(hwnd,WM_COMMAND,CARD,card as isize);
    let resumed=(*p).rotating;
    SendMessageW(hwnd,WM_COMMAND,ROTATE,rotate as isize);
    let paused=!(*p).rotating&&read_preferences(&path).ok()
        .and_then(|m|m.get(&id).map(|x|!x.rotating)).unwrap_or(false);
    (*p).path=old_path;
    let _=std::fs::remove_file(path);
    advanced&&correct&&resumed&&paused
}
unsafe fn control_bounds(hwnd:HWND,s:&State)->bool{
    let mut outer:RECT=zeroed();GetClientRect(hwnd,&mut outer);
    let mut origin=POINT{x:0,y:0};ClientToScreen(hwnd,&mut origin);
    let mut items=vec![];
    for h in [s.detail_back,s.speed,s.double,s.wheel,s.profile_save,s.apply,s.model,s.rotate,s.alias,s.save,s.recheck].into_iter().chain(s.presets){
        let mut r:RECT=zeroed();
        if GetWindowRect(h,&mut r)==0{return false;}
        r.left-=origin.x;r.right-=origin.x;r.top-=origin.y;r.bottom-=origin.y;
        if r.left<0||r.top<0||r.right>outer.right||r.bottom>outer.bottom||r.left>=r.right||r.top>=r.bottom{return false;}
        if items.iter().any(|a:&RECT|a.left<r.right&&a.right>r.left&&a.top<r.bottom&&a.bottom>r.top){return false;}
        items.push(r);
    }
    true
}
fn preview_box(l:&Layout)->(i32,i32,i32,i32){
    let cw=l.pair();
    (l.x+cw+34,212,cw-36,155)
}
fn preview_rect(l:&Layout,dpi:i32)->RECT{
    let canvas=Canvas{dc:null_mut(),dpi};
    let (x,y,w,h)=preview_box(l);
    canvas.r(x,y,w,h)
}
unsafe fn redraw_presets(s:&State){
    // Buttons own their drawing; invalidating the parent alone skips their areas.
    for h in s.presets {InvalidateRect(h,null(),0);}
}
unsafe fn start_rotation(hwnd:HWND,s:&mut State){
    s.rotating=SetTimer(hwnd,ANIM_TIMER,55,None)!=0;
}
unsafe fn stop_rotation(hwnd:HWND,s:&mut State){
    KillTimer(hwnd,ANIM_TIMER);
    s.rotating=false;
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
    s.active_preset=None;
    s.angle=2.45;
    let resume=s.view.prefs.get(&dev.id).is_some_and(|p|p.rotating);
    stop_rotation(hwnd,s);
    s.selected=Some(dev);
    if resume{start_rotation(hwnd,s);}
    start_probe(hwnd,s); layout(hwnd,s);
    redraw_presets(s);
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
    let hot=GetWindowLongPtrW(di.hwndItem,GWLP_USERDATA)!=0;
    let disabled=di.itemState&ODS_DISABLED!=0;
    let focus=di.itemState&ODS_FOCUS!=0;
    let id=di.CtlID as usize;
    if (CARD..CARD+PAGE).contains(&id) {
        if let Some(dev)=s.view.visible().nth(id-CARD){
            let color=if active{TINT}else if hot{SURFACE2}else{SURFACE};
            c.round(0,0,ww,hh,16,color,if focus{ACCENT2}else{LINE});
            c.mouse(13,17,s.view.prefs.get(&dev.id).map_or(0,|p|p.model),dev.connected);
            c.text(&s.view.label(dev),96,9,ww-127,30,18,700,INK,DT_LEFT);
            let details=if s.view.hidden(&dev.id){"Oculto en PulseHID"}else{dev.detail.as_str()};
            c.text(details,96,40,ww-111,19,11,400,MUTED,DT_LEFT);
            let (status,ink)=if dev.connected{("Conectado",GREEN)}else{("Desconectado",ORANGE)};
            c.round(96,69,7,7,7,ink,ink);
            c.text(status,109,62,ww-121,21,11,650,ink,DT_LEFT);
            if let Some(p)=s.batteries.get(&dev.id){
                if ww>=292{c.battery(ww-86,62,*p);}
            }
            let arrow=if hot||focus{INK}else{MUTED};
            c.line(ww-21,22,ww-17,26,arrow,1);
            c.line(ww-17,26,ww-21,30,arrow,1);
        }
        return 1;
    }
    // chips de perfiles predeterminados
    if (PRESET..PRESET+5).contains(&id) {
        let idx=id-PRESET;
        let selected=s.active_preset==Some(idx);
        let color=if selected{SELECTED}else if active||hot{BUTTON_HOVER}else{SURFACE2};
        c.round(0,0,ww,hh,10,color,if selected{ACCENT2}else{LINE});
        if focus&&!selected{c.round(3,3,ww-6,hh-6,8,color,MUTED);}
        let label=profiles::PRESETS[idx].0;
        let pad=if selected{
            c.line(10,hh/2,13,hh/2+3,ACCENT2,2);
            c.line(13,hh/2+3,19,hh/2-4,ACCENT2,2);
            22
        }else{4};
        c.text(label,pad,0,ww-pad-4,hh,11,700,if selected{INK}else{MUTED},DT_CENTER);
        return 1;
    }
    let primary=id==ADD||id==APPLY;
    let color=if disabled{rgb(25,31,45)}
        else if primary{if active{rgb(104,151,223)}else if hot{rgb(159,202,255)}else{ACCENT}}
        else if hot||active{BUTTON_HOVER}else{SURFACE2};
    let edge=if focus{if primary{INK}else{ACCENT2}}else if primary&&!disabled{color}else{LINE};
    c.round(0,0,ww,hh,10,color,edge);
    let (label,start)=if id==ADD{
        c.line(14,hh/2,28,hh/2,INV,2); c.line(21,hh/2-7,21,hh/2+7,INV,2);
        ("Buscar mouse".to_string(),34)
    }else if (COLORS..COLORS+4).contains(&id) {
        let (name,(red,green,blue))=PALETTE[id-COLORS];
        let hue=rgb(red.into(),green.into(),blue.into());
        c.round(6,hh/2-3,6,6,6,hue,hue);(name.to_string(),15)
    }else{(field(di.hwndItem),4)};
    c.text(&label,start,0,ww-start-4,hh,if id==ADD{14}else if (COLORS..COLORS+4).contains(&id){10}else{12},700,
        if disabled{rgb(119,133,155)}else if primary{INV}else{INK},if id==ADD||(COLORS..COLORS+4).contains(&id){DT_LEFT}else{DT_CENTER});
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
                apply:button(hwnd,APPLY,"Aplicar a Windows"),recheck:button(hwnd,RECHECK,"Comprobar"),
                cards:std::array::from_fn(|i|button(hwnd,CARD+i,"Dispositivo")),
                colors:std::array::from_fn(|i|button(hwnd,COLORS+i,PALETTE[i].0)),
                alias:edit(hwnd,300,96),speed:edit(hwnd,301,2),double:edit(hwnd,302,4),wheel:edit(hwnd,303,8),
                profile_save:button(hwnd,PROFILE_SAVE,"Actualizar perfil"),rotate:button(hwnd,ROTATE,"Girar modelo"),
                edit_brush:CreateSolidBrush(FIELD),font,
                selected:None,caps:None,probe:None,color_done:None,
                model:button(hwnd,MODEL,"Cambiar modelo"),batteries:BTreeMap::new(),bat_rx:None,
                presets:std::array::from_fn(|i|button(hwnd,PRESET+i,profiles::PRESETS[i].0)),
                angle:2.45,rotating:false,active_preset:None});
            if [state.add,state.alias,state.speed,state.double,state.wheel,state.profile_save,state.rotate].iter().any(|h|h.is_null()){return -1;}
            for h in [state.alias,state.speed,state.double,state.wheel]{SendMessageW(h,WM_SETFONT,font as usize,1);}
            let state=Box::into_raw(state);
            SetWindowLongPtrW(hwnd,GWLP_USERDATA,state as isize);
            if !crate::load_known().is_empty(){refresh(hwnd,&mut *state);}
            SetTimer(hwnd,BATTERY_TIMER,60000,None);
            layout(hwnd,&*state);
            0
        }
        WM_SETFOCUS if !p.is_null()=>{SetFocus(if (*p).selected.is_some(){(*p).detail_back}else{(*p).add});0}
        WM_GETMINMAXINFO=>{
            let mm=&mut *(lp as *mut MINMAXINFO);let d=dpi(hwnd);
            mm.ptMinTrackSize.x=745*d/96;mm.ptMinTrackSize.y=675*d/96;0
        }
        WM_DPICHANGED if !p.is_null()=>{
            let r=&*(lp as *const RECT);
            SetWindowPos(hwnd,null_mut(),r.left,r.top,r.right-r.left,r.bottom-r.top,SWP_NOZORDER|SWP_NOACTIVATE);
            let new=CreateFontW(-(15*dpi(hwnd)/96),0,0,0,400,0,0,0,1,0,0,5,0,w("Segoe UI Variable Text").as_ptr());
            for h in [(*p).alias,(*p).speed,(*p).double,(*p).wheel]{SendMessageW(h,WM_SETFONT,new as usize,1);}
            DeleteObject((*p).font);(*p).font=new;
            layout(hwnd,&*p);InvalidateRect(hwnd,null(),0);0
        }
        WM_SIZE if !p.is_null()=>{
            if wp as u32==SIZE_MINIMIZED {KillTimer(hwnd,ANIM_TIMER);}
            else if (*p).rotating {start_rotation(hwnd,&mut *p);}
            layout(hwnd,&*p);InvalidateRect(hwnd,null(),0);0
        }
        WM_PRINTCLIENT if !p.is_null()&&wp!=0=>{
            let mut r:RECT=zeroed();GetClientRect(hwnd,&mut r);
            let c=Canvas{dc:wp as HDC,dpi:dpi(hwnd)};
            scene(&*p,&c,&hwnd_layout(hwnd),&r);0
        }
        WM_COMMAND if !p.is_null()&&lp!=0&&matches!((wp>>16) as u32,EN_SETFOCUS|EN_KILLFOCUS)=>{
            InvalidateRect(hwnd,null(),0);0
        }
        WM_COMMAND if !p.is_null()&&lp!=0&&(wp>>16)==0=>{
            let s=&mut *p;let id=wp&65535;
            match id{
                ADD=>{s.notice.clear();refresh(hwnd,s);if s.view.hidden_count()==0{s.view.hidden_only=false;}},
                BACK=>s.view.step(-1),
                NEXT=>s.view.step(1),
                TOGGLE=>{s.view.hidden_only=!s.view.hidden_only;s.view.page=0;s.notice.clear();},
                DETAIL_BACK=>{stop_rotation(hwnd,s);s.selected=None;s.caps=None;s.notice.clear();layout(hwnd,s);SetFocus(s.add);},
                RECHECK=>{if s.probe.is_none(){s.caps=None;s.notice.clear();start_probe(hwnd,s);}},
                MODEL=>{
                    if let (Some(d),Some(path))=(&s.selected,&s.path){
                        let next=s.view.prefs.get(&d.id).map_or(0,|p|p.model).wrapping_add(1)%4;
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
                ROTATE=>{
                    if let (Some(dev),Some(path))=(&s.selected,&s.path){
                        let requested=!s.rotating;
                        if set_preference(&mut s.view,path,&dev.id,|p|p.rotating=requested).is_ok(){
                            if requested{start_rotation(hwnd,s);}else{stop_rotation(hwnd,s);}
                            s.notice=if s.rotating==requested{"Preferencia de giro guardada.".into()}
                                else{"Preferencia guardada, pero no se pudo iniciar el giro.".into()};
                        }else{s.notice="No se pudo guardar la preferencia de giro.".into();}
                    }
                    SetFocus(s.rotate);
                }
                PROFILE_SAVE=>{
                    s.notice=match (profiles::path(),s.active_preset,values(s)){
                        (Some(path),Some(i),Some(p))=>match profiles::save(&path,i,p){
                            Ok(())=>format!("{} actualizado. Los valores de Windows no cambiaron.",profiles::PRESETS[i].0),
                            Err(e)=>format!("No se pudo actualizar: {e}")
                        },
                        (_,None,_)=>"Primero selecciona un perfil.".into(),
                        (_,_,None)=>"Revisa los valores antes de actualizar.".into(),
                        _=>"No se encontró la carpeta local.".into(),
                    };
                }
                PRESET..=134=>{
                    let i=id-PRESET;
                    match profiles::preset(profiles::path().as_deref(),i){
                        Ok(values)=>{
                            put_values(s,values);
                            s.active_preset=Some(i);
                            redraw_presets(s);
                            s.notice=format!("{} cargado. Ajusta y actualiza el perfil, o aplícalo a Windows.",profiles::PRESETS[i].0);
                        }
                        Err(e)=>s.notice=format!("No se pudo cargar el perfil: {e}"),
                    }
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
            if s.selected.is_some()&&s.rotating&&IsIconic(hwnd)==0 {
                s.angle=(s.angle+0.065).rem_euclid(std::f32::consts::TAU);
                let rect=preview_rect(&hwnd_layout(hwnd),dpi(hwnd));
                InvalidateRect(hwnd,&rect,0);
            }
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
