/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:46:40.288142
+ Revised: 	2026/12/26 21:10:20.194169
*/

//! What each year of a loan pays.

use super::frame::Frame;
use crate::Size;
use crate::draw::{Area, bar, tip, tipped, unseen};

/// A year of a loan: what it paid off, and on top of it the interest.
#[derive(Clone, Debug, PartialEq)]
pub struct Year {
    /// The year.
    pub year: i16,
    /// What was paid off.
    pub paid_off: f64,
    /// What it cost.
    pub interest: f64,
    /// Whether it is still to come, and so drawn paler.
    pub is_ahead: bool,
    /// The tip's lines.
    pub rows: Vec<String>,
}

/// Draws the years of a loan.
#[must_use]
pub fn years(size: Size, years: &[Year], short: &dyn Fn(f64) -> String) -> String {
    let all = |year: &Year| year.paid_off + year.interest;
    let most = years.iter().map(all).fold(1.0, f64::max);
    let frame = Frame::with_axis(size, years.len(), most * 1.04);
    let marks = years.iter().enumerate().map(|(at, year)| {
        let name = (at.is_multiple_of(frame.every(40.0))).then(|| frame.name(at, &year.year.to_string()));
        let opacity = if year.is_ahead { 0.55 } else { 1.0 };
        let mark = tipped(&tip(&year.year.to_string(), &year.rows), &one(frame, at, year));
        format!(r#"<g opacity="{opacity}">{mark}</g>"#) + &name.unwrap_or_default()
    });
    frame.axis(4, short) + &marks.collect::<String>()
}

fn one(frame: Frame, at: usize, year: &Year) -> String {
    let wide = (frame.slot * 0.68).min(20.0);
    let Area { x, y, width, height } = frame.upright(frame.middle(at), wide, year.paid_off);
    let own = format!(r#"<rect x="{x:.1}" y="{y:.1}" width="{width:.1}" height="{height:.1}" fill="var(--mine)"/>"#);
    let whole = frame.upright(frame.middle(at), wide, year.paid_off + year.interest);
    // two pixels apart, so the two parts read as two
    let cost = Area {
        height: (y - whole.y - 2.0).max(0.0),
        ..whole
    };
    unseen(frame.place(at)) + &own + &bar(cost, "var(--out)")
}
