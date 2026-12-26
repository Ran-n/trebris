/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:16.288673
+ Revised: 	2026/12/26 21:10:19.202802
*/

//! An account: its name, its kind and what is in it.

use dioxus::prelude::*;
use trebris_clock::new_id;
use trebris_ledger::{Account, AccountId, AccountKind, Change, Decimal};
use trebris_records::{account, balance_of, corrected, deleted_account, is_unused, opened};
use trebris_ui_shared::{Actions, App, Dialog, Failed, Field, MoneyPart, Nav, Screen, SelectField, use_typed};

const KINDS: [(AccountKind, &str); 4] = [
    (AccountKind::Bank, "bank"),
    (AccountKind::Savings, "savings"),
    (AccountKind::Cash, "cash"),
    (AccountKind::CreditCard, "card"),
];

#[component]
fn Kind(value: AccountKind, on_choose: EventHandler<AccountKind>) -> Element {
    let t = App::get().texts();
    let names = [t.current_account, t.savings, t.wallet, t.credit_card];
    let choices = KINDS
        .iter()
        .zip(names)
        .map(|((_, key), name)| ((*key).to_owned(), name.to_owned()))
        .collect();
    let key = KINDS
        .iter()
        .find(|(kind, _)| *kind == value)
        .map_or("bank", |(_, key)| key);
    let choose = move |chosen: String| {
        let kind = KINDS
            .iter()
            .find(|(_, key)| *key == chosen)
            .map_or(AccountKind::Bank, |(kind, _)| *kind);
        on_choose.call(kind);
    };
    rsx! { SelectField { label: t.kind, choices, value: key, on_choose: choose } }
}

/// A new account with what is in it now.
#[component]
pub(crate) fn NewAccount() -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let (name, there_is) = (use_typed(String::new), use_typed(String::new));
    let mut kind = use_signal(|| AccountKind::Bank);
    let mut why = use_signal(String::new);
    let make = move || {
        let made = account(&new_id(), kind(), &name.peek());
        let held = app.figure(there_is)?.filter(|amount| !amount.is_zero());
        let opening = held.map(|amount| opened(&new_id(), app.today(), (made.id.clone(), app.currency(), amount)));
        app.try_change(opening.into_iter().fold(Change::put(made), Change::and))
    };
    let save = move |()| match make() {
        Ok(_) => nav.answered(),
        Err(said) => why.set(said),
    };
    rsx! {
        Dialog { title: t.new_account, on_save: save,
            div { class: "fields",
                Field { label: t.name, typed: name, starts: true }
                div { class: "pair",
                    Kind { value: kind(), on_choose: move |chosen| kind.set(chosen) }
                    Field { label: t.how_much_now, typed: there_is, placeholder: "0", is_figure: true }
                }
            }
            Failed { why: why() }
            Actions { save: t.create }
        }
    }
}

/// An account there is. A balance typed over is a correction, not a payment.
#[component]
pub(crate) fn ChangeAccount(id: AccountId) -> Element {
    let app = App::get();
    let kept = use_hook(|| app.book().peek().accounts().get(&id).cloned());
    match kept {
        Some(kept) => rsx! { Known { kept } },
        None => VNode::empty(),
    }
}

#[component]
fn Known(kept: Account) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let before = use_hook(|| balance_of(&app.book().peek(), &kept.id, &app.currency(), app.today()));
    let (name, note) = (use_typed(|| kept.name.clone()), use_typed(|| kept.note.clone()));
    let there_is = use_typed(|| app.marks().exact(before, 8));
    let mut kind = use_signal(|| kept.kind);
    let mut why = use_signal(String::new);
    let mut done = move |saved: Result<Change, String>, said: &'static str| match saved {
        Ok(back) => {
            nav.say_undo(said, Some(back));
            nav.answered();
        }
        Err(said) => why.set(said),
    };
    let row = kept.clone();
    let save = move |()| {
        let fresh = Account {
            name: name.peek().trim().to_owned(),
            note: note.peek(),
            kind: kind(),
            ..row.clone()
        };
        let saved = app.figure(there_is).and_then(|now| {
            let held = (row.id.clone(), app.currency(), now.unwrap_or(Decimal::ZERO));
            let right = corrected(&app.book().peek(), &new_id(), app.today(), held);
            app.try_change(right.into_iter().fold(Change::put(fresh), Change::and))
        });
        done(saved, t.saved);
    };
    rsx! {
        Dialog { title: t.account, on_save: save,
            div { class: "fields",
                Field { label: t.name, typed: name }
                div { class: "pair",
                    Kind { value: kind(), on_choose: move |chosen| kind.set(chosen) }
                    Field { label: t.how_much_now, typed: there_is, is_figure: true }
                }
                Field { label: t.note, typed: note, placeholder: t.optional }
            }
            p { class: "hint sm", {t.set_balance_why} }
            Failed { why: why() }
            Actions { save: t.save, Ending { kept, on_done: move |(saved, said)| done(saved, said) } }
        }
    }
}

/// Putting an account away, bringing it back, or deleting one nobody used.
#[component]
fn Ending(kept: Account, on_done: EventHandler<(Result<Change, String>, &'static str)>) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let is_away = kept.archived_on.is_some();
    let is_last = app.money_accounts().iter().all(|account| account.id == kept.id);
    let is_unused = !is_last && is_unused(&app.book().read(), &kept.id);
    let id = kept.id.clone();
    let turn = move |_| {
        let archived_on = (!is_away).then(|| app.today());
        let turned = Account {
            archived_on,
            ..kept.clone()
        };
        on_done.call((app.try_change(Change::put(turned)), t.saved));
    };
    let delete = move |_| {
        let gone = deleted_account(&app.book().peek(), &id);
        on_done.call((app.try_change(gone), t.deleted));
        nav.go(Screen::Money(MoneyPart::Summary));
    };
    rsx! {
        if is_unused {
            button { r#type: "button", class: "link danger", onclick: delete, {t.delete} }
        } else if is_away || !is_last {
            button { r#type: "button", class: "link", onclick: turn, {if is_away { t.bring_back } else { t.put_away }} }
        }
    }
}
