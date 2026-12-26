/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:35:42.718257
+ Revised: 	2026/12/26 21:10:15.202481
*/

//! Loans, against the usual formula: 144,000 at 2.1 % over 30 years is 539.48 a month.

use crate::life::{day, dec, money, mortgage, on, with_flat};
use trebris_figures::{future, level_payment, paid_so_far};
use trebris_ledger::{AccountId, Decimal, Loan, Repayment};

#[test]
fn a_level_payment_is_the_formula_s() {
    assert_eq!(level_payment(dec("144000"), dec("2.1"), 360), dec("539.48"));
    assert_eq!(level_payment(dec("1200"), dec("0"), 12), dec("100"));
}

#[test]
fn the_payments_pay_off_the_loan_on_its_last_day() {
    let payments = future(&mortgage(), dec("144000"), day("2021-10-01"), Decimal::ZERO);
    assert_eq!(payments.len(), 360);
    assert_eq!(
        (payments[0].interest, payments[0].paid_off),
        (dec("252.00"), dec("287.48"))
    );
    assert_eq!(payments[0].on, day("2021-11-01"));
    let last = payments.last().expect("a last one");
    assert_eq!((last.on, last.left), (day("2051-10-01"), Decimal::ZERO));
    let paid: Decimal = payments.iter().map(|payment| payment.paid_off).sum();
    assert_eq!(paid, dec("144000"));
}

#[test]
fn paying_more_ends_sooner_and_costs_less() {
    let cost = |extra: &str| {
        let payments = future(&mortgage(), dec("125191"), day("2026-12-26"), dec(extra));
        (
            payments.len(),
            payments.iter().map(|payment| payment.interest).sum::<Decimal>(),
        )
    };
    let (usual, more) = (cost("0"), cost("100"));
    assert!(
        more.0 + 50 < usual.0 && more.1 + dec("7000") < usual.1,
        "{usual:?} {more:?}"
    );
}

#[test]
fn a_new_rate_makes_a_new_payment() {
    let mut loan = mortgage();
    loan.rates.insert(day("2022-10-01"), dec("4"));
    let payments = future(&loan, dec("144000"), day("2021-10-01"), Decimal::ZERO);
    let whole = |at: usize| payments[at].interest + payments[at].paid_off;
    assert_eq!(whole(0), dec("539.48"));
    assert!(whole(11) > dec("670"), "from October 2022: {}", whole(11));
    assert_eq!(payments.last().map(|last| last.left), Some(Decimal::ZERO));
}

#[test]
fn an_interest_only_loan_is_paid_at_the_end_and_short_months_too() {
    let loan = Loan {
        repayment: Repayment::InterestOnly,
        payment_day: 31,
        ends_on: day("2027-02-28"),
        ..mortgage()
    };
    let payments = future(&loan, dec("12000"), day("2026-12-31"), Decimal::ZERO);
    let paid: Vec<_> = payments
        .iter()
        .map(|payment| (payment.on, payment.interest, payment.paid_off))
        .collect();
    let interest = dec("21.00");
    assert_eq!(
        paid,
        [
            (day("2027-01-31"), interest, dec("0")),
            (day("2027-02-28"), interest, dec("12000"))
        ]
    );
}

#[test]
fn a_loan_without_end_has_a_payment_and_doesnt_overflow() {
    let owed = dec("100000");
    assert_eq!(level_payment(owed, dec("12"), 96_000), dec("1000.00"));
}

#[test]
fn what_was_paid_so_far_keeps_interest_apart() {
    let mut life = with_flat();
    for month in ["2021-11-01", "2021-12-01"] {
        let payment = vec![
            money("bank", "-287.48"),
            money("mortgage", "287.48"),
            on(money("bank", "-252"), "interest"),
        ];
        life.happened(month, payment);
    }
    let paid = paid_so_far(&life.book, &AccountId::new("mortgage"));
    assert_eq!(paid.len(), 2, "the loan itself is no payment");
    assert_eq!(
        (paid[1].interest, paid[1].paid_off, paid[1].left),
        (dec("252"), dec("287.48"), dec("143425.04"))
    );
}
