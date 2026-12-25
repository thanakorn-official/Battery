//! Mice and keyboards on a 2.4 GHz dongle of the Rongyuan platform, which many brands sell: Attack Shark, AJAZZ,
//! Akko, MonsGeek and others. Windows knows nothing about their battery, but the dongle does.
//!
//! It is only asked for its status, as the maker's own page does: feature report `F7` to its third interface
//! (usage page FFFF, usage 2), then the answer `?, can read, keyboard %, mouse %, keyboard off, mouse off`.
//! What the bytes mean, and which dongles there are, comes from BatteryTray, MIT, Copyright (c) 2026 qu1ncky,
//! https://github.com/qu1ncky/BatteryTray.

use crate::device::{Device, Kind, Link};
use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CM_Get_Device_Interface_List_SizeW,
    CM_Get_Device_Interface_ListW, CR_SUCCESS,
};
use windows::Win32::Devices::HumanInterfaceDevice::{
    HIDP_CAPS, HIDP_STATUS_SUCCESS, HidD_FreePreparsedData, HidD_GetFeature, HidD_GetHidGuid,
    HidD_GetPreparsedData, HidD_GetProductString, HidD_SetFeature, HidP_GetCaps,
    PHIDP_PREPARSED_DATA,
};
use windows::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, HANDLE};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::core::{GUID, HSTRING, Owned, PCWSTR};

const STATUS: u8 = 0xf7;
/// Vendor and product of every dongle that answers this way.
#[rustfmt::skip]
const DONGLES: &[u32] = &[
    0x0db0197e, 0x0db08e9a, 0x145f0376, 0x145f038d, 0x14a5c045, 0x25aa2008, 0x25aa4008, 0x25aa4018, 0x31514011,
    0x31514014, 0x31514017, 0x31514021, 0x31514027, 0x3151402d, 0x31514038, 0x31515006, 0x31515007, 0x31515008,
    0x31515020, 0x31515026, 0x3151502b, 0x31515031, 0x31515037, 0x31515038, 0x3151503d, 0x3151503f, 0x31515040,
    0x31515042, 0x31515045, 0x3151504b, 0x3151504e, 0x31515050, 0x31515052, 0x31515055, 0x3151505a, 0x342de3e0,
    0x342de3e1, 0x342de3e2, 0x342de3e6, 0x342de3e7, 0x342de3e8, 0x342de3f5, 0x342de3f6, 0x342de3f7, 0x342de3fb,
    0x342de3fc, 0x342de3fd, 0x347aa302, 0x347aa305, 0x374aa205, 0x374aa217, 0x374aa220, 0x374aa223, 0x374aa226,
    0x374aa229, 0x374aa234, 0x374aa237, 0x374aa251, 0x374aa263, 0x374aa268, 0x374aa311, 0x374aa314, 0x374aa319,
    0x374aa322, 0x374aa329, 0x374aa355, 0x379a1804, 0x379a1807, 0x38a90002, 0x38ee0000, 0x38ee0002, 0x38ee0004,
    0x38ee0039, 0x391d1a04, 0x391d1a08, 0x391d1a0e, 0x391d1a13, 0x391d1a25, 0x391d1a2b, 0x391d1a34, 0x391d2017,
    0x391d2a05, 0x39ab7000, 0x39ab7003, 0x39ab7006, 0x39ab7007, 0x39ab7008, 0x39ab7009,
];
/// The same mice on their charging cable, where they leave the dongle and tell nobody their level.
#[rustfmt::skip]
const CABLES: &[u32] = &[
    0x25aa4005, 0x25aa4006, 0x25aa4007, 0x25aa4019, 0x3151400b, 0x31514026, 0x3151402a, 0x31515032, 0x31515035,
    0x3151503a, 0x31515043, 0x31515058, 0x347aa301, 0x347aa304, 0x374aa310, 0x374aa313, 0x374aa318, 0x374aa321,
    0x374aa328, 0x374aa354, 0x379a3357, 0x38a90019, 0x38a90021, 0x38ee0038, 0x391d1004, 0x391d1008, 0x391d100f,
    0x391d1015, 0x391d1028, 0x391d102f, 0x391d103a, 0x39ab6001, 0x39ab6003, 0x39ab6007, 0x39ab6009,
];
/// Asked this often before a dongle counts as silent.
const TRIES: usize = 3;

