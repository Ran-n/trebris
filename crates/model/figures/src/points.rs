/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:54:05.306257
+ Revised: 	2026/12/26 21:10:17.089354
*/

//! The days a line over time is drawn from.

use crate::Month;
use trebris_ledger::{Book, Date, EventKind};

const DAILY: i32 = 62;
const WEEKLY: i32 = 400;

/// Days from `from` to `to`, both among them: every one of a couple of months, one a week of a year, and the last day of
/// each month beyond that. The first of those months is one point too: what is written down in it, thing by thing, isn't
/// growth.
#[must_use]
pub fn points(from: Date, to: Date) -> Vec<Date> {
    let span = crate::value::days(from.min(to), to);
    if span > WEEKLY {
        let months = Month::of(from).until(Month::of(to));
        let ends = Month::of(to).plus(-1).back(months).into_iter().map(Month::last);
        return ends.filter(|end| *end >= from).chain([to]).collect();
    }
    let step = if span > DAILY { 7 } else { 1 };
    let back = |days: i32| to.checked_sub(jiff::Span::new().days(days)).ok();
    let mut days: Vec<_> = (0..=span / step).filter_map(|turn| back(turn * step)).collect();
    if days.last().is_some_and(|first| *first > from) {
        days.push(from);
    }
    days.reverse();
    days
}

/// The day the ledger begins: when the first thing in it was written down as already there, or else its first event.
/// Older events can be added later, but nobody knows what there was then.
#[must_use]
pub fn beginning(book: &Book) -> Option<Date> {
    let openings = book.events().values().filter(|event| event.kind == EventKind::Opening);
    let first = openings.map(|event| event.on).min();
    first.or_else(|| book.events().values().map(|event| event.on).min())
}
