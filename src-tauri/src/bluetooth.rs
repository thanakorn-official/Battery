//! Bluetooth devices. Windows keeps what each one last said about its battery as a property of the device,
//! the same number its own settings show. It is written down on different parts of a device, so
//! the parts are put together by the container they share.

use crate::device::{Device, Kind, Link};
use std::collections::HashMap;
use std::sync::Mutex;
use windows::Devices::Bluetooth::BluetoothLEDevice;
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    DIGCF_ALLCLASSES, DIGCF_PRESENT, HDEVINFO, SP_DEVINFO_DATA, SetupDiDestroyDeviceInfoList,
    SetupDiEnumDeviceInfo, SetupDiGetClassDevsW, SetupDiGetDeviceInstanceIdW,
    SetupDiGetDevicePropertyW,
};
use windows::Win32::Devices::Properties::{
    DEVPKEY_Device_ContainerId, DEVPKEY_Device_FriendlyName,
};
use windows::Win32::Foundation::DEVPROPKEY;
use windows::core::{GUID, PCWSTR, w};

/// Windows' own names for these are in bthguid.h.
const BLUETOOTH: GUID = GUID::from_u128(0x2bd67d8b_8beb_48d5_87e0_6cda3428040a);
const ADDRESS: DEVPROPKEY = DEVPROPKEY {
    fmtid: BLUETOOTH,
    pid: 1,
};
const CLASS: DEVPROPKEY = DEVPROPKEY {
    fmtid: BLUETOOTH,
    pid: 10,
};
const LEVEL: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5),
    pid: 2,
};
/// When it last told its level, as a FILETIME.
const TOLD: DEVPROPKEY = DEVPROPKEY {
    fmtid: LEVEL.fmtid,
    pid: 7,
};
const CONNECTED: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x83da6326_97a6_4088_9453_a1923f573b29),
    pid: 15,
};

/// One part of a device.
#[derive(Debug, Clone, Default, PartialEq)]
struct Part {
    container: Vec<u8>,
    level: Option<u8>,
    told: Option<u64>,
    /// None for the services of a device.
    address: Option<String>,
    name: String,
    connected: bool,
    class: Option<u32>,
}

struct List(HDEVINFO);

impl Drop for List {
    fn drop(&mut self) {
        let _ = unsafe { SetupDiDestroyDeviceInfoList(self.0) };
    }
}

impl List {
    fn of(enumerator: PCWSTR) -> Option<Self> {
        let flags = DIGCF_ALLCLASSES | DIGCF_PRESENT;
        unsafe { SetupDiGetClassDevsW(None, enumerator, None, flags) }
            .ok()
            .map(Self)
    }

    /// Whether this is the device itself, not one of its services: `BTHLE\DEV_<address>\…`.
    fn is_device(&self, item: &SP_DEVINFO_DATA) -> bool {
        let mut id = [0u16; 256];
        unsafe { SetupDiGetDeviceInstanceIdW(self.0, item, Some(&mut id), None) }.is_ok()
            && String::from_utf16_lossy(&id).contains(r"\DEV_")
    }

    fn property(&self, item: &SP_DEVINFO_DATA, key: &DEVPROPKEY) -> Option<Vec<u8>> {
        let mut kind = Default::default();
        let mut buffer = [0u8; 1024];
        let mut size = 0;
        unsafe {
            SetupDiGetDevicePropertyW(
                self.0,
                item,
                key,
                &mut kind,
                Some(&mut buffer),
                Some(&mut size),
                0,
            )
        }
        .ok()?;
        Some(buffer[..size as usize].to_vec())
    }

    fn parts(&self) -> Vec<Part> {
        let mut parts = Vec::new();
        let mut item = SP_DEVINFO_DATA {
            cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
            ..Default::default()
        };
        while unsafe { SetupDiEnumDeviceInfo(self.0, parts.len() as u32, &mut item) }.is_ok() {
            let get = |key| self.property(&item, key);
            let mut part = Part {
                container: get(&DEVPKEY_Device_ContainerId).unwrap_or_default(),
                level: get(&LEVEL).and_then(|bytes| bytes.first().copied()),
                told: get(&TOLD).and_then(|bytes| since_1970(&bytes)),
                ..Part::default()
            };
            if self.is_device(&item) {
                part.address = get(&ADDRESS).map(|bytes| text(&bytes));
                part.name = get(&DEVPKEY_Device_FriendlyName)
                    .map(|bytes| text(&bytes))
                    .unwrap_or_default();
                part.connected = get(&CONNECTED).is_some_and(|bytes| bytes.first() != Some(&0));
                part.class =
                    get(&CLASS).and_then(|bytes| Some(u32::from_le_bytes(bytes.try_into().ok()?)));
            }
            parts.push(part);
        }
        parts
    }
}

/// Milliseconds, from tenths of microseconds since 1601.
fn since_1970(time: &[u8]) -> Option<u64> {
    let time = u64::from_le_bytes(time.try_into().ok()?) / 10_000;
    time.checked_sub(11_644_473_600_000)
}

fn text(bytes: &[u8]) -> String {
    let words: Vec<u16> = (bytes.as_chunks().0.iter())
        .map(|pair| u16::from_le_bytes(*pair))
        .take_while(|word| *word != 0)
        .collect();
    String::from_utf16_lossy(&words)
}