/// Remembers what the devices told, because one that sleeps tells nothing.
#[derive(Default)]
pub struct Dongles {
    told: HashMap<String, Device>,
}

impl Dongles {
    pub fn read(&mut self) -> Vec<Device> {
        let paths = interfaces();
        let on_cable = paths.iter().any(|path| is_one_of(path, CABLES).is_some());
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let now = now.map_or(0, |now| now.as_millis() as u64);
        let mut found = Vec::new();
        for path in &paths {
            let Some(product) = is_one_of(path, DONGLES) else {
                continue;
            };
            let Some((answer, name)) = ask(path) else {
                continue;
            };
            for slot in slots(product, &answer, &name) {
                found.extend(self.remember(slot, on_cable, now));
            }
        }
        // An unplugged dongle takes its devices with it.
        self.told
            .retain(|id, _| found.iter().any(|device| device.id == *id));
        found
    }

    /// What is known of a device now. One that was never here is none: every dongle has room for a mouse and a
    /// keyboard.
    fn remember(&mut self, slot: Slot, on_cable: bool, now: u64) -> Option<Device> {
        let device = |level| Device {
            id: slot.id.clone(),
            name: slot.name.clone(),
            kind: slot.kind,
            link: Link::Dongle,
            level,
            rough: false,
            charging: false,
            away: false,
            told: Some(now),
            minutes: None,
            health: None,
        };
        if let Some(level) = slot.level {
            self.told.insert(slot.id.clone(), device(level));
            return Some(Device {
                told: None,
                ..device(level)
            });
        }
        let last = self.told.get(&slot.id)?.clone();
        if on_cable && slot.kind == Kind::Mouse {
            // It charges, and its level is not told until it is off the cable.
            return Some(Device {
                link: Link::Cable,
                charging: true,
                rough: true,
                told: None,
                ..last
            });
        }
        Some(Device { away: true, ..last })
    }
}

/// A place for a device on a dongle; without a level nothing is there, or it sleeps.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Slot {
    id: String,
    name: String,
    kind: Kind,
    level: Option<u8>,
}

fn slots(product: u32, answer: &[u8], name: &str) -> Vec<Slot> {
    let slot = |kind, word, level: usize, off: usize, name: String| Slot {
        id: format!("dongle:{product:08x}:{word}"),
        name,
        kind,
        // 0 is told right after waking up, before the device has said anything.
        level: (answer[off] == 0 && (1..=100).contains(&answer[level])).then_some(answer[level]),
    };
    // Many brands share a product number, so only what the dongle calls itself is certain.
    let mouse = if name.is_empty() { "2.4G Mouse" } else { name };
    vec![
        slot(Kind::Mouse, "mouse", 3, 5, mouse.into()),
        slot(Kind::Keyboard, "keyboard", 2, 4, "2.4G Keyboard".into()),
    ]
}

/// The product of the third interface at a path such as `\\?\hid#vid_3151&pid_402d&mi_02#…`, if it is listed.
fn is_one_of(path: &str, products: &[u32]) -> Option<u32> {
    let path = path.to_lowercase();
    let part = |name| {
        let from = path.find(name)? + 4;
        u32::from_str_radix(path.get(from..from + 4)?, 16).ok()
    };
    let product = part("vid_")? << 16 | part("pid_")?;
    (path.contains("&mi_02") && products.contains(&product)).then_some(product)
}

/// Every input device here. Asking for the list opens none of them.
fn interfaces() -> Vec<String> {
    unsafe {
        let hid: GUID = HidD_GetHidGuid();
        let mut size = 0;
        let present = CM_GET_DEVICE_INTERFACE_LIST_PRESENT;
        if CM_Get_Device_Interface_List_SizeW(&mut size, &hid, None, present) != CR_SUCCESS {
            return Vec::new();
        }
        // One may be plugged in right now.
        let mut list = vec![0; size as usize + 1024];
        if CM_Get_Device_Interface_ListW(&hid, None, &mut list, present) != CR_SUCCESS {
            return Vec::new();
        }
        (list
            .split(|word| *word == 0)
            .filter(|path| !path.is_empty()))
        .map(String::from_utf16_lossy)
        .collect()
    }
}

