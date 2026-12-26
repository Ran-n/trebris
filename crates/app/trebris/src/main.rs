/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:30:06.901888
+ Revised: 	2026/12/26 23:27:53.674146
*/

//! Trebris: what everything you own is worth. This crate only starts it on each platform.

// a release on Windows is a windowed program: no console opens beside it
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(all(feature = "desktop", not(any(target_arch = "wasm32", target_os = "android"))))]
mod bundle;
#[cfg(all(feature = "desktop", not(any(target_arch = "wasm32", target_os = "android"))))]
mod desktop;

fn main() {
    #[cfg(all(feature = "desktop", not(any(target_arch = "wasm32", target_os = "android"))))]
    desktop::start();
    #[cfg(not(all(feature = "desktop", not(any(target_arch = "wasm32", target_os = "android")))))]
    dioxus::launch(trebris_ui_workspace::Shell);
}
