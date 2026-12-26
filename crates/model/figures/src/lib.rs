/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:35:42.537754
+ Revised: 	2026/12/26 19:35:42.537754
*/

//! What a ledger adds up to: worth, change, spending, cost, loans and what may come. Everything is worked out from the
//! ledger each time; nothing here is kept. Figures are exact decimals in the person's main currency.

mod change;
mod class;
mod cost;
mod due;
mod flow;
mod forecast;
mod loan;
mod months;
mod value;
mod worth;

pub use change::{Step, StepKind, steps};
pub use class::{Class, Speed};
pub use cost::{Cost, costs};
pub use due::{Due, coming};
pub use flow::{Flow, Total, by_category, by_day, flows, inside, of_tag, totals};
pub use forecast::{Forecast, months_until};
pub use loan::{Payment, future, level_payment, paid_so_far};
pub use months::{Month, MonthFlow, month_flows, usual};
pub use value::Values;
pub use worth::{Holding, Standing, balances, holdings, own_part, standings};

use trebris_ledger::Decimal;

/// `part` of `whole`, as 0.25 for a quarter; nothing when there is no whole.
#[must_use]
pub fn ratio(part: Decimal, whole: Decimal) -> Option<Decimal> {
    part.checked_div(whole)
}
