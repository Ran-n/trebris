/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:53:58.958908
+ Revised: 	2026/12/26 21:10:17.859966
*/

//! Money that repeats: rent, a salary, a subscription.

use trebris_figures::{Due, coming};
use trebris_ledger::{Book, Change, Date, Done, Event, EventId, Key, Period, Posting, Recurring, RecurringId};

/// Makes an event the first of many: every `period` from its day on.
#[must_use]
pub fn repeating(id: &str, event: &Event, name: &str, period: Period) -> Option<Change> {
    let posting = event.postings.first()?;
    let recurring = Recurring {
        id: RecurringId::new(id),
        name: name.trim().to_owned(),
        account: posting.account.clone(),
        asset: posting.asset.clone(),
        category: posting.category.clone()?,
        party: event.party.clone(),
        about: posting.about.clone(),
        every: 1,
        period,
        first_due_on: event.on,
        ends_on: None,
        amounts: [(event.on, posting.amount)].into(),
    };
    let done = fulfilled(&recurring.id, event.on, &event.id);
    Some(Change::put(recurring).and(done))
}

/// Ends what is due on `on`, from that day: an earlier day still due stays. With none left it goes whole, and what it
/// already brought stays as plain events.
#[must_use]
pub fn stopped(book: &Book, due: &Due) -> Option<Change> {
    let row = book.recurring().get(&due.recurring)?;
    let before = due.on.yesterday().ok()?;
    let is_due_before = coming(book, before).iter().any(|other| other.recurring == row.id);
    if is_due_before {
        return Some(Change::put(Recurring {
            ends_on: Some(before),
            ..row.clone()
        }));
    }
    let done = book.done().values().filter(|done| done.recurring == row.id);
    let done = done.map(|done| Key::Done(done.recurring.clone(), done.due_on));
    Some(done.fold(Change::drop(Key::Recurring(row.id.clone())), Change::without))
}

/// Says that `event` was what was due on `due_on`.
#[must_use]
pub fn fulfilled(recurring: &RecurringId, due_on: Date, event: &EventId) -> Done {
    Done {
        recurring: recurring.clone(),
        due_on,
        event: event.clone(),
    }
}

/// The event for something due, happening on `on`: what the person confirms when it has been paid.
#[must_use]
pub fn again(book: &Book, due: &Due, event: &EventId, on: Date) -> Option<Change> {
    let row = book.recurring().get(&due.recurring)?;
    let posting = Posting::moved(row.account.clone(), row.asset.clone(), due.amount).sorted(row.category.clone());
    let happened = Event {
        title: row.name.clone(),
        party: row.party.clone(),
        postings: vec![Posting {
            about: row.about.clone(),
            ..posting
        }],
        ..crate::accounts::event(event.as_str(), trebris_ledger::EventKind::Happened, on)
    };
    Some(Change::put(happened).and(fulfilled(&due.recurring, due.on, event)))
}
