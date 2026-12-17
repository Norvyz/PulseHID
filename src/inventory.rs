use super::Device;
use std::{ffi::c_void, io, mem::size_of, ptr::null_mut};
use windows_sys::Win32::Devices::{
    DeviceAndDriverInstallation::{CM_Get_DevNode_PropertyW, CM_Locate_DevNodeW, CM_Get_Parent, CM_Get_Device_IDW},
    Properties::{DEVPKEY_Device_ContainerId, DEVPROP_TYPE_GUID},
};

#[repr(C)]
#[derive(Clone, Copy)]
struct RawDevice {
    handle: *mut c_void,
    kind: u32,
}

#[link(name = "user32")]
extern "system" {
    fn GetRawInputDeviceList(list: *mut RawDevice, count: *mut u32, size: u32) -> u32;
    fn GetRawInputDeviceInfoW(handle: *mut c_void, command: u32, data: *mut c_void,
                              count: *mut u32) -> u32;
}

pub fn devices() -> io::Result<Vec<Device>> {
    const NAME: u32 = 0x20000007;
    const SIZE: u32 = size_of::<RawDevice>() as u32;
    for _ in 0..3 {
        let mut count = 0;
        if unsafe { GetRawInputDeviceList(null_mut(), &mut count, SIZE) } == u32::MAX {
            return Err(io::Error::last_os_error());
        }
        if count == 0 { return Ok(Vec::new()); }
        let mut list = vec![RawDevice { handle: null_mut(), kind: 0 }; count as usize];
        let written = unsafe { GetRawInputDeviceList(list.as_mut_ptr(), &mut count, SIZE) };
        if written == u32::MAX {
            let e = io::Error::last_os_error();
            if e.raw_os_error() == Some(122) { continue; }
            return Err(e);
        }
        let mut result = vec![];
        for d in list.into_iter().take(written as usize).filter(|d| d.kind == 0) {
            let mut n = 0;
            if unsafe { GetRawInputDeviceInfoW(d.handle, NAME, null_mut(), &mut n) } == u32::MAX
                || n == 0 || n > 32768 { continue; }
            let mut buf = vec![0u16; n as usize];
            if unsafe { GetRawInputDeviceInfoW(d.handle, NAME, buf.as_mut_ptr().cast(), &mut n) }
                == u32::MAX { continue; }
            let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            if end == 0 { continue; }
            let path = String::from_utf16_lossy(&buf[..end]).to_ascii_uppercase();
            if path.contains("RDP_MOU") || path.contains("RDP_KBD") { continue; }
            let kind = if d.kind == 0 { super::Kind::Mouse } else { super::Kind::Keyboard };
            let node = locate(&path);
            let bus = transport(&path, node);
            let detail = match bus {
                "USB" => "Cable o receptor USB",
                "Bluetooth" => "Conexión inalámbrica",
                _ => "Interfaz de mouse de Windows",
            }.to_string();
            let hash = path.bytes().fold(0xcbf29ce484222325u64 ^ u64::from(d.kind), |h, b|
                (h ^ u64::from(b)).wrapping_mul(0x100000001b3));
            let id = format!("{hash:016x}");
            let container = node.and_then(container_id);
            result.push(Device { id, kind, bus, detail, container, connected: true });
        }
        result.sort_by(|a,b| (a.kind, &a.detail, &a.id).cmp(&(b.kind, &b.detail, &b.id)));
        result.dedup_by(|a,b| a.id == b.id);
        return Ok(result);
    }
    Err(io::Error::other("La lista de dispositivos está cambiando; actualiza de nuevo."))
}


fn locate(path: &str) -> Option<u32> {
    // Raw Input returns the interface path; use the corresponding instance ID
    // to find the device container. Never associate devices just by VID/PID.
    let path=path.strip_prefix(r"\\?\")?;
    let (base, _) = path.rsplit_once("#{")?;
    let instance:Vec<_>=base.replace('#',"\\").encode_utf16().chain(Some(0)).collect();
    let mut node = 0;
    if unsafe { CM_Locate_DevNodeW(&mut node,instance.as_ptr(),0) } != 0 { return None; }
    Some(node)
}
fn transport(path:&str, node:Option<u32>)->&'static str {
    if path.contains("BTHENUM") || path.contains("BTHLE") { return "Bluetooth"; }
    let mut usb=false;
    let mut current=node;
    for _ in 0..12 {
        let Some(n)=current else{break;};
        let mut id=[0u16;512];
        if unsafe{CM_Get_Device_IDW(n,id.as_mut_ptr(),id.len() as u32,0)}==0{
            let id=String::from_utf16_lossy(&id[..id.iter().position(|c|*c==0).unwrap_or(id.len())]).to_ascii_uppercase();
            if id.starts_with("BTHLE")||id.starts_with("BTHENUM\\"){return "Bluetooth";}
            if id.starts_with("USB\\VID_"){usb=true;}
        }
        let mut parent=0;
        current=(unsafe{CM_Get_Parent(&mut parent,n,0)}==0).then_some(parent);
    }
    if usb{"USB"}else{"Conexión no identificada"}
}
fn container_id(node:u32) -> Option<[u8;16]> {
    let mut data=[0u8;16];
    let mut ty = 0;
    let mut len = data.len() as u32;
    if unsafe { CM_Get_DevNode_PropertyW(node,&DEVPKEY_Device_ContainerId,&mut ty,data.as_mut_ptr(),&mut len,0) }
        != 0 || ty != DEVPROP_TYPE_GUID || len != 16 { return None; }
    // Windows' model of the local computer uses this shared sentinel.
    if data == [0;16] || data == [255,255,255,255,255,255,255,255,255,255,255,255,255,255,255,255] { return None; }
    data[..4].reverse(); data[4..6].reverse(); data[6..8].reverse();
    if u128::from_be_bytes(data)==0x00000000_0000_0000_ffff_ffffffffffff {return None;}
    Some(data)
}
