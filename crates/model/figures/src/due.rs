/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:35:42.446144
+ Revised: 	2026/12/26 19:35:42.446144
*/

//! Repeating money: what is due soon and what should have come and didn't.

use crate::Month;
use trebris_ledger::{Book, Date, Decimal, Period, Recurring, RecurringId};

/// Repeating money on one day it is due.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Due {
    /// What repeats.
    pub recurring: RecurringId,
    /// The day.
    pub on: Date,
    /// How much, below zero for what is paid.
    pub amount: Decimal,
}

/// Something that repeats more often than this in the time asked for is cut there.
const MOST_DUES: i32 = 5_000;

/// Everything due up to `until` that nothing fulfilled yet, in order. What is before today is late.
#[must_use]
pub fn coming(book: &Book, until: Date) -> Vec<Due> {
    let mut dues: Vec<_> = book
        .recurring()
        .values()
        .flat_map(|row| open(book, row, until))
        .collect();
    dues.sort_by(|a, b| (a.on, &a.recurring).cmp(&(b.on, &b.recurring)));
    dues
}

fn open(book: &Book, row: &Recurring, until: Date) -> Vec<Due> {
    let last = row.ends_on.map_or(until, |end| end.min(until));
    let days = (0..MOST_DUES)
        .map_while(|turn| nth(row, turn))
        .take_while(|on| *on <= last);
    let unfulfilled = days.filter(|on| !book.done().contains_key(&(row.id.clone(), *on)));
    unfulfilled
        .filter_map(|on| {
            let amount = row
                .amounts
                .range(..=on)
                .next_back()
                .or_else(|| row.amounts.first_key_value())?;
            Some(Due {
                recurring: row.id.clone(),
                on,
                amount: *amount.1,
            })
        })
        .collect()
}

/// The day of the `turn`th time, from 0. What is due on the 31st is due on the last day of a shorter month.
fn nth(row: &Recurring, turn: i32) -> Option<Date> {
    let count = turn.checked_mul(i32::from(row.every))?;
    let first = row.first_due_on;
    let in_month = |months: i32| {
        let month = Month::of(first).plus(months);
        Date::new(month.year, month.month, first.day().min(month.last().day())).ok()
    };
    match row.period {
        Period::Week => first
            .checked_add(jiff::Span::new().try_days(count.checked_mul(7)?).ok()?)
            .ok(),
        Period::Month => in_month(count),
        Period::Year => in_month(count.checked_mul(12)?),
    }
}