/// The status and the name of a dongle.
fn ask(path: &str) -> Option<(Vec<u8>, String)> {
    unsafe {
        let file = CreateFileW(
            &HSTRING::from(path),
            (GENERIC_READ | GENERIC_WRITE).0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        );
        let file = Owned::new(file.ok()?);
        let caps = caps(*file)?;
        let size = usize::from(caps.FeatureReportByteLength);
        if (caps.UsagePage, caps.Usage) != (0xffff, 2) || size < 7 {
            return None;
        }
        for _ in 0..TRIES {
            let mut question = vec![0u8; size];
            question[1] = STATUS;
            if !HidD_SetFeature(*file, question.as_ptr().cast(), size as u32) {
                return None;
            }
            std::thread::sleep(Duration::from_millis(20));
            let mut answer = vec![0u8; size];
            // Only zeros is a dongle that has not filled in its answer yet.
            if HidD_GetFeature(*file, answer.as_mut_ptr().cast(), size as u32)
                && answer[2..7].iter().any(|byte| *byte != 0)
            {
                let mut name = [0u16; 127];
                let size = size_of_val(&name) as u32;
                let named = HidD_GetProductString(*file, name.as_mut_ptr().cast(), size);
                let name = PCWSTR(name.as_ptr()).to_string().ok().filter(|_| named);
                return Some((answer, name.unwrap_or_default()));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        None
    }
}

unsafe fn caps(file: HANDLE) -> Option<HIDP_CAPS> {
    unsafe {
        let mut parsed = PHIDP_PREPARSED_DATA::default();
        if !HidD_GetPreparsedData(file, &mut parsed) {
            return None;
        }
        let mut caps = HIDP_CAPS::default();
        let well = HidP_GetCaps(parsed, &mut caps) == HIDP_STATUS_SUCCESS;
        let _ = HidD_FreePreparsedData(parsed);
        well.then_some(caps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const R3: u32 = 0x3151402d;

    fn mouse(answer: [u8; 7]) -> Slot {
        slots(R3, &answer, "2.4G Wireless Mouse").remove(0)
    }

    #[test]
    fn only_the_right_part_of_a_known_dongle_is_asked() {
        let path = |id: &str| format!(r"\\?\HID#{id}#8&2118e11f&0&0000#{{4d1e55b2}}");
        assert_eq!(
            is_one_of(&path("VID_3151&PID_402D&MI_02"), DONGLES),
            Some(R3)
        );
        assert_eq!(
            is_one_of(&path("VID_3151&PID_402D&MI_01&Col04"), DONGLES),
            None
        );
        assert_eq!(is_one_of(&path("VID_046D&PID_402D&MI_02"), DONGLES), None);
        assert_eq!(is_one_of("nothing", DONGLES), None);
    }

    #[test]
    fn a_mouse_is_called_what_its_dongle_says() {
        assert_eq!(mouse([0, 1, 0, 80, 1, 0, 1]).name, "2.4G Wireless Mouse");
        assert_eq!(slots(0x31514011, &[0; 7], "")[0].name, "2.4G Mouse");
    }

    #[test]
    fn a_mouse_that_sleeps_keeps_its_last_level() {
        let mut dongles = Dongles::default();
        let asleep = mouse([0, 1, 0, 80, 1, 1, 1]);
        assert_eq!(asleep.level, None);
        assert_eq!(dongles.remember(asleep.clone(), false, 1), None);

        let here = dongles
            .remember(mouse([0, 1, 0, 80, 1, 0, 1]), false, 2)
            .unwrap();
        assert_eq!((here.level, here.away, here.told), (80, false, None));
        let away = dongles.remember(asleep.clone(), false, 3).unwrap();
        assert_eq!((away.level, away.away, away.told), (80, true, Some(2)));
        let cable = dongles.remember(asleep, true, 4).unwrap();
        assert!(cable.charging && cable.rough && !cable.away && cable.link == Link::Cable);
        // Awake, but it has not said anything yet.
        assert_eq!(mouse([0, 1, 0, 0, 1, 0, 1]).level, None);
    }

    #[test]
    #[ignore = "asks the dongles that are plugged in"]
    fn the_dongles_here() {
        for path in interfaces() {
            if let Some(product) = is_one_of(&path, DONGLES) {
                println!("{product:08x} {:?}", ask(&path));
            }
        }
        println!("{:#?}", Dongles::default().read());
    }
}
