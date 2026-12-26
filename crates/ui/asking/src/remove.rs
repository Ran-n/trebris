/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:16.969889
+ Revised: 	2026/12/26 21:10:19.622715
*/

//! Deleting a thing with its history.

use dioxus::prelude::*;
use trebris_ledger::AssetId;
use trebris_records::{deleted_asset, movements_of};
use trebris_ui_shared::{Actions, App, Dialog, Failed, Nav, Screen};

#[component]
pub(crate) fn DeleteDialog(asset: AssetId) -> Element {
    let (app, nav, book) = (App::get(), Nav::get(), App::get().book());
    let (t, says) = (app.texts(), app.says());
    let mut why = use_signal(String::new);
    let words = use_hook(|| {
        let book = book.peek();
        let name = book
            .assets()
            .get(&asset)
            .map(|asset| asset.name.clone())
            .unwrap_or_default();
        let count = movements_of(&book, &asset).len();
        let count = if count == 1 {
            t.movement.into()
        } else {
            says.fill(t.movements, &[&count.to_string()])
        };
        says.fill(t.delete_sure, &[&name, &count])
    });
    let delete = move |()| {
        let change = deleted_asset(&book.peek(), &asset).ok_or_else(|| t.still_used.to_owned());
        match change.and_then(|change| app.try_change(change)) {
            Ok(back) => {
                nav.say_undo(t.deleted, Some(back));
                nav.answered();
                nav.go(Screen::Owned);
            }
            Err(said) => why.set(said),
        }
    };
    rsx! {
        Dialog { title: t.delete_thing, on_save: delete,
            p { {words} }
            Failed { why: why() }
            Actions { save: t.delete }
        }
    }
}
