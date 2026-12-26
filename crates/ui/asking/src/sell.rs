/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:17.145502
+ Revised: 	2026/12/26 21:10:19.723914
*/

//! Selling a thing, or part of it.

use dioxus::prelude::*;
use trebris_clock::new_id;
use trebris_figures::held;
use trebris_ledger::{AssetId, Change, EventId};
use trebris_records::{Sold, sold};
use trebris_ui_shared::{AccountPick, Actions, App, DateField, Dialog, Failed, Field, Nav, use_typed};

#[component]
pub(crate) fn SellDialog(asset: AssetId) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let there_is = use_hook(|| held(&app.book().peek(), &asset, app.today()));
    let count = use_typed(|| app.marks().exact(there_is, 18));
    let got = use_typed(String::new);
    let mut into = use_signal(|| app.money_accounts().first().map(|account| account.id.clone()));
    let mut on = use_signal(|| app.today());
    let mut why = use_signal(String::new);
    let make = move || {
        let form = Sold {
            event: EventId::new(new_id()),
            on: on(),
            asset: asset.clone(),
            amount: app.amount(count)?,
            got: (app.amount(got)?, app.currency()),
            into: into().ok_or(t.need_account)?,
        };
        let sale = sold(&app.book().peek(), form).ok_or(t.need_less)?;
        app.try_change(Change::put(sale))
    };
    let save = move |()| match make() {
        Ok(back) => {
            nav.say_undo(t.saved, Some(back));
            nav.answered();
        }
        Err(said) => why.set(said),
    };
    rsx! {
        Dialog { title: t.sell, on_save: save,
            div { class: "fields",
                div { class: "pair",
                    Field { label: t.how_many, typed: count, is_figure: true }
                    Field { label: t.sold_for, typed: got, is_figure: true, starts: true }
                }
                AccountPick { label: t.into, value: into(), on_choose: move |id| into.set(Some(id)) }
                DateField { label: t.when, value: on(), on_choose: move |day| on.set(day) }
            }
            Failed { why: why() }
            Actions { save: t.sell }
        }
    }
}
