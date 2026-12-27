/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:42.830555
+ Revised: 	2026/12/27 02:08:22.879917
*/

//! The in-app updater, as the person sees it: a check at every start, a message with the new version, and a part of the settings.
//! What an update must prove is `trebris-updater`'s. The web app has nothing to update: its site serves the newest one.

#[cfg(not(target_arch = "wasm32"))]
mod closing;
#[cfg(not(target_arch = "wasm32"))]
mod line;
#[cfg(not(target_arch = "wasm32"))]
mod memory;
#[cfg(not(target_arch = "wasm32"))]
mod news;
#[cfg(not(target_arch = "wasm32"))]
mod run;
#[cfg(not(target_arch = "wasm32"))]
mod say;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
pub use self::{
    closing::{close_with, closed},
    line::{NeedsUpdate, UpdatesPanel},
    news::News,
    run::use_updates,
};
#[cfg(target_arch = "wasm32")]
pub use web::{NeedsUpdate, News, UpdatesPanel, use_updates};
