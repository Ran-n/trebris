/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:30:06.746324
+ Revised: 	2026/12/26 19:30:06.746324
*/

//! The settings of this device. They say nothing about anybody's money.

use serde::{Deserialize, Serialize};

/// Light, dark, or as the system says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    /// As the system says.
    #[default]
    System,
    /// Light.
    Light,
    /// Dark.
    Dark,
}

/// The settings of this device.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// Names this device in the ledger's lines.
    pub device: String,
    /// The theme.
    pub theme: Theme,
    /// Whether amounts are blurred.
    pub hides_amounts: bool,
}

impl Prefs {
    /// The settings kept last, with a device id if there was none.
    #[must_use]
    pub fn kept() -> Self {
        let text = trebris_storage::settings().unwrap_or_default();
        let mut prefs: Self = serde_json::from_str(&text).unwrap_or_default();
        if prefs.device.is_empty() {
            prefs.device = trebris_clock::new_id();
            prefs.keep();
        }
        prefs
    }

    /// Keeps the settings for the next start.
    pub fn keep(&self) {
        let text = serde_json::to_string(self).unwrap_or_default();
        if let Err(err) = trebris_storage::keep_settings(&text) {
            tracing::error!(%err, "the settings weren't kept");
        }
    }
}
