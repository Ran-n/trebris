/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:15.225995
+ Revised: 	2026/12/26 21:10:18.472437
*/

//! An event that has no form of its own: what it was, and a way to delete it.

use crate::save::delete_event;
use dioxus::prelude::*;
use trebris_records::Movement;
use trebris_ui_shared::{App, Failed, MovementLine, Nav};

#[component]
pub(crate) fn Detail(movement: Movement) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let mut why = use_signal(String::new);
    let event = movement.event.clone();
    let delete = move |_| {
        if let Err(said) = delete_event(&app, nav, &event) {
            why.set(said);
        }
    };
    rsx! {
        div { class: "db",
            div { class: "day", {app.says().day(movement.on)} }
            MovementLine { movement }
        }
        div { class: "df",
            Failed { why: why() }
            div { class: "buttons",
                button { r#type: "button", class: "btn b2 danger", onclick: delete, {t.delete} }
            }
        }
    }
}
