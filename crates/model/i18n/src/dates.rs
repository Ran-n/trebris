/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:44:38.217725
+ Revised: 	2026/12/26 21:10:17.242607
*/

//! Dates in words.

use crate::Lang;
use trebris_figures::Month;
use trebris_ledger::Date;

const EN: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const GL: [&str; 12] = [
    "xaneiro", "febreiro", "marzo", "abril", "maio", "xuño", "xullo", "agosto", "setembro", "outubro", "novembro",
    "decembro",
];
const EN_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const GL_SHORT: [&str; 12] = [
    "xan", "feb", "mar", "abr", "mai", "xuñ", "xul", "ago", "set", "out", "nov", "dec",
];

fn pick(names: &[&'static str; 12], month: i8) -> &'static str {
    names[usize::try_from(month - 1).unwrap_or(0).min(11)]
}

/// The month's name.
#[must_use]
pub fn month(lang: Lang, month: Month) -> &'static str {
    pick(if lang == Lang::Gl { &GL } else { &EN }, month.month)
}

/// The month's name in three letters.
#[must_use]
pub fn month_short(lang: Lang, month: Month) -> &'static str {
    pick(if lang == Lang::Gl { &GL_SHORT } else { &EN_SHORT }, month.month)
}

/// Oct 2021.
#[must_use]
pub fn month_year(lang: Lang, month: Month) -> String {
    format!("{} {}", month_short(lang, month), month.year)
}

/// 24 December 2026, 24 de decembro de 2026.
#[must_use]
pub fn day(lang: Lang, date: Date) -> String {
    let name = month(lang, Month::of(date));
    match lang {
        Lang::Gl => format!("{} de {name} de {}", date.day(), date.year()),
        Lang::En => format!("{} {name} {}", date.day(), date.year()),
    }
}

/// 24 Dec.
#[must_use]
pub fn day_short(lang: Lang, date: Date) -> String {
    format!("{} {}", date.day(), month_short(lang, Month::of(date)))
}
