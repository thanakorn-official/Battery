//! The picture in the tray: a stone as full as the emptiest battery around.

use crate::device::Device;
use crate::notice::name;
use crate::settings::Language;

pub const SIDE: u32 = 32;
/// Windows cuts a longer text off, in the middle of a word.
const LONGEST: usize = 127;
const STONE: [u8; 3] = [185, 178, 183];
const RED: [u8; 3] = [224, 82, 63];
const EMPTY: [u8; 3] = [93, 89, 96];

/// The emptiest one that is here.
pub fn lowest(devices: &[Device]) -> Option<&Device> {
    (devices.iter())
        .filter(|device| !device.away)
        .min_by_key(|device| device.level)
}

/// How much of the pixel at `x`, `y` a stone with a round top covers, from 0 to 1.
fn cover(x: f32, y: f32, inset: f32) -> f32 {
    let (left, right, top, bottom) = (4.0 + inset, 28.0 - inset, 1.0 + inset, 31.0 - inset);
    let round = (right - left) / 2.0;
    let (middle, shoulder) = (16.0, top + round);
    let outside = if y < shoulder {
        ((x - middle).powi(2) + (y - shoulder).powi(2)).sqrt() - round
    } else {
        (left - x).max(x - right).max(y - bottom)
    };
    (0.5 - outside).clamp(0.0, 1.0)
}

/// RGBA, `SIDE` by `SIDE`.
pub fn picture(level: Option<u8>, low: bool) -> Vec<u8> {
    let full = if low { RED } else { STONE };
    let line = 31.0 - 30.0 * f32::from(level.unwrap_or(0)) / 100.0;
    (0..SIDE * SIDE)
        .flat_map(|at| {
            let (x, y) = ((at % SIDE) as f32 + 0.5, (at / SIDE) as f32 + 0.5);
            let filled = (y - line + 0.5).clamp(0.0, 1.0);
            // The rim keeps the shape of an empty one visible, on light and dark taskbars.
            let rim = 1.0 - cover(x, y, 3.0);
            let share = filled.max(rim);
            let mix = |to: u8, from: u8| {
                (f32::from(to) * share + f32::from(from) * (1.0 - share)).round() as u8
            };
            let [r, g, b] = [0, 1, 2].map(|i| mix(full[i], EMPTY[i]));
            [r, g, b, (cover(x, y, 0.0) * 255.0).round() as u8]
        })
        .collect()
}

pub fn text(devices: &[Device], language: Language) -> String {
    let mut text = String::new();
    for device in devices.iter().filter(|device| !device.away) {
        let line = format!("{} {}%", name(device, language), device.level);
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

    #[test]
    fn the_picture_fills_from_the_ground() {
        let at = |picture: &[u8], x: u32, y: u32| {
            let at = ((y * SIDE + x) * 4) as usize;
            [
                picture[at],
                picture[at + 1],
                picture[at + 2],
                picture[at + 3],
            ]
        };
        let half = picture(Some(50), false);
        assert_eq!(half.len(), 4096);
        assert_eq!(at(&half, 0, 0)[3], 0);
        assert_eq!(at(&half, 16, 8), [93, 89, 96, 255]);
        assert_eq!(at(&half, 16, 26), [185, 178, 183, 255]);
        assert_eq!(at(&picture(Some(10), true), 16, 30), [224, 82, 63, 255]);
    }

    #[test]
    fn the_text_fits_and_names_who_is_here() {
        let away = Device {
            away: true,
            ..sample("away", 3)
        };
        let devices = [sample("a", 40), away, sample("b", 7)];
        assert_eq!(text(&devices, Language::En), "a 40%\nb 7%");
        assert_eq!(lowest(&devices).unwrap().name, "b");
        let many: Vec<_> = (0..9).map(|_| sample(&"ก".repeat(30), 50)).collect();
        assert!(text(&many, Language::Th).encode_utf16().count() <= LONGEST);
        assert_eq!(text(&[], Language::Th), "Battery");
    }
}
