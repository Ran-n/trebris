/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:20.183840
+ Revised: 	2026/12/26 21:10:22.750555
*/

//! What a form is made of.

use crate::{App, Icon, TextLine, Typed};
use dioxus::prelude::*;
use trebris_ledger::{Account, AccountId, AccountKind, Date};
use trebris_records::{balance_of, holds_money};

/// A line of text with its label inside the frame.
#[component]
pub fn Field(
    label: &'static str,
    typed: Typed,
    #[props(default)] placeholder: &'static str,
    #[props(default)] is_figure: bool,
    #[props(default)] is_code: bool,
    #[props(default)] starts: bool,
) -> Element {
    rsx! {
        label { class: "field",
            small { {label} }
            TextLine {
                typed,
                placeholder,
                verbatim: is_figure || is_code,
                maxlength: 80,
                "inputmode": if is_figure { "decimal" } else { "text" },
                "data-first": starts.then_some("true"),
            }
        }
    }
}

/// A day.
#[component]
pub fn DateField(label: &'static str, value: Date, on_choose: EventHandler<Date>) -> Element {
    rsx! {
        label { class: "field",
            small { {label} }
            input {
                r#type: "date",
                value: "{value}",
                onchange: move |event| {
                    if let Ok(date) = event.value().parse() {
                        on_choose.call(date);
                    }
                },
            }
        }
    }
}

/// One of several, named by a key.
pub type Choice = (String, String);

/// A list that unfolds.
#[component]
pub fn SelectField(
    label: &'static str,
    choices: Vec<Choice>,
    value: String,
    on_choose: EventHandler<String>,
) -> Element {
    rsx! {
        label { class: "field",
            small { {label} }
            select { onchange: move |event| on_choose.call(event.value()),
                for (key, name) in choices {
                    option { key: "{key}", value: "{key}", selected: key == value, {name} }
                }
            }
        }
    }
}

/// Round buttons, any number of them on.
#[component]
pub fn Chips(choices: Vec<Choice>, chosen: Vec<String>, on_press: EventHandler<String>, children: Element) -> Element {
    rsx! {
        div { class: "chips",
            for (key, name) in choices {
                button {
                    key: "{key}",
                    r#type: "button",
                    class: if chosen.contains(&key) { "on" },
                    aria_pressed: chosen.contains(&key),
                    onclick: move |_| on_press.call(key.clone()),
                    {name}
                }
            }
            {children}
        }
    }
}

/// The accounts for money that aren't put away, each with what is in it.
#[component]
pub fn AccountPick(label: String, value: Option<AccountId>, on_choose: EventHandler<AccountId>) -> Element {
    let app = App::get();
    let (book, says) = (app.book(), app.says());
    let (currency, today) = (app.currency(), app.today());
    let accounts = app.money_accounts().into_iter().map(|account| {
        let balance = balance_of(&book.read(), &account.id, &currency, today);
        (account, says.cents(balance))
    });
    let accounts = accounts.collect::<Vec<_>>();
    rsx! {
        div { class: "pick", role: "radiogroup", aria_label: label,
            for (account, balance) in accounts {
                button {
                    key: "{account.id}",
                    r#type: "button",
                    role: "radio",
                    aria_checked: value.as_ref() == Some(&account.id),
                    class: if value.as_ref() == Some(&account.id) { "on" },
                    onclick: {
                        let id = account.id.clone();
                        move |_| on_choose.call(id.clone())
                    },
                    Icon { name: icon_of(account.kind) }
                    span { b { {account.name.clone()} } span { {balance} } }
                }
            }
        }
    }
}

/// The icon of a kind of account.
#[must_use]
pub fn icon_of(kind: AccountKind) -> &'static str {
    match kind {
        AccountKind::Bank | AccountKind::Loan => "bank",
        AccountKind::Savings => "pig",
        AccountKind::Cash => "money",
        AccountKind::Broker => "chart",
        AccountKind::Wallet => "coin",
        AccountKind::Things => "own",
        AccountKind::CreditCard => "card",
    }
}

/// Whether an account is for money and in use.
pub(crate) fn is_open_money(account: &Account) -> bool {
    holds_money(account.kind) && account.archived_on.is_none()
}
