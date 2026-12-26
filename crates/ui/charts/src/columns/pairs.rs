/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:46:40.191326
+ Revised: 	2026/12/26 21:10:20.095013
*/

//! What came in beside what went out.

use super::frame::Frame;
use crate::Size;
use crate::draw::{bar, tip, tipped, unseen};

/// Two bars side by side: what came in and what went out.
#[derive(Clone, Debug, PartialEq)]
pub struct Pair {
    /// Under them.
    pub label: String,
    /// The gold one.
    pub mine: f64,
    /// The blue one.
    pub out: f64,
    /// The tip's title.
    pub title: String,
    /// The tip's lines.
    pub rows: Vec<String>,
}

/// Draws pairs of bars.
#[must_use]
pub fn pairs(size: Size, pairs: &[Pair], short: &dyn Fn(f64) -> String) -> String {
    let most = pairs.iter().map(|pair| pair.mine.max(pair.out)).fold(1.0, f64::max);
    let frame = Frame::with_axis(size, pairs.len(), most * 1.08);
    let width = (frame.slot * 0.36).min(15.0);
    let marks = pairs.iter().enumerate().map(|(at, pair)| {
        let (middle, half) = (frame.middle(at), width / 2.0 + 1.0);
        let mine = bar(frame.upright(middle - half, width, pair.mine), "var(--mine)");
        let out = bar(frame.upright(middle + half, width, pair.out), "var(--out)");
        let mark = unseen(frame.place(at)) + &mine + &out;
        let name = (at.is_multiple_of(frame.every(30.0))).then(|| frame.name(at, &pair.label));
        tipped(&tip(&pair.title, &pair.rows), &mark) + &name.unwrap_or_default()
    });
    frame.axis(4, short) + &marks.collect::<String>()
}
