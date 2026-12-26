/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:15.993938
+ Revised: 	2026/12/26 21:10:18.998259
*/

//! The goals, and how far each is.

use dioxus::prelude::*;
use trebris_figures::reached;
use trebris_ledger::Decimal;
use trebris_ui_shared::{App, Ask, Icon, Meter, Nav, Panel, to_float};

#[component]
pub(crate) fn Goals() -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let (t, marks) = (app.texts(), app.marks());
    let goals = use_memo(move || {
        let says = app.says();
        let book = app.book();
        let book = book.read();
        let values = app.values(&book);
        let goal = |goal: &trebris_ledger::Goal| {
            (
                goal.id.clone(),
                trebris_ui_shared::goal_name(&says, &book, goal),
                reached(&values, goal, app.today()),
            )
        };
        book.goals().values().map(goal).collect::<Vec<_>>()
    });
    rsx! {
        Panel { span: 4, title: t.goals,
            div { class: "meters",
                for (id, name, part) in goals() {
                    button { key: "{id}", r#type: "button", onclick: move |_| nav.ask(Ask::Goal(Some(id.clone()))),
                        Meter { name, value: if part >= Decimal::ONE { t.goal_done.into() } else { marks.percent(part, 0) }, part: to_float(part) }
                    }
                }
            }
            button { r#type: "button", class: "link", onclick: move |_| nav.ask(Ask::Goal(None)), Icon { name: "plus" } {t.new_goal} }
        }
    }
}
