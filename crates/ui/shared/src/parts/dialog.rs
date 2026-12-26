/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:20.117027
+ Revised: 	2026/12/26 21:10:22.700729
*/

//! A small dialog over everything else.

use crate::{App, Icon, Nav};
use dioxus::prelude::*;

/// A dialog. The page closes it with Escape and the phone with its way back, both through the button marked
/// `data-close`.
#[component]
pub fn Dialog(title: String, on_save: EventHandler, children: Element) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let save = move |event: FormEvent| {
        event.prevent_default();
        on_save.call(());
    };
    rsx! {
        div { class: "over ask", "data-over": true,
            form { class: "box", role: "dialog", aria_modal: true, aria_label: "{title}", onsubmit: save,
                div { class: "dh",
                    h2 { "{title}" }
                    button { r#type: "button", "data-close": true, "data-back": true, aria_label: app.texts().close, onclick: move |_| nav.answered(), Icon { name: "close" } }
                }
                div { class: "db", {children} }
            }
        }
    }
}

/// What went wrong, said where the person looks.
#[component]
pub fn Failed(why: String) -> Element {
    rsx! {
        if !why.is_empty() {
            p { class: "error", role: "alert", {why} }
        }
    }
}

/// The buttons that end a dialog: what it is for, and what else can be done.
#[component]
pub fn Actions(save: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "actions",
            button { r#type: "submit", class: "btn", {save} }
        }
        {children}
    }
}
