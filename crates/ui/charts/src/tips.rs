/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:44:38.779167
+ Revised: 	2026/12/26 21:10:20.659650
*/

//! The box with exact figures.

use dioxus::prelude::*;

/// Shows a graph's exact figures where the pointer or the keyboard is. Call it once, at the root.
pub fn use_tips() {
    use_effect(|| {
        document::eval(include_str!("tips.js"));
    });
}
