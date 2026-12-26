/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:18.227024
+ Revised: 	2026/12/26 21:10:20.966464
*/

//! Money: the accounts and this month, every movement, spending by category, and what each tag cost.

mod accounts;
mod categories;
mod history;
mod months;
mod streams;
mod summary;
mod tags;

use categories::Categories;
use dioxus::prelude::*;
use history::History;
use summary::Summary;
use tags::Tags;
use trebris_ui_shared::{App, Head, MoneyPart, Nav, Screen};

/// The money screen, at one of its parts.
#[component]
pub fn Money(part: MoneyPart) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let parts = [
        (MoneyPart::Summary, t.summary, matches!(part, MoneyPart::Summary)),
        (
            MoneyPart::History(trebris_ui_shared::Filter::default()),
            t.history,
            matches!(part, MoneyPart::History(_)),
        ),
        (
            MoneyPart::Categories(None),
            t.categories,
            matches!(part, MoneyPart::Categories(_)),
        ),
        (MoneyPart::Tags(None), t.tags, matches!(part, MoneyPart::Tags(_))),
    ];
    rsx! {
        Head { title: t.money }
        div { class: "sub", role: "tablist",
            for (part, name, is_on) in parts {
                button {
                    key: "{name}",
                    r#type: "button",
                    role: "tab",
                    aria_selected: is_on,
                    class: if is_on { "on" },
                    onclick: move |_| nav.go(Screen::Money(part.clone())),
                    {name}
                }
            }
        }
        match part {
            MoneyPart::Summary => rsx! { Summary {} },
            MoneyPart::History(filter) => rsx! { History { filter } },
            MoneyPart::Categories(chosen) => rsx! { Categories { chosen } },
            MoneyPart::Tags(chosen) => rsx! { Tags { chosen } },
        }
    }
}
