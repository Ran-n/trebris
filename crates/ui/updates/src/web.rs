/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:48.999176
+ Revised: 	2026/12/26 23:00:53.133101
*/

//! The web app's side: nothing, since the site always serves the newest version.

use dioxus::prelude::*;
use trebris_ui_shared::App;

/// Starts nothing.
pub fn use_updates(_app: App) {}

/// Never has news.
#[component]
pub fn News() -> Element {
    rsx! {}
}

/// Has no part in the settings.
#[component]
pub fn UpdatesPanel() -> Element {
    rsx! {}
}

/// The page is always the newest one.
#[component]
pub fn NeedsUpdate() -> Element {
    rsx! {}
}