/// From the class every classic device sends (Bluetooth Assigned Numbers, 2.8).
fn kind_of_class(class: u32) -> Kind {
    match (class >> 8 & 0x1f, class >> 2 & 0x3f) {
        (2, _) => Kind::Phone,
        (4, _) => Kind::Headset,
        (5, minor) => match (minor >> 4, minor & 0xf) {
            (1 | 3, _) => Kind::Keyboard,
            (2, _) => Kind::Mouse,
            (_, 1 | 2) => Kind::Gamepad,
            _ => Kind::Other,
        },
        _ => Kind::Other,
    }
}

/// From the appearance a low-energy device sends (Bluetooth Assigned Numbers, 2.6).
fn kind_of_appearance(category: u16, sub: u16) -> Kind {
    match (category, sub) {
        (1, _) => Kind::Phone,
        (15, 1) => Kind::Keyboard,
        (15, 2) => Kind::Mouse,
        (15, 3 | 4) => Kind::Gamepad,
        (37, _) => Kind::Headset,
        _ => Kind::Other,
    }
}

/// Windows remembers the appearance, so this does not call the device.
fn appearance(address: &str) -> Option<Kind> {
    let address = u64::from_str_radix(address, 16).ok()?;
    let device = BluetoothLEDevice::FromBluetoothAddressAsync(address)
        .ok()?
        .join()
        .ok()?;
    let looks = device.Appearance().ok()?;
    let kind = kind_of_appearance(looks.Category().ok()?, looks.SubCategory().ok()?);
    let _ = device.Close();
    Some(kind)
}

/// Every device that told its battery, with its address.
fn join(parts: &[Part]) -> Vec<(Device, Option<u32>)> {
    (parts.iter())
        .filter_map(|part| {
            let address = part.address.clone()?;
            let own = |other: &&Part| other.container == part.container;
            let source = (parts.iter().filter(own)).find(|part| part.level.is_some())?;
            let level = source.level?;
            let device = Device {
                id: address,
                name: part.name.clone(),
                link: Link::Bluetooth,
                kind: part.class.map_or(Kind::Other, kind_of_class),
                level: level.min(100),
                charging: false,
                rough: false,
                away: !part.connected,
                told: source.told.filter(|_| !part.connected),
                minutes: None,
                health: None,
            };
            Some((device, part.class))
        })
        .collect()
}

#[derive(Default)]
pub struct Bluetooth {
    /// What low-energy devices are does not change, and asking takes a moment.
    kinds: Mutex<HashMap<String, Kind>>,
}

impl Bluetooth {
    pub fn read(&self) -> Vec<Device> {
        let parts: Vec<Part> = [w!("BTHENUM"), w!("BTHLE")]
            .into_iter()
            .filter_map(List::of)
            .flat_map(|list| list.parts())
            .collect();
        let mut kinds = crate::lock(&self.kinds);
        (join(&parts).into_iter())
            .map(|(mut device, class)| {
                if class.is_none() {
                    device.kind = *kinds
                        .entry(device.id.clone())
                        .or_insert_with(|| appearance(&device.id).unwrap_or(Kind::Other));
                }
                device
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn devices_say_what_they_are() {
        // As sent by real earbuds, phones and tablets.
        assert_eq!(kind_of_class(2_360_324), Kind::Headset);
        assert_eq!(kind_of_class(5_898_764), Kind::Phone);
        assert_eq!(kind_of_class(0x002540), Kind::Keyboard);
        assert_eq!(kind_of_class(0x002580), Kind::Mouse);
        assert_eq!(kind_of_class(0x002508), Kind::Gamepad);
        assert_eq!(kind_of_class(3_031_300), Kind::Other);
        assert_eq!(kind_of_appearance(15, 2), Kind::Mouse);
        assert_eq!(kind_of_appearance(37, 65), Kind::Headset);
    }

    #[test]
    fn a_level_told_by_a_service_belongs_to_its_device() {
        let part = |container: u8, address: Option<&str>, level| Part {
            container: vec![container],
            address: address.map(Into::into),
            name: format!("part {container}"),
            level,
            told: None,
            connected: true,
            class: None,
        };
        let parts = [
            part(1, Some("aa"), None),
            part(1, None, Some(62)),
            part(2, Some("bb"), Some(43)),
            part(3, Some("cc"), None),
        ];
        let found: Vec<_> = (join(&parts).into_iter())
            .map(|(device, _)| (device.id, device.level))
            .collect();
        assert_eq!(found, [("aa".into(), 62), ("bb".into(), 43)]);
    }

    #[test]
    fn times_are_told_from_1970() {
        let time = 134_111_550_640_000_000u64.to_le_bytes();
        assert_eq!(since_1970(&time), Some(1_766_681_464_000));
        assert_eq!(since_1970(&[0; 8]), None);
    }

    #[test]
    fn text_ends_at_its_end() {
        assert_eq!(text(&[72, 0, 105, 0, 0, 0, 90, 0]), "Hi");
    }

    #[test]
    fn this_pc_can_be_read() {
        for device in Bluetooth::default().read() {
            assert!(device.level <= 100 && !device.id.is_empty());
        }
    }
}
