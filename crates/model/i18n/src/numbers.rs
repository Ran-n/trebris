/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:44:38.298624
+ Revised: 	2026/12/26 21:10:17.342460
*/

//! Numbers as people write them. Which marks go in them depends on the country, not on the language.

use serde::{Deserialize, Serialize};
use trebris_ledger::Decimal;

/// The marks of a number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Marks {
    /// 1.234,56, as in most of Europe.
    #[default]
    Comma,
    /// 1,234.56, as in Britain and Ireland.
    Point,
}

/// Countries of the point, and languages of the point when no country is named.
const POINT: [&str; 12] = ["GB", "IE", "US", "MT", "CA", "AU", "NZ", "IN", "MX", "JP", "CN", "CH"];
const THOUSAND: Decimal = Decimal::ONE_THOUSAND;

impl Marks {
    /// The marks of a system set to `locale` ("en-GB").
    #[must_use]
    pub fn of_system(locale: &str) -> Self {
        let mut parts = locale.split(['-', '_']);
        let language = parts.next().unwrap_or_default();
        let country = parts.find(|part| part.len() == 2);
        let is_point = country.map_or(language.eq_ignore_ascii_case("en"), |country| {
            POINT.iter().any(|point| point.eq_ignore_ascii_case(country))
        });
        if is_point { Self::Point } else { Self::Comma }
    }

    /// The mark before the decimals.
    #[must_use]
    pub fn decimal(self) -> char {
        match self {
            Self::Comma => ',',
            Self::Point => '.',
        }
    }

    fn thousands(self) -> char {
        match self {
            Self::Comma => '.',
            Self::Point => ',',
        }
    }

    /// A number with `decimals` decimals: −1.234,50.
    #[must_use]
    pub fn number(self, value: Decimal, decimals: u32) -> String {
        let rounded = round(value, decimals);
        let text = format!("{:.*}", decimals as usize, rounded.abs());
        let (whole, part) = text.split_once('.').unwrap_or((&text, ""));
        let mut out = String::from(if rounded.is_sign_negative() && !rounded.is_zero() {
            "−"
        } else {
            ""
        });
        for (at, digit) in whole.chars().enumerate() {
            if at > 0 && (whole.len() - at) % 3 == 0 {
                out.push(self.thousands());
            }
            out.push(digit);
        }
        if !part.is_empty() {
            out.push(self.decimal());
            out.push_str(part);
        }
        out
    }

    /// A number with as many decimals as it has, up to `most`: 0,0814.
    #[must_use]
    pub fn exact(self, value: Decimal, most: u32) -> String {
        self.number(value, round(value, most).normalize().scale())
    }

    /// Money with its symbol after a space that doesn't break: 1.234,50 €.
    #[must_use]
    pub fn money(self, value: Decimal, decimals: u32, symbol: &str) -> String {
        format!("{}\u{a0}{symbol}", self.number(value, decimals))
    }

    /// The same with a + in front of what is above zero.
    #[must_use]
    pub fn signed(self, value: Decimal, decimals: u32, symbol: &str) -> String {
        plus(value, decimals) + &self.money(value, decimals, symbol)
    }

    /// A ratio as a percentage: 0,076 is 7,6 %.
    #[must_use]
    pub fn percent(self, ratio: Decimal, decimals: u32) -> String {
        format!("{}\u{a0}%", self.number(ratio * Decimal::ONE_HUNDRED, decimals))
    }

    /// The same with a + in front of what is above zero.
    #[must_use]
    pub fn signed_percent(self, ratio: Decimal, decimals: u32) -> String {
        plus(ratio * Decimal::ONE_HUNDRED, decimals) + &self.percent(ratio, decimals)
    }

    /// A number short enough for an axis: 2,5k, 237k, 1,2M.
    #[must_use]
    pub fn short(self, value: Decimal) -> String {
        let size = value.abs();
        let (scaled, unit) = if size >= THOUSAND * THOUSAND {
            (value / (THOUSAND * THOUSAND), "M")
        } else if size >= THOUSAND {
            (value / THOUSAND, "k")
        } else {
            (value, "")
        };
        let decimals = u32::from(!unit.is_empty() && scaled.abs() < Decimal::TEN && !round(scaled, 1).is_integer());
        self.number(scaled, decimals) + unit
    }
}

fn round(value: Decimal, decimals: u32) -> Decimal {
    value.round_dp_with_strategy(decimals, trebris_ledger::Rounding::MidpointAwayFromZero)
}

fn plus(value: Decimal, decimals: u32) -> String {
    String::from(if round(value, decimals) > Decimal::ZERO {
        "+"
    } else {
        ""
    })
}

/// The amount somebody typed, however they wrote it: `1.234,56`, `1,234.56`, `1234.5`, `12`. With a single mark that
/// could be either, three digits after it make it a thousands mark only if `marks` uses it so. `None` when it is no
/// amount.
#[must_use]
pub fn parse_amount(text: &str, marks: Marks) -> Option<Decimal> {
    let text: String = text
        .chars()
        .filter(|c| !c.is_whitespace() && !"€$£'\u{a0}".contains(*c))
        .collect();
    let text = text.replace('−', "-");
    if text.is_empty() || !text.chars().all(|c| c.is_ascii_digit() || ".,-".contains(c)) {
        return None;
    }
    let last = text.rfind(['.', ',']);
    let decimal = last.filter(|&at| {
        let mark = text[at..].starts_with(marks.decimal());
        let is_only_one = text.matches(&text[at..=at]).count() == 1;
        let has_both = text.contains('.') && text.contains(',');
        // nobody writes 0.005 for five
        let is_fraction = matches!(text[..at].trim_start_matches('-'), "" | "0");
        is_only_one && (mark || has_both || is_fraction || text.len() - at != 4)
    });
    let digits = |part: &str| part.replace(['.', ','], "");
    let plain = match decimal {
        Some(at) => format!("{}.{}", digits(&text[..at]), &text[at + 1..]),
        None => digits(&text),
    };
    plain.trim_end_matches('.').parse().ok()
}
