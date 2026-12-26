/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:35:42.506038
+ Revised: 	2026/12/26 19:35:42.506038
*/

//! What worth may become if things go on as they are.

use trebris_ledger::Decimal;

/// Steady saving with steady growth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Forecast {
    /// Worth now.
    pub worth: Decimal,
    /// What is kept each month.
    pub monthly: Decimal,
    /// Growth in percent a year.
    pub yearly_percent: Decimal,
}

impl Forecast {
    /// Worth after each of the next `months`, today's first.
    #[must_use]
    pub fn months(&self, months: usize) -> Vec<Decimal> {
        let growth = Decimal::ONE + self.yearly_percent / Decimal::from(1200);
        let next = |worth: &Decimal| Some((*worth * growth + self.monthly).round_dp(6));
        std::iter::successors(Some(self.worth), next).take(months + 1).collect()
    }
}

/// Further than this nobody can see.
const MOST_MONTHS: usize = 12 * 60;

/// The months until worth reaches `goal`; `None` when it doesn't within sixty years.
#[must_use]
pub fn months_until(forecast: &Forecast, goal: Decimal) -> Option<usize> {
    forecast.months(MOST_MONTHS).iter().position(|worth| *worth >= goal)
}
