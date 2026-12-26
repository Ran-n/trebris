/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:35:42.596836
+ Revised: 	2026/12/26 21:10:15.040899
*/

//! Months, and what came in and went out in each.

use crate::Flow;
use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use trebris_ledger::{CategoryId, Date, Decimal, FlowKind};

/// A month of a year.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Month {
    /// The year.
    pub year: i16,
    /// The month, 1 to 12.
    pub month: i8,
}

impl Month {
    /// The month `date` is in.
    #[must_use]
    pub fn of(date: Date) -> Self {
        Self {
            year: date.year(),
            month: date.month(),
        }
    }

    /// The month `count` later, or earlier below zero. Outside the calendar it stays where it is.
    #[must_use]
    pub fn plus(self, count: i32) -> Self {
        let months = i32::from(self.year) * 12 + i32::from(self.month) - 1 + count;
        let year = i16::try_from(months.div_euclid(12));
        let month = i8::try_from(months.rem_euclid(12) + 1);
        match (year, month) {
            (Ok(year @ -9999..=9999), Ok(month)) => Self { year, month },
            _ => self,
        }
    }

    /// Months from this one to `later`.
    #[must_use]
    pub fn until(self, later: Self) -> i32 {
        (i32::from(later.year) - i32::from(self.year)) * 12 + i32::from(later.month) - i32::from(self.month)
    }

    /// Its first day.
    #[must_use]
    pub fn first(self) -> Date {
        Date::constant(self.year, self.month, 1)
    }

    /// Its last day.
    #[must_use]
    pub fn last(self) -> Date {
        self.first().last_of_month()
    }

    /// Its days.
    #[must_use]
    pub fn days(self) -> RangeInclusive<Date> {
        self.first()..=self.last()
    }

    /// The `count` months that end with this one, in order.
    #[must_use]
    pub fn back(self, count: i32) -> Vec<Self> {
        (1 - count..=0).map(|month| self.plus(month)).collect()
    }
}

/// What came in and went out in a month.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MonthFlow {
    /// What came in.
    pub income: Decimal,
    /// What was spent.
    pub spending: Decimal,
}

impl MonthFlow {
    /// What was kept, below zero when more was spent than came in.
    #[must_use]
    pub fn kept(self) -> Decimal {
        self.income - self.spending
    }
}

/// What came in and went out in each of `months`.
#[must_use]
pub fn month_flows(flows: &[Flow], months: &[Month]) -> Vec<MonthFlow> {
    let mut sums: BTreeMap<Month, MonthFlow> = BTreeMap::new();
    for flow in flows {
        let sum = sums.entry(Month::of(flow.on)).or_default();
        match flow.kind {
            FlowKind::Income => sum.income += flow.amount,
            FlowKind::Spending => sum.spending += flow.amount,
        }
    }
    months
        .iter()
        .map(|month| sums.get(month).copied().unwrap_or_default())
        .collect()
}

/// The usual month: the mean of those with something in them among the last twelve before `month`. `None` when there is
/// none, as in somebody's first month.
#[must_use]
pub fn usual(flows: &[Flow], month: Month) -> Option<MonthFlow> {
    let before = month_flows(flows, &month.plus(-1).back(12));
    let lived: Vec<_> = before
        .into_iter()
        .skip_while(|flow| *flow == MonthFlow::default())
        .collect();
    let count = Decimal::from(lived.len());
    Some(MonthFlow {
        income: lived
            .iter()
            .map(|flow| flow.income)
            .sum::<Decimal>()
            .checked_div(count)?,
        spending: lived
            .iter()
            .map(|flow| flow.spending)
            .sum::<Decimal>()
            .checked_div(count)?,
    })
}

/// What was spent on each category on top in a usual month, over the same months as [`usual`].
#[must_use]
pub fn usual_by_category(flows: &[Flow], month: Month) -> BTreeMap<CategoryId, Decimal> {
    let months = month.plus(-1).back(12);
    let lived = month_flows(flows, &months);
    let count = lived.iter().skip_while(|flow| **flow == MonthFlow::default()).count();
    let days = months[0].first()..=month.plus(-1).last();
    let spent = flows
        .iter()
        .filter(|flow| flow.kind == FlowKind::Spending && days.contains(&flow.on));
    let mut sums: BTreeMap<CategoryId, Decimal> = BTreeMap::new();
    for flow in spent {
        *sums.entry(flow.top.clone()).or_default() += flow.amount;
    }
    for sum in sums.values_mut() {
        *sum /= Decimal::from(count.max(1));
    }
    sums
}
