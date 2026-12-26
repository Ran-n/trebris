/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:15.366210
+ Revised: 	2026/12/26 21:10:18.570163
*/

//! The sheet that adds money and things, and changes what is there. It lies over any screen.

mod detail;
mod form;
mod money;
mod save;
mod thing;

use detail::Detail;
use dioxus::prelude::*;
use form::{Form, use_form};
use money::{MovedFields, PaidFields};
use thing::Bought;
use trebris_ledger::EventId;
use trebris_records::{Sort, read};
use trebris_ui_shared::{Adding, App, Icon, Nav, Sheet};

/// The sheet, for whatever it was opened with.
#[component]
pub fn AddingSheet(sheet: Sheet) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let title = if matches!(sheet, Sheet::Add(_)) {
        t.add
    } else {
        t.change_movement
    };
    let mut open = nav.sheet;
    rsx! {
        div { class: "over", "data-over": true,
            div { role: "dialog", aria_modal: true, aria_label: title,
                div { class: "dh",
                    h2 { {title} }
                    button { r#type: "button", "data-close": true, "data-back": true, aria_label: t.close, onclick: move |_| open.set(None), Icon { name: "close" } }
                }
                match sheet {
                    Sheet::Add(kind) => rsx! { Add { kind } },
                    Sheet::Change(event) => rsx! { Change { key: "{event}", event } },
                }
            }
        }
    }
}

#[component]
fn Add(kind: Adding) -> Element {
    let app = App::get();
    let t = app.texts();
    let mut kind = use_signal(|| kind);
    let kinds = [
        (Adding::Spent, t.tab_spent),
        (Adding::Received, t.tab_received),
        (Adding::Moved, t.tab_moved),
        (Adding::Bought, t.tab_bought),
    ];
    let form = use_form(None, kind());
    rsx! {
        div { class: "tabs", role: "tablist",
            for (choice, name) in kinds {
                button {
                    key: "{name}",
                    r#type: "button",
                    role: "tab",
                    aria_selected: kind() == choice,
                    class: if kind() == choice { "on" },
                    onclick: move |_| {
                        form.turn(&app, choice);
                        kind.set(choice);
                    },
                    {name}
                }
            }
        }
        if kind() == Adding::Bought {
            Bought {}
        } else {
            Money { kind: kind(), form }
        }
    }
}

#[component]
fn Change(event: EventId) -> Element {
    let app = App::get();
    let book = app.book();
    let found = use_hook(|| {
        let book = book.peek();
        read(&app.values(&book), book.events().get(&event)?)
    });
    let kind = found.as_ref().and_then(|movement| match movement.sort {
        Sort::Spent(_) => Some(Adding::Spent),
        Sort::Received(_) => Some(Adding::Received),
        Sort::Moved(_) => Some(Adding::Moved),
        _ => None,
    });
    let form = use_form(found.as_ref(), Adding::Spent);
    match (found, kind) {
        (Some(_), Some(kind)) => rsx! { Money { kind, form } },
        (Some(movement), None) => rsx! { Detail { movement } },
        (None, _) => VNode::empty(),
    }
}

/// The fields of a payment, an income or a move, and the buttons under them.
#[component]
fn Money(kind: Adding, form: Form) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let is_new = form.event.read().is_none();
    let once = move || save::save(&app, nav, form, kind);
    let done = move || {
        if once() {
            let mut open = nav.sheet;
            open.set(None);
        }
    };
    let more = move |_| {
        if once() {
            form.clear();
        }
    };
    let error = (form.error)();
    rsx! {
        div { class: "db", key: "{kind:?}",
            if kind == Adding::Moved {
                MovedFields { form, on_enter: move |()| done() }
            } else {
                PaidFields { form, kind, on_enter: move |()| done() }
            }
        }
        div { class: "df",
            if !error.is_empty() {
                p { class: "error", role: "alert", {error} }
            }
            div { class: "buttons",
                button { r#type: "button", class: "btn", onclick: move |_| done(), {t.save} }
                if is_new {
                    button { r#type: "button", class: "btn b2", onclick: more,
                        span { class: "dk", {t.save_another} }
                        span { class: "ph", {t.another} }
                    }
                } else {
                    button { r#type: "button", class: "btn b2 danger", onclick: move |_| save::delete(&app, nav, form), {t.delete} }
                }
            }
        }
    }
}
