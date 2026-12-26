/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:46:40.138142
+ Revised: 	2026/12/26 21:10:19.937036
*/

//! Upright bars: steps between two totals, months, pairs of months, years of a loan.

mod fall;
mod frame;
mod pairs;
mod plain;
mod years;

pub use fall::fall;
pub use pairs::{Pair, pairs};
pub use plain::Columns;
pub use years::{Year, years};

/// A bar with its words.
#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    /// Under it.
    pub label: String,
    /// Its size.
    pub value: f64,
    /// Above it, when there is room.
    pub short: String,
    /// In the tip.
    pub exact: String,
    /// What the tip is called, when it isn't the label.
    pub title: String,
}
