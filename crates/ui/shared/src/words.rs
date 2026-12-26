/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:20.405866
+ Revised: 	2026/12/26 21:10:22.938371
*/

//! How the app says figures and dates: in the language and with the marks of the person.

use trebris_figures::Month;
use trebris_i18n::{Lang, Marks, Texts, day, day_short, fill, month, month_short, month_year};
use trebris_ledger::{Asset, Date, Decimal};

/// The person's way of writing figures.
#[derive(Clone, Debug, PartialEq)]
pub struct Says {
    /// The language.
    pub lang: Lang,
    /// The marks of a number.
    pub marks: Marks,
    /// The main currency's symbol.
    pub symbol: String,
    /// The main currency's decimals.
    pub decimals: u32,
}

impl Says {
    pub(crate) fn new(lang: Lang, marks: Marks, currency: Option<&Asset>) -> Self {
        Self {
            lang,
            marks,
            symbol: currency.map(|asset| asset.symbol.clone()).unwrap_or_default(),
            decimals: currency.map_or(2, |asset| u32::from(asset.decimals)),
        }
    }

    /// The texts.
    #[must_use]
    pub fn texts(&self) -> &'static Texts {
        self.lang.texts()
    }

    /// Money without cents: 1.235 €.
    #[must_use]
    pub fn whole(&self, amount: Decimal) -> String {
        self.marks.money(amount, 0, &self.symbol)
    }

    /// Money to the cent: 1.234,50 €.
    #[must_use]
    pub fn cents(&self, amount: Decimal) -> String {
        self.marks.money(amount, self.decimals, &self.symbol)
    }

    /// Money without cents and with its sign: +1.235 €.
    #[must_use]
    pub fn signed(&self, amount: Decimal) -> String {
        self.marks.signed(amount, 0, &self.symbol)
    }

    /// Money to the cent and with its sign: +1.234,50 €.
    #[must_use]
    pub fn signed_cents(&self, amount: Decimal) -> String {
        self.marks.signed(amount, self.decimals, &self.symbol)
    }

    /// What one of something is worth: small prices keep more decimals.
    #[must_use]
    pub fn price(&self, one: Decimal) -> String {
        let decimals = match one.abs() {
            small if small < Decimal::new(1, 1) => 4,
            large if large >= Decimal::ONE_THOUSAND => 0,
            _ => self.decimals,
        };
        self.marks.money(one, decimals, &self.symbol)
    }

    /// A ratio in percent; one decimal below ten percent, where it matters.
    #[must_use]
    pub fn part(&self, ratio: Decimal) -> String {
        let decimals = u32::from(ratio.abs() < Decimal::new(1, 1) && !ratio.is_zero());
        self.marks.percent(ratio, decimals)
    }

    /// How a value changed, in percent with its sign: +7,6 %.
    #[must_use]
    pub fn change(&self, ratio: Decimal) -> String {
        self.marks.signed_percent(ratio, 1)
    }

    /// A short figure for an axis.
    #[must_use]
    pub fn short(&self, value: f64) -> String {
        self.marks.short(to_decimal(value))
    }

    /// A day as a heading: today, yesterday, or its date, with the year when it is another.
    #[must_use]
    pub fn heading(&self, on: Date, today: Date) -> String {
        if on == today {
            return self.texts().today.into();
        }
        if today.yesterday().is_ok_and(|yesterday| yesterday == on) {
            return self.texts().yesterday.into();
        }
        self.day(on)
    }

    /// 24 December 2026.
    #[must_use]
    pub fn day(&self, on: Date) -> String {
        day(self.lang, on)
    }

    /// 24 Dec, with its year when it isn't the one of `today`.
    #[must_use]
    pub fn short_day(&self, on: Date, today: Date) -> String {
        let short = day_short(self.lang, on);
        if on.year() == today.year() {
            short
        } else {
            format!("{short} {}", on.year())
        }
    }

    /// The names of the points of a line that goes forward to `today`: days, or only months when it is long.
    #[must_use]
    pub fn times(&self, days: &[Date], today: Date) -> Vec<String> {
        let is_monthly = days.windows(2).any(|pair| (pair[1] - pair[0]).get_days() > 7);
        let name = |day: &Date| {
            if is_monthly {
                self.month_year(Month::of(*day))
            } else {
                self.short_day(*day, today)
            }
        };
        days.iter().map(name).collect()
    }

    /// December.
    #[must_use]
    pub fn month(&self, which: Month) -> &'static str {
        month(self.lang, which)
    }

    /// Dec.
    #[must_use]
    pub fn month_short(&self, which: Month) -> String {
        month_short(self.lang, which).into()
    }

    /// Dec 2026.
    #[must_use]
    pub fn month_year(&self, which: Month) -> String {
        month_year(self.lang, which)
    }

    /// `text` with `values` in it, as a heading: a name of a month at its start gets its capital.
    #[must_use]
    pub fn title(&self, text: &str, values: &[&str]) -> String {
        let text = fill(text, values);
        let mut rest = text.chars();
        let first = rest.next();
        first.into_iter().flat_map(char::to_uppercase).chain(rest).collect()
    }

    /// `text` with `values` in it.
    #[must_use]
    pub fn fill(&self, text: &str, values: &[&str]) -> String {
        fill(text, values)
    }
}

/// An exact amount as a graph takes it.
#[must_use]
pub fn to_float(amount: Decimal) -> f64 {
    amount.try_into().unwrap_or_default()
}

/// A figure of a graph as an amount to write.
#[must_use]
pub fn to_decimal(value: f64) -> Decimal {
    Decimal::try_from(value).unwrap_or_default()
}
