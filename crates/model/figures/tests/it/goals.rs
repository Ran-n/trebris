/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:54:08.438854
+ Revised: 	2026/12/26 21:10:17.138498
*/

//! The days of a line.

use trebris_figures::points;
use trebris_ledger::Date;

fn date(text: &str) -> Date {
    text.parse().expect("a date")
}

#[test]
fn a_line_has_days_then_weeks_then_months() {
    let to = date("2026-12-26");
    let between = |from: &str| points(date(from), to);
    assert_eq!(between("2026-12-26"), [to]);
    assert_eq!(between("2026-12-24").len(), 3);
    let weeks = between("2026-01-01");
    assert_eq!(
        (weeks.first(), weeks.last(), weeks.len()),
        (Some(&date("2026-01-01")), Some(&to), 53)
    );
    let months = between("2021-10-05");
    assert_eq!(&months[..2], [date("2021-10-31"), date("2021-11-30")]);
    assert_eq!((months.last(), months.len()), (Some(&to), 63));
    for days in [weeks, months] {
        assert!(days.windows(2).all(|pair| pair[0] < pair[1]), "they go forward");
    }
}
