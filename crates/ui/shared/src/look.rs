/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:30:06.709608
+ Revised: 	2026/12/26 19:30:06.709608
*/

//! The stylesheet, the font and the page's title.

use dioxus::prelude::*;

const STYLE: &str = include_str!("../assets/trebris.css");
/// Sofia Sans, SIL Open Font License 1.1.
const LATIN: Asset = asset!("/assets/fonts/sofia-sans-latin-wght-normal.woff2");
const LATIN_EXT: Asset = asset!("/assets/fonts/sofia-sans-latin-ext-wght-normal.woff2");

/// Built here because only `asset!` knows where a file is served on each target.
fn font_faces() -> String {
    let face = |file: &Asset, range: &str| {
        format!(
            "@font-face{{font-family:\"Sofia Sans\";font-weight:1 1000;font-display:block;src:url(\"{file}\") format(\"woff2\"){range}}}"
        )
    };
    let extended = ";unicode-range:U+0100-02FF,U+1E00-1EFF,U+20A0-20AB,U+20AD-20CF";
    face(&LATIN_EXT, extended) + &face(&LATIN, "")
}

/// Puts the look on the page. It goes first in the app, so the styles are part of the same drawing as the first screen.
#[component]
pub fn Look() -> Element {
    // a screen reader says it; the page is called "Dioxus app" otherwise
    use_effect(|| {
        document::eval("document.title = 'Trebris';");
    });
    rsx! {
        style { {font_faces()} }
        style { {STYLE} }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1, viewport-fit=cover" }
    }
}
