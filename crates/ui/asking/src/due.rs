/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:16.489392
+ Revised: 	2026/12/26 21:10:19.351181
*/

//! Something due: it happened, or it won't any more.

use dioxus::prelude::*;
use trebris_clock::new_id;
use trebris_figures::Due;
use trebris_ledger::{Change, EventId, Recurring};
use trebris_records::{again, stopped};
use trebris_ui_shared::{Actions, App, DateField, Dialog, Failed, Field, Nav, use_typed};

#[component]
pub(crate) fn DueDialog(due: Due) -> Element {
    let app = App::get();
    let row = use_hook(|| app.book().peek().recurring().get(&due.recurring).cloned());
    match row {
        Some(row) => rsx! { Known { due, row } },
        None => VNode::empty(),
    }
}

#[component]
fn Known(due: Due, row: Recurring) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let amount = use_typed(|| app.marks().exact(due.amount.abs(), 8));
    let mut on = use_signal(|| due.on.min(app.today()));
    let mut why = use_signal(String::new);
    let mut done = move |saved: Result<Change, String>| match saved {
        Ok(back) => {
            nav.say_undo(t.saved, Some(back));
            nav.answered();
        }
        Err(said) => why.set(said),
    };
    let (name, happened) = (row.name, due.clone());
    let save = move |()| {
        let saved = app.amount(amount).and_then(|amount| {
            let amount = if happened.amount.is_sign_negative() {
                -amount
            } else {
                amount
            };
            let due = Due {
                amount,
                ..happened.clone()
            };
            let change = again(&app.book().peek(), &due, &EventId::new(new_id()), on());
            app.try_change(change.ok_or(t.refused)?)
        });
        done(saved);
    };
    let stop = move |_| {
        let change = stopped(&app.book().peek(), &due).ok_or_else(|| t.refused.to_owned());
        done(change.and_then(|change| app.try_change(change)));
    };
    rsx! {
        Dialog { title: name, on_save: save,
            div { class: "fields",
                Field { label: t.amount, typed: amount, is_figure: true, starts: true }
                DateField { label: t.when, value: on(), on_choose: move |day| on.set(day) }
            }
            Failed { why: why() }
            Actions { save: t.mark_done,
                button { r#type: "button", class: "link danger", onclick: stop, {t.stop_repeating} }
            }
        }
    }
}
