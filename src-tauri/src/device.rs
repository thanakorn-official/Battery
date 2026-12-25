//! What every battery is to the rest of the program, wherever it was read.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Laptop,
    Phone,
    Mouse,
    Keyboard,
    Headset,
    Gamepad,
    Other,
}

/// How it is connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Link {
    /// It is this PC.
    Own,
    Bluetooth,
    Cable,
    /// Its own 2.4 GHz one.
    Dongle,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    /// The same for the same device each time.
    pub id: String,
    /// Empty for this PC, which the window names itself.
    pub name: String,
    pub kind: Kind,
    pub link: Link,
    /// Percent.
    pub level: u8,
    /// Told by a phone through its file transfer, which some leave as it was when they were plugged in.
    pub rough: bool,
    /// Plugged in, as far as it is known: Bluetooth devices do not tell, and neither do most phones.
    pub charging: bool,
    /// Not here now, so `level` is the last one it told.
    pub away: bool,
    /// When an absent one told it, in milliseconds since 1970.
    pub told: Option<u64>,
    /// How long it lasts, where Windows works that out.
    pub minutes: Option<u32>,
    /// What a full charge holds today, in percent of what it held when new.
    pub health: Option<u8>,
}

/// Connected ones first, this PC at the front, and the emptiest before the rest.
pub fn sort(devices: &mut [Device]) {
    devices.sort_by(|a, b| {
        let place = |device: &Device| (device.away, device.kind != Kind::Laptop, device.level);
        place(a).cmp(&place(b)).then_with(|| a.name.cmp(&b.name))
    });
}

#[cfg(test)]
pub fn sample(id: &str, level: u8) -> Device {
    Device {
        id: id.into(),
        name: id.into(),
        kind: Kind::Mouse,
        link: Link::Bluetooth,
        level,
        charging: false,
        rough: false,
        away: false,
        told: None,
        minutes: None,
        health: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_one_to_charge_next_comes_first() {
        let away = Device {
            away: true,
            ..sample("away", 1)
        };
        let laptop = Device {
            kind: Kind::Laptop,
            ..sample("laptop", 100)
        };
        let mut all = [away, sample("full", 90), sample("low", 10), laptop];
        sort(&mut all);
        let names = all.map(|device| device.name);
        assert_eq!(names, ["laptop", "low", "full", "away"]);
    }
}
