/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:18.654557
+ Revised: 	2026/12/26 21:10:21.682322
*/

//! What is due soon, and what is late.

use dioxus::prelude::*;
use trebris_figures::{Due, coming};
use trebris_ledger::{AccountKind, Book, Date, Decimal};
use trebris_records::next_payment;
use trebris_ui_shared::{App, Ask, Line, Nav, Panel};

/// How far ahead it looks, and the most it shows.
const DAYS: i8 = 31;
const MOST: usize = 6;

/// Something due, and what a press on it asks.
#[derive(Clone, Debug, PartialEq)]
struct Next {
    on: Date,
    icon: String,
    name: String,
    amount: Decimal,
    ask: Ask,
}

fn next(app: &App, book: &Book) -> Vec<Next> {
    let (today, currency) = (app.today(), app.currency());
    let until = (0..DAYS).fold(today, |day, _| day.tomorrow().unwrap_or(day));
    let repeating = coming(book, until).into_iter().filter_map(|due: Due| {
        let row = book.recurring().get(&due.recurring)?;
        Some(Next {
            on: due.on,
            icon: app.category(&row.category).0,
            name: row.name.clone(),
            amount: due.amount,
            ask: Ask::Due(due),
        })
    });
    let loans = book
        .accounts()
        .values()
        .filter(|account| account.kind == AccountKind::Loan);
    let loans = loans.filter_map(|loan| {
        let payment = next_payment(book, &loan.id, &currency, today)?;
        Some(Next {
            on: payment.on,
            icon: "home".into(),
            name: loan.name.clone(),
            amount: -(payment.interest + payment.paid_off),
            ask: Ask::PayLoan(loan.id.clone()),
        })
    });
    let mut all: Vec<_> = repeating.chain(loans.filter(|next| next.on <= until)).collect();
    all.sort_by_key(|next| next.on);
    all.truncate(MOST);
    all
}

/// The panel of what comes next.
#[component]
pub(crate) fn Coming() -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let (t, says, today) = (app.texts(), app.says(), app.today());
    let next = next(&app, &app.book().read());
    let when = |on: Date| {
        let day = says.short_day(on, today);
        if on < today {
            says.fill(t.late, &[&day])
        } else {
            says.heading(on, today)
        }
    };
    rsx! {
        Panel { span: 3, title: t.coming_up,
            if next.is_empty() {
                p { class: "empty", {t.nothing_coming} }
            }
            div { class: "list",
                for item in next {
                    button {
                        key: "{item.ask:?}",
                        r#type: "button",
                        class: "row",
                        onclick: move |_| nav.ask(item.ask.clone()),
                        Line { icon: item.icon.clone(), name: item.name.clone(), sub: when(item.on), value: says.signed_cents(item.amount) }
                    }
                }
            }
        }
    }
}
