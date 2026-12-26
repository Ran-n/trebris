/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:54:03.406591
+ Revised: 	2026/12/26 21:10:18.123096
*/

//! Every form, through the ledger's rules and back.

mod home;
mod month;

use trebris_ledger::{AccountId, AccountKind, AssetId, Book, CategoryId, Change, Date, Decimal};
use trebris_records::{account, currency, opened, starters};

/// A ledger with a bank with 1000 €, a wallet with 50 € and the first categories, all of 1 December 2026.
struct Desk {
    book: Book,
    clock: i64,
}

impl Desk {
    fn new() -> Self {
        let mut desk = Self {
            book: Book::default(),
            clock: 0,
        };
        let mut number = 0;
        let categories = starters(trebris_i18n::Lang::En, || {
            number += 1;
            format!("c{number}")
        });
        let begin = Change::put(currency("EUR"))
            .and(account("bank", AccountKind::Bank, "Bank"))
            .and(account("wallet", AccountKind::Cash, "Wallet"))
            .and(opened("o1", date("2026-12-01"), (bank(), eur(), dec("1000"))))
            .and(opened("o2", date("2026-12-01"), (wallet(), eur(), dec("50"))));
        desk.put(categories.into_iter().fold(begin, Change::and));
        desk
    }

    #[track_caller]
    fn put(&mut self, change: Change) {
        self.clock += 1;
        self.book
            .accept(change, self.clock, "test")
            .expect("a change the rules allow");
    }

    fn category(&self, name: &str) -> CategoryId {
        let found = self.book.categories().values().find(|category| category.name == name);
        found.expect("a category").id.clone()
    }
}

fn dec(text: &str) -> Decimal {
    text.parse().expect("a number")
}

fn date(text: &str) -> Date {
    text.parse().expect("a date")
}

fn eur() -> AssetId {
    AssetId::new("EUR")
}

fn bank() -> AccountId {
    AccountId::new("bank")
}

fn wallet() -> AccountId {
    AccountId::new("wallet")
}
