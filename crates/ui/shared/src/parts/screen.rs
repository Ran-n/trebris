/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:20.326796
+ Revised: 	2026/12/26 21:10:22.875403
*/

//! What a screen is made of.

use crate::{App, Icon, Nav, Screen, Theme};
use dioxus::prelude::*;

/// Trebris's logo, drawn in the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Logo {
    /// The door alone, for a dark ground.
    Door,
    /// The door and the name, for a dark ground.
    Named,
}

impl Logo {
    /// The logo as an element.
    ///
    /// # Errors
    /// None: an element is a result by its type.
    pub fn draw(self) -> Element {
        let svg = match self {
            Self::Door => include_str!("../../../../../media/logo/trebris_logo_dark.svg"),
            Self::Named => include_str!("../../../../../media/logo/trebris_logo_text_horizontal_dark.svg"),
        };
        rsx! { div { class: "logo", role: "img", aria_label: "Trebris", dangerous_inner_html: svg } }
    }
}

/// A screen's title, with the way back when there is one, and the buttons that are on every screen.
#[component]
pub fn Head(title: String, back: Option<Screen>) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    rsx! {
        header { class: "hd",
            if let Some(back) = back {
                button { r#type: "button", "data-back": true, aria_label: t.back, onclick: move |_| nav.go(back.clone()), Icon { name: "back" } }
            }
            h1 { tabindex: -1, {title} }
            Buttons {}
        }
    }
}

/// The buttons that are on every screen: the theme, hiding the amounts, and on a phone the way to the settings.
#[component]
pub fn Buttons() -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let turn = move |_| {
        spawn(async move {
            let asks = "return document.documentElement.classList.contains('dark') || (!document.documentElement.classList.contains('light') && matchMedia('(prefers-color-scheme:dark)').matches);";
            let is_dark = document::eval(asks).join::<bool>().await.unwrap_or_default();
            app.set_prefs(|prefs| prefs.theme = if is_dark { Theme::Light } else { Theme::Dark });
        });
    };
    let hides = app.prefs().read().hides_amounts;
    rsx! {
        button { r#type: "button", class: "icb", aria_label: t.light_or_dark, title: t.light_or_dark, onclick: turn, Icon { name: "moon" } }
        button {
            r#type: "button",
            class: "icb",
            aria_label: t.hide_amounts,
            title: t.hide_amounts,
            aria_pressed: hides,
            onclick: move |_| app.set_prefs(|prefs| prefs.hides_amounts = !hides),
            Icon { name: if hides { "eye_off" } else { "eye" } }
        }
        button { r#type: "button", class: "icb ph", aria_label: t.you, onclick: move |_| nav.go(Screen::You), Icon { name: "you" } }
    }
}

/// A panel `span` twelfths wide.
#[component]
pub fn Panel(
    span: u8,
    #[props(default, into)] title: String,
    #[props(default, into)] sub: String,
    #[props(default)] class: &'static str,
    children: Element,
) -> Element {
    rsx! {
        section { class: "p w{span} {class}",
            if !title.is_empty() {
                h2 { {title} }
            }
            if !sub.is_empty() {
                div { class: "mut", {sub} }
            }
            {children}
        }
    }
}

/// A figure with its name over it and what it means under it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Figure {
    /// Its name.
    pub name: String,
    /// The figure.
    pub value: String,
    /// What it means.
    pub sub: String,
    /// `up`, `down`, or nothing.
    pub tone: &'static str,
}

/// Figures side by side.
#[component]
pub fn Figures(figures: Vec<Figure>) -> Element {
    rsx! {
        div { class: "kp w12",
            for figure in figures {
                div { key: "{figure.name}",
                    div { class: "mut sm", {figure.name.clone()} }
                    div { class: "num", {figure.value.clone()} }
                    div { class: if figure.tone.is_empty() { "sm mut" } else { "sm {figure.tone}" }, {figure.sub.clone()} }
                }
            }
        }
    }
}

/// What each colour of a graph is.
#[component]
pub fn Legend(inks: Vec<(&'static str, &'static str)>) -> Element {
    rsx! {
        div { class: "key",
            for (ink, name) in inks {
                span { key: "{name}", i { style: "background:{ink}" } {name} }
            }
        }
    }
}

/// A few choices side by side, one of them on.
#[component]
pub fn Segments<T: Clone + PartialEq + 'static>(
    label: &'static str,
    choices: Vec<(T, &'static str)>,
    value: T,
    on_choose: EventHandler<T>,
) -> Element {
    rsx! {
        div { class: "seg", role: "group", aria_label: label,
            for (choice, name) in choices {
                button {
                    key: "{name}",
                    r#type: "button",
                    class: if choice == value { "on" },
                    aria_pressed: choice == value,
                    onclick: move |_| on_choose.call(choice.clone()),
                    {name}
                }
            }
        }
    }
}
