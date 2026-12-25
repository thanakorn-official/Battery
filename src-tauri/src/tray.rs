//! What the tray says: one number for the devices it is about, and who has how much.

use crate::device::Device;
use crate::notice::name;
use crate::settings::{Language, Settings};
use noah_kit::badge::{self, Bar, Mood};
use tauri::image::Image;

/// Windows cuts a longer text off, in the middle of a word.
const LONGEST: usize = 127;

/// The devices that the user wants to see in the tray. Everything that is here, unless some were chosen;
/// those are listed even when they are away.
fn chosen<'a>(devices: &'a [Device], settings: &Settings) -> Vec<&'a Device> {
    let of = &settings.tray;
    let wanted = |device: &&Device| {
        if of.is_empty() {
            !device.away
        } else {
            of.contains(&device.id)
        }
    };
    devices.iter().filter(wanted).collect()
}

/// One number for all that are here: the average. The mood is that of the one that matters most, so an empty
/// mouse is not hidden behind a full laptop.
fn sum_up(devices: &[&Device], low: u8) -> Option<(u8, Mood)> {
    let here: Vec<_> = devices.iter().filter(|device| !device.away).collect();
    let sum: usize = here.iter().map(|device| usize::from(device.level)).sum();
    let average = (sum + here.len() / 2).checked_div(here.len())?;
    let mood = if (here.iter()).any(|device| !device.charging && device.level <= low) {
        Mood::Bad
    } else if here.iter().any(|device| device.charging) {
        Mood::Good
    } else {
        Mood::Plain
    };
    Some((average.min(100) as u8, mood))
}

pub fn picture(devices: &[Device], settings: &Settings) -> Image<'static> {
    match sum_up(&chosen(devices, settings), settings.low) {
        Some((level, mood)) => badge::draw(
            &level.to_string(),
            mood,
            Bar::Level(f32::from(level) / 100.0),
        ),
        None => tauri::include_image!("icons/32x32.png"),
    }
}

pub fn text(devices: &[Device], settings: &Settings) -> String {
    let language = settings.language;
    let mut text = String::new();
    for device in chosen(devices, settings) {
        let away = match language {
            _ if !device.away => "",
            Language::Th => " (ไม่ได้เชื่อมต่อ)",
            Language::En => " (not connected)",
        };
        let line = format!("{} {}%{away}", name(device, language), device.level);
        let more = usize::from(!text.is_empty());
        if text.encode_utf16().count() + more + line.encode_utf16().count() > LONGEST {
            break;
        }
        if more > 0 {
            text.push('\n');
        }
        text.push_str(&line);
    }
    if text.is_empty() {
        text.push_str("Battery");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::sample;

    fn about(of: &[&str], language: Language) -> Settings {
        Settings {
            tray: of.iter().map(|id| id.to_string()).collect(),
            language,
            ..Settings::default()
        }
    }

    fn away(id: &str, level: u8) -> Device {
        Device {
            away: true,
            ..sample(id, level)
        }
    }

    #[test]
    fn several_devices_are_one_average_and_the_worst_sets_the_mood() {
        let sum_up = |devices: &[Device], of: &[&str]| {
            sum_up(&chosen(devices, &about(of, Language::En)), 20)
        };
        let charging = Device {
            charging: true,
            ..sample("c", 10)
        };
        assert_eq!(sum_up(&[], &[]), None);
        assert_eq!(sum_up(&[away("away", 3)], &[]), None);
        let some = [sample("a", 40), away("away", 3), sample("b", 65)];
        assert_eq!(sum_up(&some, &[]), Some((53, Mood::Plain)));
        assert_eq!(
            sum_up(std::slice::from_ref(&charging), &[]),
            Some((10, Mood::Good))
        );
        let worst = [sample("a", 100), charging, sample("b", 20)];
        assert_eq!(sum_up(&worst, &[]), Some((43, Mood::Bad)));
    }

    #[test]
    fn the_icon_is_only_about_the_chosen_devices() {
        let devices = [
            sample("a", 40),
            away("gone", 3),
            sample("b", 7),
            sample("c", 90),
        ];
        let chosen = |of: &[&str]| sum_up(&chosen(&devices, &about(of, Language::En)), 20);
        assert_eq!(chosen(&["a"]), Some((40, Mood::Plain)));
        assert_eq!(chosen(&["a", "c", "gone"]), Some((65, Mood::Plain)));
        assert_eq!(chosen(&["gone"]), None);
        assert_eq!(chosen(&["never seen"]), None);
        assert_eq!(
            text(&devices, &about(&["a", "gone"], Language::En)),
            "a 40%\ngone 3% (not connected)"
        );
    }

    #[test]
    fn the_text_fits_and_names_who_is_here() {
        let devices = [sample("a", 40), away("away", 3), sample("b", 7)];
        assert_eq!(text(&devices, &about(&[], Language::En)), "a 40%\nb 7%");
        let many: Vec<_> = (0..9).map(|_| sample(&"ก".repeat(30), 50)).collect();
        let all = about(&[], Language::Th);
        assert!(text(&many, &all).encode_utf16().count() <= LONGEST);
        assert_eq!(text(&[], &all), "Battery");
    }
}
