use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    Th,
    En,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Warns at this many percent; 0 is never.
    pub low: u8,
    /// Says when this PC or a phone on a cable is full.
    pub full: bool,
    /// Closing the window leaves the warnings working from the tray.
    pub keep_running: bool,
    pub auto_update: bool,
    /// The ids of the devices that the icon beside the clock is about. None is all that are connected.
    pub tray: Vec<String>,
    pub language: Language,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            low: 20,
            full: false,
            keep_running: true,
            auto_update: true,
            tray: Vec::new(),
            language: Language::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_from_before_the_tray_could_be_chosen_still_count() {
        let old =
            r#"{"low":10,"full":true,"keepRunning":false,"autoUpdate":false,"language":"en"}"#;
        let settings: Settings = serde_json::from_str(old).unwrap();
        assert_eq!((settings.low, settings.tray.len()), (10, 0));
    }
}
