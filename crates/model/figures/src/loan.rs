/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:35:42.567088
+ Revised: 	2026/12/26 21:10:14.986268
*/

//! Loans month by month: what each payment pays off and what it costs.

use crate::Month;
use trebris_ledger::{AccountId, Book, Date, Decimal, Loan, Repayment};

/// One month's payment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Payment {
    /// The day it is due.
    pub on: Date,
    /// The part that is interest.
    pub interest: Decimal,
    /// The part that pays off the loan.
    pub paid_off: Decimal,
    /// What is still owed after it.
    pub left: Decimal,
}

/// A loan longer than this is a mistake in its figures.
const MOST_MONTHS: i32 = 12 * 100;
const CENTS: u32 = 2;

/// The payment that pays off `owed` in `months` equal ones at `yearly` percent.
#[must_use]
pub fn level_payment(owed: Decimal, yearly: Decimal, months: i32) -> Decimal {
    let monthly = yearly / Decimal::from(1200);
    if months <= 0 {
        return owed;
    }
    if monthly.is_zero() {
        return (owed / Decimal::from(months)).round_dp(CENTS);
    }
    let growth = (0..months).try_fold(Decimal::ONE, |growth, _| {
        growth
            .checked_mul(Decimal::ONE + monthly)
            .map(|growth| growth.round_dp(18))
    });
    let part = growth.and_then(|growth| growth.checked_mul(monthly)?.checked_div(growth - Decimal::ONE));
    // over so many years that the figures don't fit, a payment is hardly more than the interest
    owed.checked_mul(part.unwrap_or(monthly))
        .unwrap_or(owed)
        .round_dp(CENTS)
}

/// The payments still to come after `today` when `owed` is left, paying `extra` more each month.
#[must_use]
pub fn future(loan: &Loan, owed: Decimal, today: Date, extra: Decimal) -> Vec<Payment> {
    let mut payments = Vec::new();
    let mut left = owed;
    let mut month = Month::of(today);
    if due_on(loan, month) <= today {
        month = month.plus(1);
    }
    let end = Month::of(loan.ends_on);
    let mut level = None;
    let mut rate_before = None;
    for _ in 0..MOST_MONTHS {
        if left <= Decimal::ZERO {
            break;
        }
        let on = due_on(loan, month);
        let rate = rate_on(loan, on);
        // the payment is worked out again when the rate changes
        if rate_before != Some(rate) {
            level = Some(level_payment(left, rate, month.until(end) + 1));
            rate_before = Some(rate);
        }
        let interest = (left * rate / Decimal::from(1200)).round_dp(CENTS);
        let is_last = month >= end;
        let wanted = match loan.repayment {
            _ if is_last => left,
            Repayment::Level => level.unwrap_or(left) - interest + extra,
            Repayment::InterestOnly => extra,
        };
        let paid_off = wanted.clamp(Decimal::ZERO, left);
        left -= paid_off;
        payments.push(Payment {
            on,
            interest,
            paid_off,
            left,
        });
        month = month.plus(1);
    }
    payments
}

fn due_on(loan: &Loan, month: Month) -> Date {
    let last = month.last();
    Date::new(month.year, month.month, loan.payment_day.clamp(1, last.day())).unwrap_or(last)
}

fn rate_on(loan: &Loan, on: Date) -> Decimal {
    let known = loan
        .rates
        .range(..=on)
        .next_back()
        .or_else(|| loan.rates.first_key_value());
    known.map(|(_, rate)| *rate).unwrap_or_default()
}

/// The payments made on the loan `account` so far, in order. What the same event spent counts as interest.
#[must_use]
pub fn paid_so_far(book: &Book, account: &AccountId) -> Vec<Payment> {
    let mut left = Decimal::ZERO;
    let mut payments = Vec::new();
    for event in book.by_day() {
        let on_loan = event.postings.iter().filter(|posting| posting.account == *account);
        let paid_off: Decimal = on_loan.map(|posting| posting.amount).sum();
        left -= paid_off;
        if paid_off > Decimal::ZERO {
            let cost = event.postings.iter().filter(|posting| posting.category.is_some());
            payments.push(Payment {
                on: event.on,
                interest: -cost.map(|posting| posting.amount).sum::<Decimal>(),
                paid_off,
                left,
            });
        }
    }
    payments
}
