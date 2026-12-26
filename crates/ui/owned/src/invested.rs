/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:19.122560
+ Revised: 	2026/12/26 21:10:22.000511
*/

//! What investments were worth against what had been paid for them, over time.

use dioxus::prelude::*;
use trebris_figures::{Class, Values, beginning, costs, points, standings};
use trebris_ledger::{AssetId, Date, Decimal};
use trebris_ui_charts::{Chart, Line, Lines, Size, lines};
use trebris_ui_shared::{App, Legend, Panel, to_decimal, to_float};

#[component]
pub(crate) fn Invested() -> Element {
    let app = App::get();
    let t = app.texts();
    rsx! {
        Panel { span: 8, title: t.invest_title, sub: t.invest_why,
            Chart { height: 230.0, label: t.invest_title, draw: move |size| draw(&app, size) }
            Legend { inks: vec![("var(--mine)", t.worth), ("var(--out)", t.paid_in)] }
        }
    }
}

fn draw(app: &App, size: Size) -> String {
    let (t, says, today, book) = (app.texts(), app.says(), app.today(), app.book());
    let book = book.read();
    let values = app.values(&book);
    let days = points(beginning(&book).unwrap_or(today), today);
    let worth = |standing: &trebris_figures::Standing| -> Decimal {
        let classes = standing.classes.iter().filter(|(class, _)| class.is_investment());
        classes.map(|(_, worth)| *worth).sum()
    };
    let both = [
        Line {
            name: t.worth.into(),
            values: standings(&values, &days)
                .iter()
                .map(|standing| to_float(worth(standing)))
                .collect(),
            ink: "var(--mine)",
            shaded: true,
        },
        Line {
            name: t.paid_in.into(),
            values: days.iter().map(|day| to_float(paid(&values, *day))).collect(),
            ink: "var(--out)",
            shaded: false,
        },
    ];
    let labels = says.times(&days, today);
    lines(
        size,
        &Lines {
            from_zero: true,
            ..Lines::new(
                &both,
                &labels,
                (&|value| says.short(value), &|value| says.whole(to_decimal(value))),
            )
        },
    )
}

/// What had been paid by `day` for the investments held then.
fn paid(values: &Values, day: Date) -> Decimal {
    let assets = values.book().assets();
    let is_investment = |asset: &AssetId| {
        assets
            .get(asset)
            .is_some_and(|asset| Class::of(&asset.kind).is_investment())
    };
    let costs = costs(values, day).into_iter().filter(|(asset, _)| is_investment(asset));
    costs.map(|(_, cost)| cost.paid).sum()
}
