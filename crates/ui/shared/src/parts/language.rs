/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 02:00:45.458945
+ Revised: 	2026/12/27 04:37:40.174386
*/

//! The language of the app, changed from a list of flags and names.

use crate::{App, Icon};
use dioxus::prelude::*;
use trebris_i18n::Lang;

/// The flag of a language. A drawing, because Windows shows the flags of its letters as two letters.
#[component]
fn Flag(lang: Lang) -> Element {
    let drawing = match lang {
        Lang::Gl => include_str!("../../assets/flags/gl.svg"),
        Lang::En => include_str!("../../assets/flags/en.svg"),
    };
    // a picture of its own: the marks inside one drawing don't meet those of another
    let source = drawing.trim().replace('#', "%23").replace('"', "'");
    rsx! {
        img { class: "flag", src: "data:image/svg+xml,{source}", alt: "" }
    }
}

/// Puts the keyboard on what `selector` finds in the picker, once it is drawn. The page does it: telling the app of each
/// element drawn (`onmounted`) stops the Android app for good while it draws its first screen.
fn focus(selector: &str) {
    document::eval(&format!(
        "let tries = 30;
         const look = () => {{
           const found = document.querySelector('.lang {selector}');
           found ? found.focus() : --tries && requestAnimationFrame(look);
         }};
         requestAnimationFrame(look);"
    ));
}

/// The language in use, which opens the list of all of them. On its own it is the flag alone, for the corner of a screen
/// without a way to the settings; in the settings, `is_field`, it has its label, the name and an arrow.
#[component]
pub fn LanguagePick(#[props(default)] is_field: bool) -> Element {
    let app = App::get();
    let (label, now) = (app.texts().language, app.lang());
    let mut is_open = use_signal(|| false);
    let mut close = move || {
        is_open.set(false);
        focus("[aria-haspopup]");
    };
    let step = |at: usize| focus(&format!("[role=option]:nth-child({})", at + 1));
    rsx! {
        div { class: if is_field { "lang" } else { "lang alone" },
            button {
                r#type: "button",
                class: if is_field { "field" } else { "icb" },
                aria_haspopup: "listbox",
                aria_expanded: is_open(),
                aria_label: "{label}: {now.name()}",
                title: (!is_field).then_some(label),
                onclick: move |_| {
                    is_open.set(true);
                    focus("[aria-selected=true]");
                },
                if is_field {
                    small { {label} }
                    span { class: "now", Flag { lang: now } span { lang: now.code(), {now.name()} } Icon { name: "unfold" } }
                } else {
                    Flag { lang: now }
                }
            }
            if is_open() {
                // Escape, Back and a press beside the list all press this
                button { r#type: "button", class: "veil", tabindex: "-1", aria_hidden: true, "data-close": true, "data-back": true, onclick: move |_| close() }
                div { class: "langs", role: "listbox", aria_label: label,
                    for (at, lang) in Lang::ALL.into_iter().enumerate() {
                        button {
                            key: "{lang.code()}",
                            r#type: "button",
                            role: "option",
                            aria_selected: lang == now,
                            lang: lang.code(),
                            onkeydown: move |event| {
                                let to = match event.key() {
                                    Key::ArrowDown => (at + 1).min(Lang::ALL.len() - 1),
                                    Key::ArrowUp => at.saturating_sub(1),
                                    Key::Home => 0,
                                    Key::End => Lang::ALL.len() - 1,
                                    Key::Tab => return close(),
                                    _ => return,
                                };
                                event.prevent_default();
                                step(to);
                            },
                            onclick: move |_| {
                                app.set_prefs(|prefs| prefs.lang = Some(lang));
                                close();
                            },
                            Flag { lang }
                            span { {lang.name()} }
                            if lang == now {
                                Icon { name: "tick" }
                            }
                        }
                    }
                }
            }
        }
    }
}
