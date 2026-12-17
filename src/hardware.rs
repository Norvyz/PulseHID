use super::Device;
use windows::{
    core::{GUID,HSTRING,Interface},
    Devices::{
        Bluetooth::{BluetoothCacheMode,BluetoothConnectionStatus,BluetoothLEDevice,
          GenericAttributeProfile::{GattCharacteristicUuids,GattCommunicationStatus,GattServiceUuids}},
        Enumeration::{DeviceInformation,DeviceInformationKind},
        Lights::LampArray,
    },
    Foundation::IPropertyValue,
    Storage::Streams::DataReader,
    UI::Color,
    Win32::System::WinRT::{RoInitialize,RoUninitialize,RO_INIT_MULTITHREADED},
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use crate::profiles::Settings;
use std::ffi::c_void;

pub enum Light { Unavailable, Disabled, Ready(LampArray) }
pub struct Capabilities { pub battery:Option<u8>,pub light:Light }
impl Default for Capabilities {
    fn default()->Self { Self {battery:None,light:Light::Unavailable} }
}
struct Runtime;
impl Runtime { fn new()->Option<Self> { unsafe { RoInitialize(RO_INIT_MULTITHREADED).ok()?; } Some(Self) } }
impl Drop for Runtime { fn drop(&mut self){unsafe {RoUninitialize()}} }

fn matches_property(info:&DeviceInformation,key:&HSTRING,target:GUID)->bool {
    info.Properties().ok()
        .and_then(|p|p.Lookup(key).ok()).and_then(|raw|raw.cast::<IPropertyValue>().ok())
        .and_then(|value|value.GetGuid().ok()).is_some_and(|g|g==target)
}
fn find(selector:&HSTRING,kind:Option<DeviceInformationKind>,target:GUID)->Option<HSTRING> {
    let key=HSTRING::from("System.Devices.ContainerId");
    let aep=HSTRING::from("System.Devices.Aep.ContainerId");
    let mut keys=vec![key.clone()];
    if kind.is_some(){keys.push(aep.clone());}
    let props:windows_collections::IIterable<HSTRING>=keys.into();
    let items=match kind {
        Some(k)=>DeviceInformation::FindAllAsyncWithKindAqsFilterAndAdditionalProperties(selector,&props,k),
        None=>DeviceInformation::FindAllAsyncAqsFilterAndAdditionalProperties(selector,&props),
    }.ok()?.join().ok()?;
    let mut found=None;
    for i in 0..items.Size().ok()? {
        let Some(info)=items.GetAt(i).ok() else{continue;};
        if !matches_property(&info,&key,target) && !matches_property(&info,&aep,target){continue;}
        if found.is_some(){return None;}
        found=info.Id().ok();
    }
    found
}

fn light(target:GUID)->Light {
    let result=(||{
        let select=LampArray::GetDeviceSelector().ok()?;
        let id=find(&select,None,target)?;
        LampArray::FromIdAsync(&id).ok()?.join().ok()
    })();
    match result {
        Some(lamp) if lamp.IsAvailable().unwrap_or(false) && lamp.LampCount().unwrap_or(0)>0 => Light::Ready(lamp),
        Some(_) => Light::Disabled,
        None => Light::Unavailable,
    }
}

fn windows_battery(target:GUID)->Option<u8>{
    let key=HSTRING::from("System.Devices.BatteryLife");
    let props:windows_collections::IIterable<HSTRING>=vec![key.clone()].into();
    let filter=HSTRING::from(format!("System.Devices.ContainerId:=\"{{{target:?}}}\""));
    let rows=DeviceInformation::FindAllAsyncWithKindAqsFilterAndAdditionalProperties(
        &filter,&props,DeviceInformationKind::DeviceContainer).ok()?.join().ok()?;
    if rows.Size().ok()?!=1{return None;}
    let value=rows.GetAt(0).ok()?.Properties().ok()?.Lookup(&key).ok()?.cast::<IPropertyValue>().ok()?;
    let raw=value.GetUInt8().ok().map(u32::from).or_else(||value.GetUInt32().ok())?;
    (raw<=100).then_some(raw as u8)
}
fn battery(target:GUID)->Option<u8> {
    let select=BluetoothLEDevice::GetDeviceSelectorFromConnectionStatus(BluetoothConnectionStatus::Connected).ok()?;
    let id=find(&select,Some(DeviceInformationKind::AssociationEndpoint),target)?;
    let ble=BluetoothLEDevice::FromIdAsync(&id).ok()?.join().ok()?;
    if ble.ConnectionStatus().ok()?!=BluetoothConnectionStatus::Connected{return None;}
    let services=ble.GetGattServicesForUuidAsync(GattServiceUuids::Battery().ok()?).ok()?.join().ok()?;
    if services.Status().ok()?!=GattCommunicationStatus::Success{return None;}
    let services=services.Services().ok()?;
    for i in 0..services.Size().ok()? {
        let service=services.GetAt(i).ok()?;
        let read=(||{
            let items=service.GetCharacteristicsForUuidAsync(GattCharacteristicUuids::BatteryLevel().ok()?).ok()?.join().ok()?;
            if items.Status().ok()?!=GattCommunicationStatus::Success{return None;}
            let characteristic=items.Characteristics().ok()?.GetAt(0).ok()?;
            let result=characteristic.ReadValueWithCacheModeAsync(BluetoothCacheMode::Uncached).ok()?.join().ok()?;
            if result.Status().ok()?!=GattCommunicationStatus::Success{return None;}
            let buf=result.Value().ok()?;
            if buf.Length().ok()?!=1{return None;}
            DataReader::FromBuffer(&buf).ok()?.ReadByte().ok().filter(|p|*p<=100)
        })();
        let _=service.Close();
        if read.is_some(){return read;}
    }
    None
}

pub fn probe(dev:&Device, send:impl FnOnce(Capabilities)) {
    let Some(guid)=dev.container else {send(Capabilities::default());return;};
    let Some(_runtime)=Runtime::new() else {send(Capabilities::default());return;};
    let target=GUID::from_u128(u128::from_be_bytes(guid));
    let light=light(target);
    let battery=battery_of(dev);
    send(Capabilities {battery,light});
}
pub fn battery_of(dev:&Device)->Option<u8> {
    let guid=dev.container?; let _runtime=Runtime::new()?;
    let target=GUID::from_u128(u128::from_be_bytes(guid));
    windows_battery(target).or_else(||bluetooth_property(target))
        .or_else(||(dev.bus!="USB").then(||battery(target)).flatten())
}
// Porcentaje que Configuración de Windows muestra para muchos Bluetooth.
fn bluetooth_property(target:GUID)->Option<u8> {
    let key=HSTRING::from("{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2");
    let props:windows_collections::IIterable<HSTRING>=vec![key.clone()].into();
    let filter=HSTRING::from(format!("System.Devices.ContainerId:=\"{{{target:?}}}\""));
    let rows=DeviceInformation::FindAllAsyncWithKindAqsFilterAndAdditionalProperties(
        &filter,&props,DeviceInformationKind::Device).ok()?.join().ok()?;
    (0..rows.Size().ok()?).find_map(|i|{
        let v=rows.GetAt(i).ok()?.Properties().ok()?.Lookup(&key).ok()?.cast::<IPropertyValue>().ok()?;
        v.GetUInt8().ok().filter(|p|*p<=100)
    })
}
pub fn color(lamp:&LampArray, rgb:(u8,u8,u8))->bool {
    let Some(_runtime)=Runtime::new() else{return false;};
    lamp.IsAvailable().unwrap_or(false)&&lamp.SetColor(Color {A:255,R:rgb.0,G:rgb.1,B:rgb.2}).is_ok()
}
pub fn settings()->Option<Settings>{
    let mut speed=0u32;
    let mut wheel=0u32;
    unsafe{
        if SystemParametersInfoW(SPI_GETMOUSESPEED,0,(&mut speed as *mut u32).cast(),0)==0 ||
           SystemParametersInfoW(SPI_GETWHEELSCROLLLINES,0,(&mut wheel as *mut u32).cast(),0)==0{return None;}
        Some(Settings{speed:u8::try_from(speed).ok()?,double_ms:GetDoubleClickTime(),wheel})
    }
}
fn write_setting(action:u32,value:u32,parameter:*mut c_void)->bool{
    unsafe{SystemParametersInfoW(action,value,parameter,SPIF_UPDATEINIFILE|SPIF_SENDCHANGE)!=0}
}
pub fn apply_settings(next:Settings)->Result<(), &'static str>{
    if !next.valid(){return Err("Los ajustes no son válidos.");}
    let before=settings().ok_or("No se pudieron leer los ajustes actuales de Windows.")?;
    let keys=[
        (SPI_SETMOUSESPEED,next.speed.into(),before.speed.into()),
        (SPI_SETDOUBLECLICKTIME,next.double_ms,before.double_ms),
        (SPI_SETWHEELSCROLLLINES,next.wheel,before.wheel),
    ];
    let write=|key,value| if key==SPI_SETMOUSESPEED {write_setting(key,0,value as usize as *mut c_void)}
        else{write_setting(key,value,std::ptr::null_mut())};
    for (i,&(key,value,old)) in keys.iter().enumerate(){
        if value==old{continue;}
        if !write(key,value){
            let mut restored=true;
            for &(key,value,old) in keys[..i].iter().rev(){if value!=old{restored &=write(key,old);}}
            return Err(if restored{"Windows rechazó un ajuste. Se conservaron los valores anteriores."}
                else{"Windows rechazó un ajuste y no pudo restaurar todos los cambios."});
        }
    }
    Ok(())
}
