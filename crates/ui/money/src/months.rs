/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:18.295788
+ Revised: 	2026/12/26 21:10:21.015801
*/

//! This month and the ones before it.

use std::collections::BTreeMap;
use trebris_figures::{
    Flow, Month, MonthFlow, Total, by_category, flows, month_flows, ratio, usual, usual_by_category,
};
use trebris_ledger::{Book, CategoryId, Decimal};
use trebris_ui_shared::App;

/// This month against a usual one.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ThisMonth {
    pub month: Month,
    pub flows: Vec<Flow>,
    pub sum: MonthFlow,
    pub usual: Option<MonthFlow>,
    /// Spending by category, the largest first.
    pub spent: Vec<Total<CategoryId>>,
    pub usually: BTreeMap<CategoryId, Decimal>,
    /// The part kept of what came in, for each month of the last two years that had income.
    pub kept: Vec<(Month, Decimal)>,
}

const MONTHS_KEPT: i32 = 24;

impl ThisMonth {
    pub fn of(app: &App, book: &Book) -> Self {
        let month = Month::of(app.today());
        let months = month.back(MONTHS_KEPT);
        let all = flows(&app.values(book), &(months[0].first()..=app.today()));
        let sums = month_flows(&all, &months);
        let part = |(month, sum): (&Month, &MonthFlow)| {
            let has_income = sum.income > Decimal::ZERO;
            Some((*month, ratio(sum.kept(), sum.income).filter(|_| has_income)?))
        };
        let days = month.days();
        let flows: Vec<_> = all.iter().filter(|flow| days.contains(&flow.on)).cloned().collect();
        Self {
            month,
            sum: sums.last().copied().unwrap_or_default(),
            usual: usual(&all, month),
            spent: by_category(&flows),
            usually: usual_by_category(&all, month),
            kept: months.iter().zip(&sums).filter_map(part).collect(),
            flows,
        }
    }
}
