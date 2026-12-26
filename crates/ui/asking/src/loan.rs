/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:16.796978
+ Revised: 	2026/12/26 21:10:19.522319
*/

//! Loans: writing one down, and paying it.

use dioxus::prelude::*;
use trebris_clock::new_id;
use trebris_ledger::{AccountId, AssetId, Date, Decimal, EventId};
use trebris_records::{Borrowed, LoanPayment, borrowed, next_payment, paid_loan};
use trebris_ui_shared::{AccountPick, Actions, App, DateField, Dialog, Failed, Field, Nav, use_typed};

/// A loan people take for a home; only where the calendar opens.
const USUAL_YEARS: i16 = 25;

/// The loan that pays for a thing, as it stands today.
#[component]
pub(crate) fn LoanDialog(asset: AssetId) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let (owed, rate, day) = (use_typed(String::new), use_typed(String::new), use_typed(|| "1".into()));
    let name = use_typed(|| t.loan.into());
    let far = use_hook(|| {
        let today = app.today();
        Date::new(today.year() + USUAL_YEARS, today.month(), 1).unwrap_or(today)
    });
    let mut ends = use_signal(|| far);
    let mut why = use_signal(String::new);
    let make = move || {
        let form = Borrowed {
            ids: (AccountId::new(new_id()), EventId::new(new_id())),
            name: name.peek(),
            pays_for: asset.clone(),
            owed: (app.amount(owed)?, app.currency()),
            yearly_rate: app.figure(rate)?.unwrap_or_default(),
            ends_on: ends(),
            payment_day: day.peek().trim().parse().map_err(|_| t.need_date.to_owned())?,
        };
        app.try_change(borrowed(form, app.today()))
    };
    let save = move |()| match make() {
        Ok(back) => {
            nav.say_undo(t.saved, Some(back));
            nav.answered();
        }
        Err(said) => why.set(said),
    };
    rsx! {
        Dialog { title: t.add_loan, on_save: save,
            div { class: "fields",
                Field { label: t.name, typed: name }
                Field { label: t.owed_now, typed: owed, is_figure: true, starts: true }
                Field { label: t.yearly_rate, typed: rate, placeholder: "0", is_figure: true }
                DateField { label: t.ends, value: ends(), on_choose: move |day| ends.set(day) }
                Field { label: t.payment_day, typed: day, is_figure: true }
            }
            Failed { why: why() }
            Actions { save: t.save }
        }
    }
}

/// A payment of a loan, filled in with what the loan asks for next.
#[component]
pub(crate) fn PayLoan(account: AccountId) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let next = use_hook(|| next_payment(&app.book().peek(), &account, &app.currency(), app.today()));
    let decimals = app.says().decimals;
    let figure = |amount: Option<Decimal>| amount.map(|amount| app.marks().exact(amount, 8)).unwrap_or_default();
    // the currency may have fewer decimals than the sums
    let next = next.map(|next| (next.interest.round_dp(decimals), next.paid_off.round_dp(decimals)));
    let total = use_typed(|| figure(next.map(|(interest, paid_off)| interest + paid_off)));
    let interest = use_typed(|| figure(next.map(|(interest, _)| interest)));
    let mut from = use_signal(|| app.money_accounts().first().map(|account| account.id.clone()));
    let mut on = use_signal(|| app.today());
    let mut why = use_signal(String::new);
    let make = move || {
        let form = LoanPayment {
            event: EventId::new(new_id()),
            on: on(),
            total: app.amount(total)?,
            interest: app.figure(interest)?.unwrap_or_default(),
            currency: app.currency(),
            from: from().ok_or(t.need_account)?,
            loan: account.clone(),
        };
        if form.interest > form.total || form.interest < Decimal::ZERO {
            return Err(t.need_less.to_owned());
        }
        let paid = paid_loan(&app.book().peek(), form, t.interest);
        app.try_change(paid)
    };
    let save = move |()| match make() {
        Ok(back) => {
            nav.say_undo(t.saved, Some(back));
            nav.answered();
        }
        Err(said) => why.set(said),
    };
    rsx! {
        Dialog { title: t.write_payment, on_save: save,
            div { class: "fields",
                div { class: "pair",
                    Field { label: t.all_paid, typed: total, is_figure: true, starts: true }
                    Field { label: t.of_it_interest, typed: interest, is_figure: true }
                }
                AccountPick { label: t.paid_from, value: from(), on_choose: move |id| from.set(Some(id)) }
                DateField { label: t.when, value: on(), on_choose: move |day| on.set(day) }
            }
            Failed { why: why() }
            Actions { save: t.save }
        }
    }
}
