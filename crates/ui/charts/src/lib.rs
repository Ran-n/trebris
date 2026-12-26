/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:44:38.653372
+ Revised: 	2026/12/26 21:10:20.479286
*/

//! The graphs. Each is a plain function from figures to the inside of an SVG, for the width there is; [`Chart`] measures
//! that width and draws again when it changes. Gold is what is one's own or kept, blue what is owed or spent.

mod axis;
mod columns;
mod dial;
mod draw;
mod flow;
mod lines;
mod tips;

pub use columns::{Column, Columns, Pair, Year, fall, pairs, years};
pub use dial::{dial, spark};
pub use draw::escape;
pub use flow::{Stream, streams};
pub use lines::{Band, Line, Lines, Look, Reference, lines};
pub use tips::use_tips;

use dioxus::prelude::*;

/// The size a graph has to fill, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    /// Its width.
    pub width: f64,
    /// Its height.
    pub height: f64,
}

impl Size {
    /// Whether it is as narrow as a phone.
    #[must_use]
    pub fn is_narrow(self) -> bool {
        self.width < 420.0
    }
}

/// A graph as wide as its place and `height` tall. `label` says what it shows to whoever can't see it.
#[component]
pub fn Chart(height: f64, label: String, draw: Callback<Size, String>) -> Element {
    let mut width = use_signal(|| 0.0);
    let measured = move |event: ResizeEvent| {
        if let Ok(size) = event.data().get_content_box_size() {
            let fresh = size.width.round();
            if (fresh - *width.peek()).abs() > 0.5 {
                width.set(fresh);
            }
        }
    };
    let size = Size { width: width(), height };
    rsx! {
        div { class: "ch", style: "height:{height}px", onresize: measured,
            if size.width > 0.0 {
                svg {
                    width: "{size.width}",
                    height: "{height}",
                    view_box: "0 0 {size.width} {height}",
                    role: "img",
                    "aria-label": label,
                    dangerous_inner_html: draw.call(size),
                }
            }
        }
    }
}
