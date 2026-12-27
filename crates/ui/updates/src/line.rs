/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:43.195553
+ Revised: 	2026/12/27 02:18:05.209112
*/

//! The updates in Settings: the version running, what the last check found, and the choices.

use dioxus::prelude::*;
use trebris_i18n::fill;
use trebris_ui_shared::{App, Line, Panel};

use crate::run::{Stage, Updates};
use crate::say;

/// The updates' part of the settings.
#[component]
pub fn UpdatesPanel() -> Element {
    let updates = Updates::get();
    let words = App::get().texts();
    rsx! {
        Panel { span: 12, title: words.up_title,
            div { class: "list",
                div { class: "row",
                    Line { name: words.version, sub: said(), value: updates.version().to_string() }
                }
            }
            if updates.is_release() {
                Choices {}
            }
        }
    }
}

#[component]
fn Choices() -> Element {
    let updates = Updates::get();
    let words = App::get().texts();
    let memory = updates.memory.read().clone();
    let is_busy = *updates.stage.read() != Stage::Idle;
    let skipped = memory.skipped.map(|version| version.to_string());
    rsx! {
        label { class: "check",
            input { r#type: "checkbox", checked: memory.automatic, onchange: move |event| updates.remember(|m| m.automatic = event.checked()) }
            {words.up_automatic}
        }
        if let Some(version) = skipped {
            button { r#type: "button", class: "link", disabled: is_busy, onclick: move |_| updates.unskip(), {fill(words.up_unskip, &[&version])} }
        }
        CheckNow {}
    }
}

/// Asks the forges now, whatever was chosen, even for a version passed over when `anything` counts.
#[component]
fn CheckNow(#[props(default)] anything: bool) -> Element {
    let updates = Updates::get();
    let is_busy = *updates.stage.read() != Stage::Idle;
    let check = move |_| {
        // who asks wants to see it, even if its message was hidden
        let mut hidden = updates.hidden;
        hidden.set(None);
        let skipped = updates.memory.peek().skipped.clone().filter(|_| !anything);
        updates.check(skipped);
    };
    rsx! {
        button { r#type: "button", class: "link", disabled: is_busy, onclick: check, {App::get().texts().up_check} }
    }
}

/// For a screen that can't go on without a newer version: asks for it, and says what came of it.
#[component]
pub fn NeedsUpdate() -> Element {
    if !Updates::get().is_release() {
        return rsx! {};
    }
    rsx! {
        CheckNow { anything: true }
        p { class: "mut sm", role: "status", {said()} }
    }
}

/// How the updates stand.
fn said() -> String {
    let updates = Updates::get();
    let words = App::get().texts();
    if !updates.is_release() {
        return words.up_source.to_owned();
    }
    let memory = updates.memory.read().clone();
    let running = updates.version();
    match &*updates.stage.read() {
        Stage::Idle => {
            let checked = memory.checked_at.map(when);
            say::status(
                words,
                updates.found.read().as_ref(),
                checked.as_deref(),
                memory.waiting(&running),
            )
        }
        Stage::Checking => words.up_checking.to_owned(),
        Stage::Downloading(version, step) => say::progress(words, version, *step),
        Stage::Ready(version) => fill(words.up_waits, &[&version.to_string()]),
    }
}

/// The time of day at `at`, after its date when it wasn't today.
fn when(at: i64) -> String {
    let app = App::get();
    let (day, time) = trebris_clock::moment(at);
    if day == app.today() {
        time
    } else {
        format!("{} {time}", app.says().short_day(day, app.today()))
    }
}
