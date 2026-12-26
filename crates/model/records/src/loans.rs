/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:53:55.206742
+ Revised: 	2026/12/26 21:10:17.712122
*/

//! Loans: writing one down and paying it.

use crate::accounts::{account, balance_of, event, opened};
use trebris_figures::{Payment, future};
use trebris_ledger::{
    AccountId, AccountKind, AssetId, Book, Category, CategoryId, Change, Date, Decimal, Event, EventId, EventKind,
    FlowKind, Loan, Place, Posting, Repayment,
};

/// The category of what loans cost. It has one id on every device, so the graphs can tell interest from the rest.
pub const INTEREST: &str = "interest";

/// A loan as it was filled in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Borrowed {
    /// The loan's account and its opening.
    pub ids: (AccountId, EventId),
    /// What it is called.
    pub name: String,
    /// What it paid for.
    pub pays_for: AssetId,
    /// What is owed now.
    pub owed: (Decimal, AssetId),
    /// Interest in percent a year.
    pub yearly_rate: Decimal,
    /// The last payment.
    pub ends_on: Date,
    /// The day of the month it is paid.
    pub payment_day: i8,
}

/// Writes down a loan as it stands on `today`.
#[must_use]
pub fn borrowed(form: Borrowed, today: Date) -> Change {
    let (id, opening) = form.ids;
    let mut loan = account(id.as_str(), AccountKind::Loan, &form.name);
    loan.loan = Some(Loan {
        repayment: Repayment::Level,
        starts_on: today,
        ends_on: form.ends_on,
        payment_day: form.payment_day,
        rates: [(today, form.yearly_rate)].into(),
        pays_for: [form.pays_for].into(),
    });
    let (owed, currency) = form.owed;
    Change::put(loan).and(opened(opening.as_str(), today, (id, currency, -owed)))
}

/// What the loan asks for next, if anything is still owed.
#[must_use]
pub fn next_payment(book: &Book, account: &AccountId, currency: &AssetId, today: Date) -> Option<Payment> {
    let loan = book.accounts().get(account)?.loan.as_ref()?;
    let owed = -balance_of(book, account, currency, today);
    future(loan, owed, today, Decimal::ZERO).first().copied()
}

/// A payment of a loan as it was filled in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoanPayment {
    /// The event.
    pub event: EventId,
    /// The day.
    pub on: Date,
    /// All that was paid.
    pub total: Decimal,
    /// The part of it that is interest.
    pub interest: Decimal,
    /// Of what.
    pub currency: AssetId,
    /// From which account.
    pub from: AccountId,
    /// The loan.
    pub loan: AccountId,
}

/// The payment: what pays off the loan moves to it, and the interest is spent. `name` is for the interest's category,
/// which is made the first time.
#[must_use]
pub fn paid_loan(book: &Book, form: LoanPayment, name: &str) -> Change {
    let (interest, is_new) = interest_of(book, name);
    // what the interest is a cost of
    let about = book
        .accounts()
        .get(&form.loan)
        .and_then(|loan| loan.loan.as_ref()?.pays_for.first().cloned());
    let paid_off = form.total - form.interest;
    let moves = [(&form.from, -paid_off), (&form.loan, paid_off)];
    let moves = moves.map(|(account, amount)| Posting::moved(account.clone(), form.currency.clone(), amount));
    let cost = Posting {
        about,
        ..Posting::moved(form.from.clone(), form.currency, -form.interest).sorted(interest.clone())
    };
    let postings = moves
        .into_iter()
        .chain([cost])
        .filter(|posting| !posting.amount.is_zero());
    let paid = Event {
        postings: postings.collect(),
        ..event(form.event.as_str(), EventKind::Happened, form.on)
    };
    let change = Change::put(paid);
    if form.interest.is_zero() || !is_new {
        return change;
    }
    change.and(Category {
        id: interest,
        name: name.to_owned(),
        icon: "pct".to_owned(),
        place: Place::Top(FlowKind::Spending),
    })
}

/// The category for interest, and whether it has to be made: the app's own, or one the person made with that name.
fn interest_of(book: &Book, name: &str) -> (CategoryId, bool) {
    let own = CategoryId::new(INTEREST);
    if book.categories().contains_key(&own) {
        return (own, false);
    }
    let top = Place::Top(FlowKind::Spending);
    let is_same = |row: &&Category| row.place == top && row.name.trim().to_lowercase() == name.to_lowercase();
    let same = book.categories().values().find(is_same);
    same.map_or((own, true), |row| (row.id.clone(), false))
}
