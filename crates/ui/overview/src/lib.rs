/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:18.733434
+ Revised: 	2026/12/26 23:27:53.916211
*/

//! Everything at once: worth, what changed it, where it is, and what comes next.

mod coming;
mod sums;

use coming::Coming;
use dioxus::prelude::*;
use sums::{Sums, columns, facts, places, twelve_months};
use trebris_figures::{beginning, points};
use trebris_ledger::Date;
use trebris_ui_charts::{Chart, Line as Trace, Lines, Look, fall, lines, pairs};
use trebris_ui_shared::{App, Bars, Buttons, Head, Legend, Logo, MoneyPart, Nav, Panel, Screen, Segments, to_float};

/// The first screen.
#[component]
pub fn Overview() -> Element {
    let app = App::get();
    let t = app.texts();
    let sums = use_memo(move || Sums::of(&app, &app.book().read()));
    rsx! {
        div { class: "dk", Head { title: t.overview } }
        div { class: "g",
            Worth { sums }
            Changed { sums }
            Places { sums }
            InAndOut {}
            Panel { span: 3, title: t.worth_knowing,
                div { class: "list",
                    for (figure, words) in facts(&app, &sums.read()) {
                        div { key: "{words}", class: "fact",
                            if !figure.is_empty() {
                                div { class: "num gold", {figure} }
                            }
                            div { {words} }
                        }
                    }
                }
            }
            Coming {}
        }
    }
}

/// The day the line of worth begins, `years` back or all the way.
fn first_day(begins: Date, today: Date, years: i16) -> Date {
    let back = Date::new(today.year() - years, today.month(), today.day().min(28));
    match back {
        Ok(back) if years > 0 => back.max(begins),
        _ => begins,
    }
}

#[component]
fn Worth(sums: ReadSignal<Sums>) -> Element {
    let app = App::get();
    let (t, says, sums) = (app.texts(), app.says(), sums.read());
    let years = app.prefs().read().years;
    let is_old = sums.begins.year() < app.today().year() - 1;
    let mut periods = vec![(1, t.one_year), (3, t.three_years), (0, t.all)];
    periods.retain(|(years, _)| *years < 3 || sums.begins.year() < app.today().year() - 3);
    // what was only written down in this time is no growth
    let base = sums.before + sums.written();
    let grew = sums.worth - base;
    let ratio = trebris_figures::ratio(grew, base).filter(|_| base > trebris_ledger::Decimal::ZERO);
    let since = if sums.is_whole_year {
        t.this_year.to_owned()
    } else {
        says.fill(t.since, &[&says.day(sums.begins)])
    };
    let grown = match ratio {
        Some(ratio) => format!("{} ({}) {since}", says.signed(grew), says.change(ratio)),
        None => format!("{} {since}", says.signed(grew)),
    };
    rsx! {
        section { class: "p navy lead w12",
            div { class: "first",
                h1 { class: "vh", tabindex: -1, {t.overview} }
                {Logo::Named.draw()}
                Buttons {}
            }
            div { class: "top",
                div {
                    div { class: "num big", {says.whole(sums.worth)} }
                    div { class: "mut", {t.worth_line} }
                    div { class: "grew v", {grown} }
                }
                if is_old {
                    Segments { label: t.period, choices: periods, value: years, on_choose: move |years| app.set_prefs(|prefs| prefs.years = years) }
                }
            }
            Chart { height: 200.0, label: t.worth_line, draw: move |size| worth_line(&app, years, size) }
        }
    }
}

fn worth_line(app: &App, years: i16, size: trebris_ui_charts::Size) -> String {
    let (book, says, today) = (app.book(), app.says(), app.today());
    let book = book.read();
    let begins = beginning(&book).unwrap_or(today);
    let days = points(first_day(begins, today, years), today);
    let standings = trebris_figures::standings(&app.values(&book), &days);
    let line = Trace {
        name: String::new(),
        values: standings.iter().map(|standing| to_float(standing.worth())).collect(),
        ink: "#CDB67C",
        shaded: true,
    };
    let labels = says.times(&days, today);
    lines(
        size,
        &Lines {
            look: Look::Navy,
            ..Lines::new(
                &[line],
                &labels,
                (&|value| says.short(value), &|value| {
                    says.whole(trebris_ui_shared::to_decimal(value))
                }),
            )
        },
    )
}

#[component]
fn Changed(sums: ReadSignal<Sums>) -> Element {
    let app = App::get();
    let t = app.texts();
    let steps = columns(&app, &sums.read());
    rsx! {
        Panel { span: 7, title: t.what_changed, class: "k-fall",
            if steps.len() > 2 {
                Chart { height: 260.0, label: t.what_changed, draw: move |size| fall(size, &steps) }
            } else {
                p { class: "empty", {t.too_early} }
            }
        }
    }
}

#[component]
fn Places(sums: ReadSignal<Sums>) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let open = move |place: String| {
        let is_money = place == "money";
        nav.go(if is_money {
            Screen::Money(MoneyPart::Summary)
        } else {
            Screen::Owned
        });
    };
    rsx! {
        Panel { span: 5, title: t.where_it_is, sub: if sums.read().owes { t.after_loans } else { "" },
            Bars { bars: places(&app, &sums.read()), ink: "var(--mine)", on_press: open }
        }
    }
}

#[component]
fn InAndOut() -> Element {
    let app = App::get();
    let (t, says) = (app.texts(), app.says());
    let months = twelve_months(&app, &app.book().read());
    let is_empty = months.iter().all(|month| month.mine == 0.0 && month.out == 0.0);
    rsx! {
        Panel { span: 6, title: t.in_and_out, sub: t.last_12, class: "k-flow",
            if is_empty {
                p { class: "empty", {t.nothing_yet} }
            } else {
                Chart { height: 190.0, label: t.in_and_out, draw: move |size| pairs(size, &months, &|value| says.short(value)) }
                Legend { inks: vec![("var(--mine)", t.came_in), ("var(--out)", t.went_out)] }
            }
        }
    }
}
