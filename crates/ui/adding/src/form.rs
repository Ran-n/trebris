/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:15.303696
+ Revised: 	2026/12/26 21:10:18.521754
*/

//! What is being filled in.

use dioxus::prelude::*;
use std::collections::BTreeSet;
use trebris_ledger::{AccountId, CategoryId, Date, EventId, Period, TagId};
use trebris_records::{Movement, Sort, newest_first};
use trebris_ui_shared::{Adding, App, Nav, Typed, use_typed};

/// The fields of money that is paid, comes in or moves.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Form {
    /// The event being changed; none for a new one.
    pub event: Signal<Option<EventId>>,
    pub amount: Typed,
    pub title: Typed,
    pub new_tag: Typed,
    pub on: Signal<Date>,
    pub account: Signal<Option<AccountId>>,
    pub to: Signal<Option<AccountId>>,
    pub category: Signal<Option<CategoryId>>,
    pub tags: Signal<BTreeSet<TagId>>,
    pub repeats: Signal<Option<Period>>,
    pub error: Signal<String>,
}

/// A form with `from` in it, or an empty one for `kind`, which begins with the account used last.
pub(crate) fn use_form(from: Option<&Movement>, kind: Adding) -> Form {
    let (app, nav) = (App::get(), Nav::get());
    let old = from.cloned();
    let account = use_hook(|| match &old {
        Some(old) => Some(old.account.clone()),
        None => usual_account(&app, kind),
    });
    let to = match old.as_ref().map(|old| &old.sort) {
        Some(Sort::Moved(to)) => Some(to.clone()),
        _ => second_account(&app, account.as_ref()),
    };
    let old = old.as_ref();
    let form = Form {
        event: use_signal(|| old.map(|old| old.event.clone())),
        amount: use_typed(|| {
            old.map(|old| app.marks().exact(old.amount.abs(), 8))
                .unwrap_or_default()
        }),
        title: use_typed(|| old.map(|old| old.title.clone()).unwrap_or_default()),
        new_tag: use_typed(String::new),
        on: use_signal(|| old.map_or_else(|| app.today(), |old| old.on)),
        account: use_signal(|| account),
        to: use_signal(|| to),
        category: use_signal(|| old.and_then(|old| old.category().cloned())),
        tags: use_signal(|| old.map(|old| old.tags.clone()).unwrap_or_default()),
        repeats: use_signal(|| None),
        error: use_signal(String::new),
    };
    // a category made from here is the one that was missing
    use_effect(move || {
        let (mut made, mut category) = (nav.made, form.category);
        if let Some(id) = made() {
            category.set(Some(id));
            made.set(None);
        }
    });
    form
}

/// The account of the last movement of the same kind, for most people pay from one and are paid into another; or the
/// first account there is.
fn usual_account(app: &App, kind: Adding) -> Option<AccountId> {
    let book = app.book();
    let accounts = app.money_accounts();
    let is_open = |id: &AccountId| accounts.iter().any(|account| account.id == *id);
    let is_same = |movement: &Movement| match movement.sort {
        Sort::Spent(_) => kind == Adding::Spent,
        Sort::Received(_) => kind == Adding::Received,
        Sort::Moved(_) => kind == Adding::Moved,
        _ => false,
    };
    let last = newest_first(&app.values(&book.peek()))
        .into_iter()
        .find(|movement| is_same(movement) && is_open(&movement.account));
    last.map(|movement| movement.account)
        .or_else(|| accounts.first().map(|account| account.id.clone()))
}

fn second_account(app: &App, first: Option<&AccountId>) -> Option<AccountId> {
    let accounts = app.money_accounts().into_iter().map(|account| account.id);
    accounts.into_iter().find(|id| Some(id) != first)
}

impl Form {
    /// Empties what the next one won't share: the account, the day and the tags stay.
    pub fn clear(&self) {
        self.amount.replace(String::new());
        self.title.replace(String::new());
        let (mut category, mut repeats) = (self.category, self.repeats);
        category.set(None);
        repeats.set(None);
        document::eval("document.getElementById('amount')?.focus();");
    }

    /// Goes from one kind to another: a category of one is none of the other's, and each has its usual account.
    pub fn turn(&self, app: &App, to: Adding) {
        let (mut category, mut error) = (self.category, self.error);
        category.set(None);
        error.set(String::new());
        let usual = usual_account(app, to);
        let (mut account, mut other) = (self.account, self.to);
        other.set(second_account(app, usual.as_ref()));
        account.set(usual);
    }

    pub fn fail(&self, why: impl Into<String>) {
        let mut error = self.error;
        error.set(why.into());
    }
}
