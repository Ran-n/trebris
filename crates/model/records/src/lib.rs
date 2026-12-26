/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:53:54.421110
+ Revised: 	2026/12/26 21:10:17.660817
*/

//! What a person writes down. A form that is filled in becomes a [`Change`](trebris_ledger::Change) here, and an event
//! of the ledger becomes a [`Movement`] that can be read out in one line. Ids come from outside, so the same form always
//! makes the same change.

mod accounts;
mod currencies;
mod loans;
mod money;
mod read;
mod repeats;
mod starters;
mod things;
mod undo;

pub use accounts::{account, balance_of, corrected, deleted_account, holds_money, is_unused, opened};
pub use currencies::{CURRENCIES, currency};
pub use loans::{Borrowed, INTEREST, LoanPayment, borrowed, next_payment, paid_loan};
pub use money::{Moved, Written, moved, written};
pub use read::{Movement, Sort, newest_first, read};
pub use repeats::{again, fulfilled, repeating, stopped};
pub use starters::starters;
pub use things::{
    Bought, Payment, Piece, Sold, bought, deleted_asset, metal, movements_of, piece, price, sold, thing, things_account,
};
pub use undo::{deleted_event, reversed};
