/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:44.907764
+ Revised: 	2026/12/27 02:08:22.913906
*/

//! The message over every screen: a new version, its download, and what came of it.

use dioxus::prelude::*;
use trebris_i18n::fill;
use trebris_ui_shared::{App, Nav, open_page};

use crate::run::{Note, Stage, Updates};
use crate::{closing, say};

/// The updater's message, when it has one.
#[component]
pub fn News() -> Element {
    let updates = Updates::get();
    let shown = match updates.stage.read().clone() {
        Stage::Downloading(version, step) => {
            rsx! { Downloading { text: say::progress(App::get().texts(), &version, step) } }
        }
        Stage::Ready(version) => rsx! { Ready { version: version.to_string() } },
        Stage::Idle | Stage::Checking if updates.note.read().is_some() => rsx! { Told {} },
        Stage::Idle | Stage::Checking => rsx! { Offered {} },
    };
    rsx! { {shown} }
}

/// The new version, unless its message was hidden.
#[component]
fn Offered() -> Element {
    let updates = Updates::get();
    let (app, nav) = (App::get(), Nav::get());
    let words = app.texts();
    let hidden = updates.hidden.read().clone();
    let Some(version) = updates
        .offer()
        .map(|o| o.release.version)
        .filter(|v| Some(v) != hidden.as_ref())
    else {
        return rsx! {};
    };
    let label = if cfg!(target_os = "android") {
        words.up_update_phone
    } else {
        words.up_update
    };
    let is_checking = *updates.stage.read() == Stage::Checking;
    let name = version.to_string();
    let hide = move |_| {
        let mut hidden = updates.hidden;
        hidden.set(Some(version.clone()));
    };
    rsx! {
        section { class: "news", role: "status",
            p { {fill(words.up_available, &[&name])} }
            button { r#type: "button", class: "btn", disabled: app.is_writing() || is_checking, onclick: move |_| updates.update(app, nav), {label} }
            div { class: "pair",
                button { r#type: "button", class: "link", onclick: move |_| updates.skip(), {words.up_skip} }
                button { r#type: "button", class: "link", onclick: hide, {words.up_hide} }
            }
        }
    }
}

#[component]
fn Downloading(text: String) -> Element {
    let updates = Updates::get();
    let words = App::get().texts();
    rsx! {
        section { class: "news", role: "status",
            p { {text} }
            button { r#type: "button", class: "link", onclick: move |_| updates.stop(), {words.cancel} }
        }
    }
}

/// The new version is in place, and waits until the person has finished what they are writing down.
#[component]
fn Ready(version: String) -> Element {
    let app = App::get();
    let words = app.texts();
    rsx! {
        section { class: "news", role: "status",
            p { {fill(words.up_waits, &[&version])} }
            button { r#type: "button", class: "link", disabled: app.is_writing(), onclick: move |_| closing::restart(), {words.up_restart} }
        }
    }
}

/// What came of an update.
#[component]
fn Told() -> Element {
    let mut updates = Updates::get();
    let words = App::get().texts();
    let Some(note) = updates.note.read().clone() else {
        return rsx! {};
    };
    let (text, page) = match note {
        Note::Updated => (fill(words.up_updated, &[&updates.version().to_string()]), None),
        Note::Handed => (words.up_handed.to_owned(), None),
        Note::Allow => (words.up_allow.to_owned(), None),
        Note::Failed(version, page, err) => (say::failure(words, &version, &err), Some(page)),
        Note::Stopped(setup) => {
            let log = setup.log.display().to_string();
            (
                fill(words.up_stopped, &[&setup.version.to_string(), &log]),
                Some(setup.page),
            )
        }
    };
    rsx! {
        section { class: "news", role: "status",
            p { {text} }
            div { class: "pair",
                if let Some(page) = page {
                    button { r#type: "button", class: "link", onclick: move |_| open_page(&page), {words.up_page} }
                }
                button { r#type: "button", class: "link", onclick: move |_| updates.note.set(None), {words.up_hide} }
            }
        }
    }
}
