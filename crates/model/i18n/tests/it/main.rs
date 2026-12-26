/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:44:38.379609
+ Revised: 	2026/12/26 21:10:17.456420
*/

//! Numbers, dates and languages.

use trebris_figures::Month;
use trebris_i18n::{Lang, Marks, day, day_short, month_year, parse_amount};
use trebris_ledger::Decimal;

fn dec(text: &str) -> Decimal {
    text.parse().expect("a number")
}

#[test]
fn numbers_carry_the_marks_of_the_country() {
    assert_eq!(Marks::Comma.number(dec("1234567.891"), 2), "1.234.567,89");
    assert_eq!(Marks::Point.number(dec("-1234.5"), 2), "−1,234.50");
    assert_eq!(Marks::Comma.number(dec("-0.004"), 2), "0,00", "no minus before nothing");
    assert_eq!(Marks::Comma.number(dec("0.125"), 2), "0,13", "halves go up");
    assert_eq!(Marks::Comma.money(dec("237173"), 0, "€"), "237.173\u{a0}€");
    assert_eq!(Marks::Comma.signed(dec("16787"), 0, "€"), "+16.787\u{a0}€");
    assert_eq!(
        Marks::Comma.signed(dec("0.2"), 0, "€"),
        "0\u{a0}€",
        "no plus before nothing"
    );
    assert_eq!(Marks::Comma.percent(dec("0.0761"), 1), "7,6\u{a0}%");
    assert_eq!(Marks::Comma.exact(dec("0.08140000"), 8), "0,0814");
    assert_eq!(Marks::Comma.exact(dec("62"), 8), "62");
}

#[test]
fn an_axis_has_short_numbers() {
    let short = |text: &str| Marks::Comma.short(dec(text));
    assert_eq!([short("950"), short("2500"), short("2000")], ["950", "2,5k", "2k"]);
    assert_eq!(
        [short("237173"), short("1200000"), short("-1500")],
        ["237k", "1,2M", "−1,5k"]
    );
}

#[test]
fn an_amount_is_understood_however_it_is_typed() {
    let comma = |text: &str| parse_amount(text, Marks::Comma);
    let point = |text: &str| parse_amount(text, Marks::Point);
    for text in ["1.234,56", "1,234.56", "1234,56", "1234.56", " 1 234,56 €"] {
        assert_eq!(
            (comma(text), point(text)),
            (Some(dec("1234.56")), Some(dec("1234.56"))),
            "{text}"
        );
    }
    assert_eq!(
        (comma("1.234"), point("1.234")),
        (Some(dec("1234")), Some(dec("1.234")))
    );
    assert_eq!(
        (comma("1,234"), point("1,234")),
        (Some(dec("1.234")), Some(dec("1234")))
    );
    assert_eq!(
        (comma("1.234.567"), comma("12,"), comma(",5")),
        (Some(dec("1234567")), Some(dec("12")), Some(dec("0.5")))
    );
    for text in ["0.005", "0,005", ".005", ",005"] {
        assert_eq!(
            (comma(text), point(text)),
            (Some(dec("0.005")), Some(dec("0.005"))),
            "{text}"
        );
    }
    assert_eq!((comma("−9"), comma("-9")), (Some(dec("-9")), Some(dec("-9"))));
    assert_eq!(
        [comma(""), comma("abc"), comma("1e5"), comma("-"), comma(",")],
        [None; 5]
    );
}

#[test]
fn the_system_says_the_language_and_the_country_the_marks() {
    assert_eq!(
        [Lang::of_system("gl-ES"), Lang::of_system("gl_ES.UTF-8")],
        [Lang::Gl; 2]
    );
    assert_eq!([Lang::of_system("es-ES"), Lang::of_system("")], [Lang::En; 2]);
    assert_eq!(
        [
            Marks::of_system("en-ES"),
            Marks::of_system("gl-ES"),
            Marks::of_system("gl")
        ],
        [Marks::Comma; 3]
    );
    assert_eq!([Marks::of_system("en-GB"), Marks::of_system("en")], [Marks::Point; 2]);
}

#[test]
fn dates_read_as_people_say_them() {
    let date = "2026-12-24".parse().expect("a date");
    assert_eq!(day(Lang::En, date), "24 December 2026");
    assert_eq!(day(Lang::Gl, date), "24 de decembro de 2026");
    assert_eq!(day_short(Lang::Gl, date), "24 dec");
    assert_eq!(month_year(Lang::En, Month { year: 2021, month: 10 }), "Oct 2021");
}
