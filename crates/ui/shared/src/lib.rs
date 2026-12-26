/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:30:06.669726
+ Revised: 	2026/12/26 21:10:16.256719
*/

//! What every screen shares: the state, the look and the controls.

mod app;
mod ask;
mod icons;
mod keeping;
mod look;
mod names;
mod nav;
mod outside;
mod page;
mod parts;
mod prefs;
mod typed;
mod words;

pub use app::{App, Opening};
pub use icons::{FOR_CATEGORIES, Icon};
pub use look::Look;
pub use names::{class_icon, class_name, goal_name, step_name};
pub use nav::{Adding, Ask, Filter, MoneyPart, Nav, Screen, Sheet, Toast};
pub use outside::{copy, open_page, read_file, save_file};
pub use page::{use_bars, use_heading, use_page, use_theme, use_ticker};
pub use parts::*;
pub use prefs::{Prefs, Theme};
pub use typed::{TextLine, Typed, use_typed};
pub use words::{Says, to_decimal, to_float};
