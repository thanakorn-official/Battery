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
    pub language: Language,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            low: 20,
            full: false,
            keep_running: true,
            auto_update: true,
            language: Language::default(),
        }
    }
}
