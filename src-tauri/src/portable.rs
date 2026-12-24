//! Phones, tablets, cameras and players on a cable: Windows reads their battery the way it reads their files.

use crate::device::{Device, Kind, Link};
use std::sync::{Mutex, PoisonError};
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Get_Device_IDW, CM_Get_Parent, CM_LOCATE_DEVNODE_NORMAL, CM_Locate_DevNodeW, CR_SUCCESS,
};
use windows::Win32::Devices::PortableDevices::{
    IPortableDevice, IPortableDeviceKeyCollection, IPortableDeviceManager, IPortableDeviceValues,
    PortableDeviceFTM, PortableDeviceKeyCollection, PortableDeviceManager, PortableDeviceValues,
    WPD_CLIENT_DESIRED_ACCESS, WPD_CLIENT_NAME, WPD_DEVICE_FRIENDLY_NAME, WPD_DEVICE_MODEL,
    WPD_DEVICE_OBJECT_ID, WPD_DEVICE_POWER_LEVEL, WPD_DEVICE_POWER_SOURCE, WPD_DEVICE_TYPE,
};
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
};
use windows::core::{PCWSTR, PWSTR, Result, w};

/// Takes over text that COM made.
fn take(text: PWSTR) -> String {
    let words = unsafe { text.to_string() }.unwrap_or_default();
    unsafe { CoTaskMemFree(Some(text.as_ptr().cast())) };
    words
}

fn ids(manager: &IPortableDeviceManager) -> Result<Vec<String>> {
    unsafe {
        manager.RefreshDeviceList()?;
        let mut count = 0;
        manager.GetDevices(std::ptr::null_mut(), &mut count)?;
        let mut ids = vec![PWSTR::null(); count as usize];
        if count > 0 {
            manager.GetDevices(ids.as_mut_ptr(), &mut count)?;
        }
        ids.truncate(count as usize);
        Ok(ids.into_iter().map(take).collect())
    }
}

/// `WPD_DEVICE_TYPE`: media players are phones too, as most phones call themselves that.
fn kind(device_type: u32) -> Kind {
    match device_type {
        2..=4 => Kind::Phone,
        _ => Kind::Other,
    }
}

