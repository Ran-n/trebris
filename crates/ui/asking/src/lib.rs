/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:16.690550
+ Revised: 	2026/12/26 21:10:19.449911
*/

//! The small dialogs, one for each thing that is asked over a screen.

mod account;
mod backup;
mod category;
mod due;
mod goal;
mod loan;
mod price;
mod remove;
mod restore;
mod sell;
mod tag;

use dioxus::prelude::*;
use trebris_ui_shared::Ask;

/// The dialog that asks for `ask`.
#[component]
pub fn Asking(ask: Ask) -> Element {
    match ask {
        Ask::NewCategory(place) => rsx! { category::CategoryDialog { place } },
        Ask::Category(id) => rsx! { category::CategoryDialog { id } },
        Ask::NewTag => rsx! { tag::TagDialog {} },
        Ask::Tag(id) => rsx! { tag::TagDialog { id } },
        Ask::NewAccount => rsx! { account::NewAccount {} },
        Ask::Account(id) => rsx! { account::ChangeAccount { id } },
        Ask::Price(asset) => rsx! { price::PriceDialog { asset } },
        Ask::Sell(asset) => rsx! { sell::SellDialog { asset } },
        Ask::Loan(asset) => rsx! { loan::LoanDialog { asset } },
        Ask::PayLoan(account) => rsx! { loan::PayLoan { account } },
        Ask::Delete(asset) => rsx! { remove::DeleteDialog { asset } },
        Ask::Goal(id) => rsx! { goal::GoalDialog { id } },
        Ask::Due(due) => rsx! { due::DueDialog { due } },
        Ask::Backup => rsx! { backup::BackupDialog {} },
        Ask::Restore => rsx! { restore::RestoreDialog {} },
    }
}
