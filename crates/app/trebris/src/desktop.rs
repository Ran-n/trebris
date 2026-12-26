/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:30:06.861635
+ Revised: 	2026/12/26 19:30:06.861635
*/

//! The desktop's window.

use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use trebris_ui_workspace::Shell;

/// Opens the app's window. The web view keeps its own files beside the app's data.
pub fn start() {
    let config = Config::new().with_window(window()).with_menu(None);
    let config = match trebris_paths::data_dir() {
        Ok(dir) => config.with_data_directory(dir.join("webview")),
        Err(_) => config,
    };
    dioxus::LaunchBuilder::desktop().with_cfg(config).launch(Shell);
}

/// `TREBRIS_HIDDEN_WINDOW` keeps a debug build's window off the screen, for the tests.
fn window() -> WindowBuilder {
    let hidden = cfg!(debug_assertions) && std::env::var_os("TREBRIS_HIDDEN_WINDOW").is_some();
    WindowBuilder::new()
        .with_title("Trebris")
        .with_visible(!hidden)
        .with_inner_size(LogicalSize::new(1280.0, 860.0))
        .with_min_inner_size(LogicalSize::new(340.0, 560.0))
}
