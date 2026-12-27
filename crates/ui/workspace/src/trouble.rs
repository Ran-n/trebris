/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:20.675400
+ Revised: 	2026/12/27 02:08:23.237520
*/

//! Before the ledger is open, and when it can't be.

use dioxus::prelude::*;
use trebris_ui_shared::{App, Ask, LanguagePick, Logo, Nav, Opening};
use trebris_ui_updates::NeedsUpdate;

#[component]
pub(crate) fn Trouble(trouble: Opening) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let (title, why) = match trouble {
        Opening::Reading | Opening::Open => {
            return rsx! { div { class: "plain", role: "status", div { {Logo::Door.draw()} } } };
        }
        Opening::InUse => (t.in_use, t.in_use_why),
        Opening::NoKey => (t.no_key, t.no_key_why),
        Opening::Newer => (t.newer, t.newer_why),
        Opening::Failed => (t.failed, t.failed_why),
    };
    rsx! {
        LanguagePick {}
        main { class: "plain",
            div {
                {Logo::Door.draw()}
                h1 { {title} }
                p { class: "mut", {why} }
                button { r#type: "button", class: "btn", onclick: move |_| app.try_again(), {t.try_again} }
                if trouble != Opening::InUse {
                    NeedsUpdate {}
                }
                if matches!(trouble, Opening::NoKey | Opening::Failed) {
                    button { r#type: "button", class: "link", onclick: move |_| nav.ask(Ask::Restore), {t.have_backup} }
                }
            }
        }
    }
}
