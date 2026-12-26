/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:18.434529
+ Revised: 	2026/12/26 21:10:21.527746
*/

//! The accounts, and this month.

use crate::accounts::Accounts;
use crate::months::ThisMonth;
use crate::streams;
use dioxus::prelude::*;
use trebris_figures::{Class, ratio, standings};
use trebris_ledger::Decimal;
use trebris_records::newest_first;
use trebris_ui_charts::{Chart, Line, Lines, Reference, Size, lines};
use trebris_ui_shared::{
    App, Bar, Bars, Figure, Figures, Filter, MoneyPart, Movements, Nav, Panel, Screen, to_decimal, to_float,
};

const LATEST: usize = 6;

/// The first part of the money screen.
#[component]
pub(crate) fn Summary() -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let (t, says) = (app.texts(), app.says());
    let this = use_memo(move || ThisMonth::of(&app, &app.book().read()));
    let month = says.month(this.read().month);
    let mut latest = newest_first(&app.values(&app.book().read()));
    latest.truncate(LATEST);
    let title = says.fill(t.where_went, &[month]);
    rsx! {
        div { class: "g",
            Figures { figures: figures(&app, &this.read()) }
            Accounts {}
            Panel { span: 7, title: title.clone(),
                if this.read().spent.is_empty() {
                    p { class: "empty", {t.nothing_yet} }
                } else {
                    Chart { height: 376.0, label: title, draw: move |size| streams::draw(&app, &this.read(), size) }
                }
            }
            Against { this }
            Panel { span: 7, title: t.latest,
                Movements { movements: latest }
                button { r#type: "button", class: "link", onclick: move |_| nav.go(Screen::Money(MoneyPart::History(Filter::default()))), {t.see_everything} }
            }
            Kept { this }
        }
    }
}

fn figures(app: &App, this: &ThisMonth) -> Vec<Figure> {
    let (t, says) = (app.texts(), app.says());
    let month = says.month(this.month);
    let against = |now: Decimal, usual: fn(trebris_figures::MonthFlow) -> Decimal| {
        let usual = this.usual.map(usual).filter(|usual| *usual > Decimal::ZERO);
        let change = usual.and_then(|usual| ratio(now - usual, usual));
        change.map_or_else(
            || t.first_month.into(),
            |change| says.fill(t.against_usual, &[&says.change(change)]),
        )
    };
    let kept = ratio(this.sum.kept(), this.sum.income);
    let figure = |name: String, value: String, sub: String| Figure {
        name,
        value,
        sub,
        tone: "",
    };
    vec![
        your_money(app),
        figure(
            says.fill(t.came_in_month, &[month]),
            says.whole(this.sum.income),
            against(this.sum.income, |usual| usual.income),
        ),
        figure(
            says.fill(t.went_out_month, &[month]),
            says.whole(this.sum.spending),
            against(this.sum.spending, |usual| usual.spending),
        ),
        Figure {
            name: t.kept.into(),
            value: kept.map_or_else(|| "–".into(), |part| says.part(part)),
            sub: says.whole(this.sum.kept()),
            tone: if this.sum.kept() < Decimal::ZERO { "down" } else { "up" },
        },
    ]
}

fn your_money(app: &App) -> Figure {
    let (t, says, book) = (app.texts(), app.says(), app.book());
    let today = standings(&app.values(&book.read()), &[app.today()]);
    let money = today[0].classes.get(&Class::Money).copied().unwrap_or_default();
    let count = app.money_accounts().len();
    Figure {
        name: t.your_money.into(),
        value: says.cents(money),
        sub: if count == 1 {
            t.in_account.into()
        } else {
            says.fill(t.in_accounts, &[&count.to_string()])
        },
        tone: "",
    }
}

/// Each category this month, with a line where it usually is.
#[component]
fn Against(this: ReadSignal<ThisMonth>) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let (t, says, this) = (app.texts(), app.says(), this.read());
    let bar = |total: &trebris_figures::Total<trebris_ledger::CategoryId>| {
        let (icon, name, _) = app.category(&total.of);
        Bar {
            key: total.of.to_string(),
            name,
            icon: Some(icon),
            size: to_float(total.amount),
            value: says.whole(total.amount),
            part: String::new(),
            usual: this.usually.get(&total.of).map(|usual| to_float(*usual)),
        }
    };
    let bars: Vec<_> = this.spent.iter().map(bar).collect();
    let open = move |id: String| {
        nav.go(Screen::Money(MoneyPart::Categories(Some(
            trebris_ledger::CategoryId::new(id),
        ))));
    };
    rsx! {
        Panel { span: 5, title: says.title(t.month_against, &[says.month(this.month)]), sub: t.choose_category,
            if bars.is_empty() {
                p { class: "empty", {t.nothing_yet} }
            } else {
                Bars { bars, on_press: open }
                if !this.usually.is_empty() {
                    div { class: "key", span { i { class: "usual" } {t.a_usual_month} } }
                }
            }
        }
    }
}

/// How much of what came in was kept, month by month.
#[component]
fn Kept(this: ReadSignal<ThisMonth>) -> Element {
    let app = App::get();
    let (t, says) = (app.texts(), app.says());
    let year = this.read().usual.and_then(|usual| ratio(usual.kept(), usual.income));
    let sub = year.map(|part| says.fill(t.how_much_kept_why, &[&says.part(part)]));
    rsx! {
        Panel { span: 5, title: t.how_much_kept, sub: sub.unwrap_or_default(),
            if this.read().kept.len() < 2 {
                p { class: "empty", {t.too_early} }
            } else {
                Chart { height: 250.0, label: t.how_much_kept, draw: move |size| kept_line(&app, &this.read(), size) }
            }
        }
    }
}

fn kept_line(app: &App, this: &ThisMonth, size: Size) -> String {
    let says = app.says();
    let labels: Vec<_> = this.kept.iter().map(|(month, _)| says.month_year(*month)).collect();
    let line = Line {
        name: String::new(),
        values: this.kept.iter().map(|(_, part)| to_float(*part)).collect(),
        ink: "var(--mine)",
        shaded: true,
    };
    let usual = this.usual.and_then(|usual| ratio(usual.kept(), usual.income));
    let percent = |value: f64| says.marks.percent(to_decimal(value), 0);
    lines(
        size,
        &Lines {
            from_zero: true,
            reference: usual.map(|part| Reference {
                at: to_float(part),
                label: String::new(),
            }),
            ..Lines::new(&[line], &labels, (&percent, &percent))
        },
    )
}