/// `\\?\usb#vid_1&pid_2#serial#{…}` is the device `USB\VID_1&PID_2\serial`.
fn instance(id: &str) -> Option<String> {
    let parts: Vec<&str> = id.strip_prefix(r"\\?\")?.split('#').collect();
    (parts.len() >= 3).then(|| parts[..3].join(r"\"))
}

/// The end of a USB device's name is its serial number, unless Windows had to make one up.
fn serial_in(instance: &str) -> Option<String> {
    let end = instance.rsplit('\\').next()?;
    (!end.is_empty() && !end.contains('&')).then(|| end.into())
}

/// The serial number on the cable. What the phone tells through its file transfer is another one.
fn serial(id: &str) -> Option<String> {
    let instance = instance(id)?;
    // With USB debugging on, the file transfer is a part of the device, which has the number.
    serial_in(&instance).or_else(|| unsafe {
        let name: Vec<u16> = instance.encode_utf16().chain([0]).collect();
        let (mut part, mut whole, mut found) = (0, 0, [0u16; 256]);
        let well = CM_Locate_DevNodeW(&mut part, PCWSTR(name.as_ptr()), CM_LOCATE_DEVNODE_NORMAL)
            == CR_SUCCESS
            && CM_Get_Parent(&mut whole, part, 0) == CR_SUCCESS
            && CM_Get_Device_IDW(whole, &mut found, 0) == CR_SUCCESS;
        let end = found.iter().position(|word| *word == 0)?;
        well.then(|| String::from_utf16_lossy(&found[..end]))
            .and_then(|parent| serial_in(&parent))
    })
}

fn device(id: &str) -> Result<Device> {
    let path: Vec<u16> = id.encode_utf16().chain([0]).collect();
    unsafe {
        let client: IPortableDeviceValues =
            CoCreateInstance(&PortableDeviceValues, None, CLSCTX_INPROC_SERVER)?;
        client.SetStringValue(&WPD_CLIENT_NAME, w!("NOAH Battery"))?;
        client.SetUnsignedIntegerValue(&WPD_CLIENT_DESIRED_ACCESS, GENERIC_READ.0)?;
        let phone: IPortableDevice =
            CoCreateInstance(&PortableDeviceFTM, None, CLSCTX_INPROC_SERVER)?;
        phone.Open(PCWSTR(path.as_ptr()), &client)?;
        let keys: IPortableDeviceKeyCollection =
            CoCreateInstance(&PortableDeviceKeyCollection, None, CLSCTX_INPROC_SERVER)?;
        for key in [
            &WPD_DEVICE_POWER_LEVEL,
            &WPD_DEVICE_POWER_SOURCE,
            &WPD_DEVICE_FRIENDLY_NAME,
            &WPD_DEVICE_MODEL,
            &WPD_DEVICE_TYPE,
        ] {
            keys.Add(key)?;
        }
        let values = (phone.Content()?.Properties()?).GetValues(WPD_DEVICE_OBJECT_ID, &keys);
        let _ = phone.Close();
        let values = values?;
        let level = values.GetUnsignedIntegerValue(&WPD_DEVICE_POWER_LEVEL)?;
        let name = [WPD_DEVICE_FRIENDLY_NAME, WPD_DEVICE_MODEL]
            .iter()
            .filter_map(|key| values.GetStringValue(key).ok().map(take))
            .find(|name| !name.trim().is_empty());
        let plugged = values.GetUnsignedIntegerValue(&WPD_DEVICE_POWER_SOURCE);
        Ok(Device {
            // adb calls it by this too, so a device that both found is one.
            id: serial(id).unwrap_or_else(|| id.into()),
            name: name.unwrap_or_default(),
            kind: kind(
                values
                    .GetUnsignedIntegerValue(&WPD_DEVICE_TYPE)
                    .unwrap_or(0),
            ),
            link: Link::Cable,
            level: level.min(100) as u8,
            rough: true,
            charging: plugged == Ok(1),
            away: false,
            told: None,
            minutes: None,
            health: None,
        })
    }
}

/// Sticks and card readers are portable devices to Windows too. They have no battery, and opening them
/// each time would keep them awake.
fn is_storage(id: &str) -> bool {
    let id = id.to_ascii_uppercase();
    id.contains("WPDBUSENUMROOT") || id.contains("USBSTOR")
}

pub fn read() -> Vec<Device> {
    // Two at once would get in each other's way on the cable.
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let found = unsafe { CoCreateInstance(&PortableDeviceManager, None, CLSCTX_INPROC_SERVER) }
        .and_then(|manager: IPortableDeviceManager| ids(&manager));
    (found.unwrap_or_default().iter())
        .filter(|id| !is_storage(id))
        .filter_map(|id| device(id).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sticks_are_left_asleep() {
        assert!(is_storage(
            r"\\?\swd#wpdbusenum#_??_usbstor#disk&ven_sandisk#{6ac27878-a6fa-4155-ba85-f98f491d4f33}"
        ));
        assert!(!is_storage(
            r"\\?\usb#vid_22d9&pid_2764#5&1#{6ac27878-a6fa-4155-ba85-f98f491d4f33}"
        ));
    }

    #[test]
    fn the_serial_number_is_the_one_on_the_cable() {
        let id = r"\\?\usb#vid_22d9&pid_2764#a1b2c3d4#{6ac27878-a6fa-4155-ba85-f98f491d4f33}";
        let instance = instance(id).unwrap();
        assert_eq!(instance, r"usb\vid_22d9&pid_2764\a1b2c3d4");
        assert_eq!(serial_in(&instance).as_deref(), Some("a1b2c3d4"));
        assert_eq!(serial_in(r"USB\VID_1&PID_2&MI_00\7&8F382C7&0&0000"), None);
        assert_eq!(serial("something else"), None);
    }

    #[test]
    fn this_pc_can_be_read() {
        assert!(read().iter().all(|device| device.level <= 100));
    }
}
