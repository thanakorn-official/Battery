//! When to speak up: once when a battery gets low, once when it is full, and not again until it has
//! clearly moved on.

use crate::device::{Device, Link};
use crate::settings::{Language, Settings};
use std::collections::HashSet;

/// How far a battery must move before the same thing is worth saying again.
const MOVED: u8 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Why {
    Low,
    Full,
}

#[derive(Default)]
pub struct Notices {
    said: HashSet<(String, Why)>,
    /// After the first look a battery that was full all along is no news.
    looked: bool,
}

impl Notices {
    /// What to say now, and remembers that it was said.
    pub fn due<'a>(
        &mut self,
        devices: &'a [Device],
        settings: &Settings,
    ) -> Vec<(Why, &'a Device)> {
        let mut due = Vec::new();
        for device in devices.iter().filter(|device| !device.away) {
            let low = settings.low > 0 && device.level <= settings.low && !device.charging;
            let low_over = device.charging || device.level >= settings.low.saturating_add(MOVED);
            let plugged = device.charging || device.link == Link::Cable;
            let full = plugged && device.level == 100;
            let full_over = device.level <= 100 - MOVED;
            for (why, is, over) in [(Why::Low, low, low_over), (Why::Full, full, full_over)] {
                let key = (device.id.clone(), why);
                if is {
                    let new = self.said.insert(key);
                    if new && (why == Why::Low || (settings.full && self.looked)) {
                        due.push((why, device));
                    }
                } else if over {
                    self.said.remove(&key);
                }
            }
        }
        self.looked = true;
        due
    }
}

pub fn name(device: &Device, language: Language) -> &str {
    match (device.name.as_str(), language) {
        ("", Language::Th) => "คอมเครื่องนี้",
        ("", Language::En) => "This PC",
        (name, _) => name,
    }
}

/// Title and text.
pub fn words(why: Why, device: &Device, language: Language) -> (String, &'static str) {
    let (name, level) = (name(device, language), device.level);
    match (why, language) {
        (Why::Low, Language::Th) => (format!("{name} เหลือ {level}%"), "ชาร์จก่อนแบตหมด"),
        (Why::Low, Language::En) => (
            format!("{name} is at {level}%"),
            "Charge it before it runs out.",
        ),
        (Why::Full, Language::Th) => (format!("{name} ชาร์จเต็มแล้ว"), "ถอดสายได้"),
        (Why::Full, Language::En) => (format!("{name} is full"), "You can unplug it."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::sample;

    fn said(notices: &mut Notices, device: Device, settings: &Settings) -> Vec<Why> {
        let devices = [device];
        let due = notices.due(&devices, settings);
        due.into_iter().map(|(why, _)| why).collect()
    }

    #[test]
    fn a_low_battery_is_told_once_until_it_was_charged() {
        let (mut notices, settings) = (Notices::default(), Settings::default());
        let mut at = |level| said(&mut notices, sample("mouse", level), &settings);
        assert_eq!(at(21), []);
        assert_eq!(at(20), [Why::Low]);
        // Readings waver by a few percent.
        for level in [19, 22, 20, 5] {
            assert_eq!(at(level), [], "{level}");
        }
        assert_eq!(at(80), []);
        assert_eq!(at(18), [Why::Low]);
    }

    #[test]
    fn nothing_is_said_about_what_charges_or_is_away_or_not_wanted() {
        let settings = Settings::default();
        let charging = Device {
            charging: true,
            ..sample("a", 5)
        };
        let away = Device {
            away: true,
            ..sample("b", 5)
        };
        let mut notices = Notices::default();
        assert_eq!(said(&mut notices, charging, &settings), []);
        assert_eq!(said(&mut notices, away, &settings), []);
        let never = Settings { low: 0, ..settings };
        assert_eq!(said(&mut notices, sample("c", 0), &never), []);
    }

    #[test]
    fn full_is_told_when_it_becomes_full() {
        let settings = Settings {
            full: true,
            ..Settings::default()
        };
        let phone = |id: &str, level| Device {
            link: Link::Cable,
            ..sample(id, level)
        };
        let mut notices = Notices::default();
        assert_eq!(said(&mut notices, phone("full before", 100), &settings), []);
        assert_eq!(said(&mut notices, phone("full before", 100), &settings), []);
        assert_eq!(said(&mut notices, phone("new", 99), &settings), []);
        assert_eq!(
            said(&mut notices, phone("new", 100), &settings),
            [Why::Full]
        );
        assert_eq!(said(&mut notices, phone("new", 100), &settings), []);
        // A mouse at 100% is not on a charger.
        assert_eq!(said(&mut notices, sample("mouse", 100), &settings), []);
    }

    #[test]
    fn this_pc_has_no_name_of_its_own() {
        let (title, _) = words(Why::Low, &sample("", 12), Language::En);
        assert_eq!(title, "This PC is at 12%");
    }
}
