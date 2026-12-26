/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:19.485343
+ Revised: 	2026/12/26 21:10:22.247685
*/

//! What screens ask the state for more than once.

use crate::{App, Says, Typed};
use dioxus::prelude::*;
use trebris_figures::Values;
use trebris_i18n::{Lang, Marks, Texts, parse_amount};
use trebris_ledger::{Account, AssetId, AssetKind, Book, Broken, CategoryId, Change, Decimal, Place};
use trebris_records::reversed;

/// The largest figure anybody can type.
const MOST: i64 = 1_000_000_000_000;

impl App {
    /// The language.
    #[must_use]
    pub fn lang(&self) -> Lang {
        let chosen = self.prefs().read().lang;
        chosen.unwrap_or_else(|| Lang::of_system(&self.shelf.locale.read()))
    }

    /// The marks of a number.
    #[must_use]
    pub fn marks(&self) -> Marks {
        let chosen = self.prefs().read().marks;
        chosen.unwrap_or_else(|| Marks::of_system(&self.shelf.locale.read()))
    }

    /// The texts.
    #[must_use]
    pub fn texts(&self) -> &'static Texts {
        self.lang().texts()
    }

    /// The currency everything is told in.
    #[must_use]
    pub fn currency(&self) -> AssetId {
        let chosen = AssetId::new(self.prefs().read().currency.clone());
        let book = self.book();
        let book = book.read();
        if book.assets().contains_key(&chosen) {
            return chosen;
        }
        let mut currencies = book.assets().values().filter(|asset| asset.kind == AssetKind::Currency);
        currencies.next().map_or(chosen, |asset| asset.id.clone())
    }

    /// The person's way of writing figures.
    #[must_use]
    pub fn says(&self) -> Says {
        let book = self.book();
        Says::new(self.lang(), self.marks(), book.read().assets().get(&self.currency()))
    }

    /// The prices of `book`, told in the main currency.
    #[must_use]
    pub fn values<'a>(&self, book: &'a Book) -> Values<'a> {
        Values::new(book, self.currency())
    }

    /// The accounts for money that are in use, in the order they were made.
    #[must_use]
    pub fn money_accounts(&self) -> Vec<Account> {
        let book = self.book();
        let book = book.read();
        let open = book
            .accounts()
            .values()
            .filter(|account| crate::parts::is_open_money(account));
        open.cloned().collect()
    }

    /// A category's icon, the name of the one on top, and its own name when it is under that one.
    #[must_use]
    pub fn category(&self, id: &CategoryId) -> (String, String, String) {
        let book = self.book();
        let book = book.read();
        let Some(category) = book.categories().get(id) else {
            return ("bag".into(), self.texts().other.into(), String::new());
        };
        let top = match &category.place {
            Place::Top(_) => return (category.icon.clone(), category.name.clone(), String::new()),
            Place::Under(top) => book.categories().get(top),
        };
        let (icon, name) = top.map(|top| (top.icon.clone(), top.name.clone())).unwrap_or_default();
        (icon, name, category.name.clone())
    }

    /// Changes the ledger and answers with the change that takes it back.
    ///
    /// # Errors
    /// Why it was refused, as a person would say it.
    pub fn try_change(&self, change: Change) -> Result<Change, String> {
        let back = reversed(&self.book().peek(), &change);
        self.change(change).map_err(|broken| self.why(&broken))?;
        Ok(back)
    }

    /// The amount somebody typed, when it is above zero.
    ///
    /// # Errors
    /// What to say when it isn't.
    pub fn amount(&self, typed: Typed) -> Result<Decimal, String> {
        let amount = parse_amount(&typed.peek(), self.marks()).filter(|amount| *amount > Decimal::ZERO);
        let amount = amount.ok_or(self.texts().need_amount)?;
        self.is_sensible(amount)
    }

    /// The figure somebody typed: nothing for an empty field.
    ///
    /// # Errors
    /// What to say when it is no figure.
    pub fn figure(&self, typed: Typed) -> Result<Option<Decimal>, String> {
        let text = typed.peek();
        if text.trim().is_empty() {
            return Ok(None);
        }
        let figure = parse_amount(&text, self.marks()).ok_or(self.texts().need_amount)?;
        self.is_sensible(figure).map(Some)
    }

    /// The ledger refuses more too, but only after the screens have multiplied it.
    fn is_sensible(&self, figure: Decimal) -> Result<Decimal, String> {
        let is_too_much = figure.abs() > Decimal::from(MOST);
        (!is_too_much)
            .then_some(figure)
            .ok_or_else(|| self.texts().need_smaller.into())
    }

    /// Why the ledger refused a change, as a person would say it.
    #[must_use]
    pub fn why(&self, broken: &[Broken]) -> String {
        let t = self.texts();
        let why = match broken.first() {
            Some(Broken::NoName) => t.need_name,
            Some(Broken::NameTaken(_)) => t.need_other_name,
            Some(Broken::Missing(_)) => t.still_used,
            Some(Broken::ZeroAmount | Broken::NoPostings | Broken::PriceNotPositive) => t.need_amount,
            Some(Broken::MoreThanThereWas(_)) => t.need_less,
            Some(Broken::Senseless("ends_on") | Broken::EndsBeforeItBegins) => t.need_end,
            Some(Broken::TooManyDecimals(_)) => t.need_fewer_decimals,
            _ => t.refused,
        };
        why.into()
    }
}
