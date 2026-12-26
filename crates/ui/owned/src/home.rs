/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:19.043334
+ Revised: 	2026/12/26 21:10:21.951116
*/

//! Something a loan pays for: how much of it is one's own, and how the loan goes.

use dioxus::prelude::*;
use std::collections::BTreeMap;
use trebris_figures::{Payment, future, held, own_part, paid_so_far, points};
use trebris_ledger::{Account, AccountId, AssetId, Date, Decimal};
use trebris_records::{balance_of, movements_of};
use trebris_ui_charts::{Chart, Line as Trace, Lines, Size, Year, dial, lines, years};
use trebris_ui_shared::{App, Ask, Icon, Legend, Line, Nav, Panel, to_decimal, to_float};

/// A little more each month, to show what it would change.
const EXTRA: i64 = 100;

/// The loan of a thing, and where it stands.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Debt {
    loan: AccountId,
    ends_on: Date,
    owed: Decimal,
    worth: Decimal,
    own: Decimal,
    past: Vec<Payment>,
    ahead: Vec<Payment>,
    /// The same with [`EXTRA`] more each month.
    faster: Vec<Payment>,
}

impl Debt {
    /// The loan that pays for `asset`, while anything of it is owed.
    pub fn of(app: &App, asset: &AssetId) -> Option<Self> {
        let (book, today) = (app.book(), app.today());
        let book = book.read();
        let pays = |account: &&Account| account.loan.as_ref().is_some_and(|loan| loan.pays_for.contains(asset));
        let owed = |account: &Account| -balance_of(&book, &account.id, &app.currency(), today);
        let loans = book.accounts().values().filter(pays);
        let (account, owed) = loans
            .map(|loan| (loan, owed(loan)))
            .find(|(_, owed)| *owed > Decimal::ZERO)?;
        let terms = account.loan.as_ref()?;
        let values = app.values(&book);
        Some(Self {
            loan: account.id.clone(),
            ends_on: terms.ends_on,
            owed,
            worth: values.of(held(&book, asset, today), asset, today),
            own: own_part(&values, asset, today).unwrap_or_default(),
            past: paid_so_far(&book, &account.id),
            ahead: future(terms, owed, today, Decimal::ZERO),
            faster: future(terms, owed, today, Decimal::from(EXTRA)),
        })
    }
}

fn interest(payments: &[Payment]) -> Decimal {
    payments.iter().map(|payment| payment.interest).sum()
}

#[component]
pub(crate) fn Home(asset: AssetId, debt: Debt) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let (t, says) = (app.texts(), app.says());
    let part = says.marks.percent(debt.own, 0);
    let figures = [
        (t.worth, debt.worth),
        (t.owed, debt.owed),
        (t.yours, debt.worth - debt.owed),
    ];
    let (loan, schedule, own) = (debt.loan.clone(), debt.clone(), to_float(debt.own));
    let of = debt.loan.clone();
    let ends = says.fill(t.each_year_pays_why, &[&says.day(debt.ends_on)]);
    rsx! {
        section { class: "p navy w4",
            svg { class: "dial", width: "190", height: "190", view_box: "0 0 200 200", role: "img", "aria-label": "{part} {t.yours_dial}", dangerous_inner_html: dial(own, &part, t.yours_dial) }
            div { class: "three",
                for (name, amount) in figures {
                    div { key: "{name}", div { class: "mut sm", {name} } div { class: "num", {says.whole(amount)} } }
                }
            }
        }
        Panel { span: 8, title: t.yours_grows, sub: t.yours_grows_why,
            Chart { height: 236.0, label: t.yours_grows, draw: move |size| own_line(&app, &asset, &of, size) }
            Legend { inks: vec![("var(--mine)", t.worth), ("var(--out)", t.owed)] }
        }
        Panel { span: 7, title: t.each_year_pays, sub: ends,
            Chart { height: 210.0, label: t.each_year_pays, draw: move |size| year_bars(&app, &schedule, size) }
            Legend { inks: vec![("var(--mine)", t.pays_off), ("var(--out)", t.interest)] }
            button { r#type: "button", class: "link", onclick: move |_| nav.ask(Ask::PayLoan(loan.clone())), Icon { name: "plus" } {t.write_payment} }
        }
        Faster { debt }
    }
}

/// What paying a little more would change, and what was paid so far.
#[component]
fn Faster(debt: Debt) -> Element {
    let app = App::get();
    let (t, says) = (app.texts(), app.says());
    let months = debt.ahead.len().saturating_sub(debt.faster.len());
    let sooner = Decimal::from(months) / Decimal::from(12);
    let less = interest(&debt.ahead) - interest(&debt.faster);
    let paid_off: Decimal = debt.past.iter().map(|payment| payment.paid_off).sum();
    rsx! {
        Panel { span: 5, title: says.fill(t.if_more, &[&says.whole(Decimal::from(EXTRA))]),
            div { class: "facts2",
                div { div { class: "num gold", {says.fill(t.years_count, &[&says.marks.number(sooner, 1)])} } div { class: "mut sm", {t.sooner} } }
                div { div { class: "num gold", {says.whole(less)} } div { class: "mut sm", {t.less_interest} } }
            }
            h2 { {t.paid_so_far} }
            div { class: "list",
                div { class: "row", Line { name: t.loan_paid_off, value: says.whole(paid_off) } }
                div { class: "row", Line { name: t.interest, sub: t.cost_borrowing, value: says.whole(interest(&debt.past)) } }
            }
        }
    }
}

fn own_line(app: &App, asset: &AssetId, loan: &AccountId, size: Size) -> String {
    let (t, says, today, book) = (app.texts(), app.says(), app.today(), app.book());
    let book = book.read();
    let (values, currency) = (app.values(&book), app.currency());
    let first = movements_of(&book, asset).first().map_or(today, |event| event.on);
    let days = points(first, today);
    let at = |on: &Date| {
        let amount = held(&book, asset, *on);
        let owed = balance_of(&book, loan, &currency, *on);
        (to_float(values.of(amount, asset, *on)), to_float(-owed))
    };
    let (worth, owed): (Vec<_>, Vec<_>) = days.iter().map(at).unzip();
    let both = [
        Trace {
            name: t.worth.into(),
            values: worth,
            ink: "var(--mine)",
            shaded: false,
        },
        Trace {
            name: t.owed.into(),
            values: owed,
            ink: "var(--out)",
            shaded: false,
        },
    ];
    let labels = says.times(&days, today);
    lines(
        size,
        &Lines {
            from_zero: true,
            band: Lines::gap(&both),
            ..Lines::new(
                &both,
                &labels,
                (&|value| says.short(value), &|value| says.whole(to_decimal(value))),
            )
        },
    )
}

fn year_bars(app: &App, debt: &Debt, size: Size) -> String {
    let (t, says, this) = (app.texts(), app.says(), app.today().year());
    let mut sums: BTreeMap<i16, (Decimal, Decimal)> = BTreeMap::new();
    for payment in debt.past.iter().chain(&debt.ahead) {
        let sum = sums.entry(payment.on.year()).or_default();
        sum.0 += payment.paid_off;
        sum.1 += payment.interest;
    }
    let year = |(year, (paid_off, interest)): (i16, (Decimal, Decimal))| Year {
        year,
        paid_off: to_float(paid_off),
        interest: to_float(interest),
        is_ahead: year > this,
        rows: vec![
            format!("{} {}", t.pays_off, says.whole(paid_off)),
            format!("{} {}", t.interest, says.whole(interest)),
        ],
    };
    let all: Vec<_> = sums.into_iter().map(year).collect();
    years(size, &all, &|value| says.short(value))
}
