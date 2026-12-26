/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:16.886356
+ Revised: 	2026/12/26 21:10:19.572059
*/

//! What a thing is worth today, and how it drifts when nobody says.

use dioxus::prelude::*;
use trebris_ledger::{AssetId, AssetKind, Change, Decimal, Estimate};
use trebris_records::price;
use trebris_ui_shared::{Actions, App, Dialog, Failed, Field, Nav, use_typed};

#[component]
pub(crate) fn PriceDialog(asset: AssetId) -> Element {
    let (app, nav, book) = (App::get(), Nav::get(), App::get().book());
    let t = app.texts();
    let kind = book.peek().assets().get(&asset).map(|asset| asset.kind.clone());
    let is_one = matches!(kind, Some(AssetKind::Property(_) | AssetKind::Vehicle(_)));
    let one = use_hook(|| app.values(&book.peek()).one(&asset, app.today()));
    let worth = use_typed(|| one.map(|one| app.marks().exact(one.round_dp(4), 4)).unwrap_or_default());
    let rate = use_hook(|| {
        let book = book.peek();
        let known = book.estimates().values().rfind(|estimate| estimate.asset == asset);
        known.map(|estimate| estimate.yearly_percent)
    });
    let drift = use_typed(|| rate.map(|rate| app.marks().exact(rate, 2)).unwrap_or_default());
    let mut why = use_signal(String::new);
    let make = move || {
        let (worth, today) = (app.amount(worth)?, app.today());
        let priced = price(&asset, today, Decimal::ONE, (worth, app.currency())).ok_or(t.need_amount)?;
        let now = app.figure(drift)?;
        let moved = (now != rate).then(|| Estimate {
            asset: asset.clone(),
            from: today,
            yearly_percent: now.unwrap_or_default(),
        });
        app.try_change(moved.into_iter().fold(Change::put(priced), Change::and))
    };
    let save = move |()| match make() {
        Ok(back) => {
            nav.say_undo(t.saved, Some(back));
            nav.answered();
        }
        Err(said) => why.set(said),
    };
    rsx! {
        Dialog { title: t.set_price, on_save: save,
            div { class: "fields",
                Field { label: if is_one { t.worth_now } else { t.price_each }, typed: worth, is_figure: true, starts: true }
                if is_one {
                    Field { label: t.drift, typed: drift, placeholder: t.optional, is_figure: true }
                    p { class: "mut sm", {t.drift_why} }
                }
            }
            Failed { why: why() }
            Actions { save: t.save }
        }
    }
}
