/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:30:06.822381
+ Revised: 	2026/12/26 23:27:54.331075
*/

//! The shell: it holds the state, shows one screen at a time, and what lies over it.

mod frame;
mod trouble;

use dioxus::prelude::*;
use frame::Frame;
use trebris_ui_adding::AddingSheet;
use trebris_ui_asking::Asking;
use trebris_ui_charts::use_tips;
use trebris_ui_shared::{App, Look, Nav, Opening, Toast, use_bars, use_heading, use_page, use_theme, use_ticker};
use trebris_ui_start::Start;
use trebris_ui_updates::{News, use_updates};
use trouble::Trouble;

/// The whole app.
#[component]
pub fn Shell() -> Element {
    let app = App::provide();
    let nav = Nav::provide();
    use_theme();
    use_page();
    use_bars();
    use_ticker();
    use_updates(app);
    use_tips();
    let mut place = use_signal(String::new);
    use_effect(move || {
        let now = frame::place(&nav.screen.read());
        if *place.peek() != now {
            place.set(now);
        }
    });
    use_heading(place);
    let is_covered = nav.sheet.read().is_some() || nav.ask.read().is_some();
    let is_new = app.book().read().accounts().is_empty();
    let hides = app.prefs().read().hides_amounts;
    rsx! {
        Look {}
        div { class: if hides { "hid" },
            div { inert: is_covered.then_some(true),
                if app.is_unsaved() {
                    div { class: "notice", role: "alert", {app.texts().not_saved} }
                }
                if app.is_cut() {
                    div { class: "notice", role: "alert",
                        {app.texts().cut_off}
                        button { r#type: "button", onclick: move |_| app.knows_of_cut(), {app.texts().close} }
                    }
                }
                match app.opening() {
                    Opening::Open if is_new => rsx! { Start {} },
                    Opening::Open => rsx! { Frame {} },
                    trouble => rsx! { Trouble { trouble } },
                }
                News {}
            }
            if let Some(sheet) = nav.sheet.read().clone() {
                div { inert: nav.ask.read().is_some().then_some(true), AddingSheet { sheet } }
            }
            if let Some(ask) = nav.ask.read().clone() {
                Asking { key: "{ask:?}", ask }
            }
        }
        if let Some(toast) = nav.toast.read().clone() {
            Said { key: "{toast.text}", toast }
        }
    }
}

/// How long a message stays: long enough to press "Undo".
const STAYS: &str = "setTimeout(() => dioxus.send(0), 6000);";

#[component]
fn Said(toast: Toast) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let mut shown = nav.toast;
    use_future(move || async move {
        let _: Result<i32, _> = document::eval(STAYS).recv().await;
        shown.set(None);
    });
    let back = toast.undo.clone();
    let undo = move |_| {
        if let Some(back) = back.clone()
            && app.try_change(back).is_ok()
        {
            shown.set(None);
        }
    };
    rsx! {
        div { class: "toast", role: "status",
            span { {toast.text.clone()} }
            if toast.undo.is_some() {
                button { r#type: "button", onclick: undo, {app.texts().undo} }
            }
        }
    }
}
