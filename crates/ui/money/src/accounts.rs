/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:18.028685
+ Revised: 	2026/12/26 21:10:20.815193
*/

//! The accounts, each with what is in it.

use dioxus::prelude::*;
use trebris_ledger::AccountKind;
use trebris_records::balance_of;
use trebris_ui_shared::{Adding, App, Ask, Filter, Icon, MoneyPart, Nav, Screen, Sheet, icon_of};

/// What a kind of account is called.
pub(crate) fn kind_name(app: &App, kind: AccountKind) -> &'static str {
    let t = app.texts();
    match kind {
        AccountKind::Bank => t.current_account,
        AccountKind::Savings => t.savings,
        AccountKind::Cash => t.wallet,
        AccountKind::Broker => t.broker,
        AccountKind::Wallet => t.crypto_wallet,
        AccountKind::Things => t.things,
        AccountKind::CreditCard => t.credit_card,
        AccountKind::Loan => t.loan,
    }
}

/// The accounts as cards. A press shows an account's movements.
#[component]
pub(crate) fn Accounts() -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let (t, says, book) = (app.texts(), app.says(), app.book());
    let (currency, today) = (app.currency(), app.today());
    let accounts = app.money_accounts().into_iter().map(|account| {
        let balance = balance_of(&book.read(), &account.id, &currency, today);
        let kind = kind_name(&app, account.kind);
        let note = if account.name == kind {
            String::new()
        } else {
            kind.to_owned()
        };
        (account, says.cents(balance), note)
    });
    let accounts: Vec<_> = accounts.collect();
    let is_alone = accounts.len() < 2;
    rsx! {
        section { class: "accs w12",
            for (account, balance, note) in accounts {
                button {
                    key: "{account.id}",
                    r#type: "button",
                    class: "p",
                    onclick: move |_| {
                        let filter = Filter { account: Some(account.id.clone()), ..Filter::default() };
                        nav.go(Screen::Money(MoneyPart::History(filter)));
                    },
                    span { class: "n",
                        span { class: "ic", Icon { name: icon_of(account.kind) } }
                        span { b { {account.name.clone()} } span { class: "mut sm", {note} } }
                    }
                    span { class: "num", {balance} }
                }
            }
            div { class: "p new",
                if !is_alone {
                    button { r#type: "button", onclick: move |_| nav.open(Sheet::Add(Adding::Moved)), Icon { name: "swap" } {t.move_money} }
                }
                button { r#type: "button", onclick: move |_| nav.ask(Ask::NewAccount), Icon { name: "plus" } {t.new_account} }
            }
        }
    }
}
