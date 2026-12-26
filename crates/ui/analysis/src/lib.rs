/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:16.149649
+ Revised: 	2026/12/26 21:10:19.100925
*/

//! Where it all goes: the forecast to a goal, the goals, and how worth changed month by month.

mod forecast;
mod goals;
mod heat;

use dioxus::prelude::*;
use forecast::ForecastPanel;
use goals::Goals;
use heat::Heat;
use trebris_figures::{Class, by_category, flows, holdings, ratio, runway, standings};
use trebris_ledger::{Date, Decimal};
use trebris_ui_shared::{App, Head, Panel};

/// The analysis screen.
#[component]
pub fn Analysis() -> Element {
    let app = App::get();
    let t = app.texts();
    let facts = use_memo(move || facts(&app));
    rsx! {
        Head { title: t.analysis }
        div { class: "g",
            ForecastPanel {}
            Goals {}
            Heat {}
            Panel { span: 5, title: t.worth_knowing,
                if facts.read().is_empty() {
                    p { class: "empty", {t.too_early} }
                }
                div { class: "list",
                    for (figure, words) in facts() {
                        div { key: "{words}", class: "fact",
                            div { class: "num gold", {figure} }
                            div { {words} }
                        }
                    }
                }
            }
        }
    }
}

/// Things worth knowing: a figure, and what it means.
fn facts(app: &App) -> Vec<(String, String)> {
    let (t, says, today, book) = (app.texts(), app.says(), app.today(), app.book());
    let book = book.read();
    let values = app.values(&book);
    let now = standings(&values, &[today]).remove(0);
    let held = holdings(&values, today);
    let sum = |wanted: &dyn Fn(Class) -> bool, of: fn(&trebris_figures::Holding) -> Decimal| -> Decimal {
        held.iter().filter(|held| wanted(held.class)).map(of).sum()
    };
    let homes = sum(&|class| class == Class::Property, |held| held.worth);
    let own = now.classes.get(&Class::Property).copied().unwrap_or_default();
    let property = ratio(own, now.worth()).filter(|part| *part > Decimal::ZERO);
    let property = property.map(|part| {
        let fall = says.whole(homes / Decimal::TEN);
        (says.part(part), says.fill(t.fact_fall, &[&fall]))
    });
    let (worth, paid) = (
        sum(&Class::is_investment, |held| held.worth),
        sum(&Class::is_investment, |held| held.cost.paid),
    );
    let gain = ratio(worth - paid, paid).map(|gain| (says.change(gain), t.fact_gain.to_owned()));
    let covered = runway(&values, today).map(|months| (says.marks.number(months, 1), t.fact_covered.to_owned()));
    let year = flows(&values, &(Date::constant(today.year(), 1, 1)..=today));
    let spent = by_category(&year);
    let all: Decimal = spent.iter().map(|total| total.amount).sum();
    let top = spent.first().and_then(|top| {
        let part = ratio(top.amount, all)?;
        Some((says.part(part), says.fill(t.fact_top, &[&app.category(&top.of).1])))
    });
    [property, gain, covered, top].into_iter().flatten().collect()
}
