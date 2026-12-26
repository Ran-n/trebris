/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:24:50.532628
+ Revised: 	2026/12/26 21:10:16.986477
*/

//! Writes the ledger the way the app does: every change goes through its rules.

use trebris_figures::Month;
use trebris_i18n::Lang;
use trebris_ledger::{AccountId, AssetId, Book, CategoryId, Change, Date, Decimal, EventId, TagId};
use trebris_records::{Moved, Written, moved, written};

pub(crate) const FIRST: Month = Month { year: 2021, month: 10 };

pub(crate) struct Writer {
    pub book: Book,
    pub lang: Lang,
    lines: Vec<String>,
    ids: u32,
}

/// A payment or an income: the day of the month, how much, for what, and from or into which account.
pub(crate) struct Paid<'a> {
    pub day: i8,
    pub amount: f64,
    pub category: &'a str,
    pub account: &'a str,
    pub title: &'a str,
    pub tag: Option<&'a str>,
}

impl Writer {
    pub fn new(lang: Lang) -> Self {
        Self {
            book: Book::default(),
            lang,
            lines: Vec::new(),
            ids: 0,
        }
    }

    /// The text of the sample's language.
    pub fn say(&self, en: &'static str, gl: &'static str) -> &'static str {
        if self.lang == Lang::Gl { gl } else { en }
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn id(&mut self) -> String {
        self.ids += 1;
        format!("s{:05}", self.ids)
    }

    /// Every month of the sample.
    pub fn months() -> Vec<Month> {
        let last = Month::of(today());
        last.back(FIRST.until(last) + 1)
    }

    pub fn put(&mut self, change: Change) {
        let at = i64::try_from(self.lines.len()).unwrap_or_default();
        let entry = self
            .book
            .accept(change, 1_633_000_000_000 + at, "sample")
            .expect("the rules allow it");
        self.lines.push(entry.to_line().expect("it can be written"));
    }

    pub fn category(&self, name: &str) -> CategoryId {
        let found = self.book.categories().values().find(|category| category.name == name);
        found.unwrap_or_else(|| panic!("a category called {name}")).id.clone()
    }

    /// Writes a payment, unless its day is still to come.
    pub fn pay(&mut self, month: Month, paid: &Paid) {
        let on = date(month, paid.day);
        if on > today() {
            return;
        }
        let form = Written {
            event: EventId::new(self.id()),
            on,
            amount: cents(paid.amount),
            currency: euro(),
            account: AccountId::new(paid.account),
            category: self.category(paid.category),
            title: paid.title.to_owned(),
            tags: paid.tag.map(TagId::new).into_iter().collect(),
        };
        self.put(Change::put(written(&self.book, form)));
    }

    /// Moves money, unless its day is still to come.
    pub fn take(&mut self, on: Date, amount: f64, (from, to): (&str, &str)) {
        if on > today() {
            return;
        }
        let form = Moved {
            event: EventId::new(self.id()),
            on,
            amount: cents(amount),
            currency: euro(),
            from: AccountId::new(from),
            to: AccountId::new(to),
        };
        self.put(Change::put(moved(&self.book, form)));
    }
}

pub(crate) fn today() -> Date {
    crate::TODAY.parse().expect("a date")
}

pub(crate) fn euro() -> AssetId {
    AssetId::new("EUR")
}

pub(crate) fn date(month: Month, day: i8) -> Date {
    Date::new(month.year, month.month, day.min(month.last().day())).expect("a day of the month")
}

pub(crate) fn cents(amount: f64) -> Decimal {
    Decimal::try_from(amount).expect("a number").round_dp(2)
}

/// A gentle wave between -1 and 1, so that no two months are alike and every run is the same.
pub(crate) fn wave(month: Month, seed: f64) -> f64 {
    let at = f64::from(FIRST.until(month));
    (at * 0.9 + seed).sin() * 0.5 + (at * 0.37 + seed * 2.1).sin() * 0.35 + (at * 2.3 + seed * 3.0).sin() * 0.15
}
