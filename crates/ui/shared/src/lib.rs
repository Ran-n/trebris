/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:30:06.669726
+ Revised: 	2026/12/26 19:30:06.669726
*/

//! What every screen shares: the state, the look and the controls.

mod app;
mod look;
mod prefs;
mod typed;

pub use app::{App, Opening};
pub use look::Look;
pub use prefs::{Prefs, Theme};
pub use typed::{TextLine, Typed, use_typed};
