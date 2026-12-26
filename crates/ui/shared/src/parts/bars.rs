/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:20.048471
+ Revised: 	2026/12/26 21:10:22.648964
*/

//! Bars that lie down: categories against each other, and how far something is.

use crate::Icon;
use dioxus::prelude::*;

/// A bar with its name and figure.
#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    /// What a press on it names.
    pub key: String,
    /// Its name.
    pub name: String,
    /// Its icon.
    pub icon: Option<String>,
    /// How long it is.
    pub size: f64,
    /// Its figure.
    pub value: String,
    /// Its part of all of them.
    pub part: String,
    /// Something to compare it with, drawn as a line across.
    pub usual: Option<f64>,
}

/// Bars in a column. With `on_press` they are buttons.
#[component]
pub fn Bars(
    bars: Vec<Bar>,
    #[props(default = "var(--out)")] ink: &'static str,
    #[props(default)] chosen: String,
    on_press: Option<EventHandler<String>>,
) -> Element {
    let sizes = bars.iter().flat_map(|bar| bar.usual.into_iter().chain([bar.size]));
    let most = sizes.fold(0.0, f64::max).max(1e-9);
    rsx! {
        div { class: "hb",
            for bar in bars {
                button {
                    key: "{bar.key}",
                    r#type: "button",
                    disabled: on_press.is_none(),
                    class: if !chosen.is_empty() && bar.key == chosen { "on" },
                    onclick: {
                        let key = bar.key.clone();
                        move |_| on_press.into_iter().for_each(|press| press.call(key.clone()))
                    },
                    if let Some(icon) = bar.icon.clone() {
                        Icon { name: icon }
                    }
                    span { class: "n", {bar.name.clone()} }
                    span { class: "b",
                        i { style: "width:{width(bar.size, most)}%;background:{ink}" }
                        if let Some(usual) = bar.usual {
                            em { style: "left:{width(usual, most)}%" }
                        }
                    }
                    span { class: "v", {bar.value.clone()} }
                    if !bar.part.is_empty() {
                        span { class: "x", {bar.part.clone()} }
                    }
                }
            }
        }
    }
}

fn width(size: f64, most: f64) -> f64 {
    if size <= 0.0 {
        return 0.0;
    }
    (size / most * 100.0).clamp(1.0, 100.0)
}

/// A name, a figure, and a bar that fills up to `part`.
#[component]
pub fn Meter(name: String, value: String, part: f64) -> Element {
    let width = (part * 100.0).clamp(1.5, 100.0);
    rsx! {
        div { class: "n", span { {name} } b { class: "nb v", {value} } }
        div { class: "meter", i { style: "width:{width}%" } }
    }
}
