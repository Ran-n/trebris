/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:46:40.248999
+ Revised: 	2026/12/26 21:10:20.144385
*/

//! Bars from zero.

use super::Column;
use super::frame::Frame;
use crate::Size;
use crate::draw::{LOUD, Type, bar, text, tip, tipped, unseen};

/// Bars from zero.
pub struct Columns<'a> {
    /// The bars.
    pub columns: &'a [Column],
    /// Writes a value on the axis; without it there is no axis and each bar says its own.
    pub axis: Option<&'a dyn Fn(f64) -> String>,
    /// A value to compare with.
    pub usual: Option<f64>,
}

impl Columns<'_> {
    /// Draws the bars.
    #[must_use]
    pub fn draw(&self, size: Size) -> String {
        let values = self.columns.iter().map(|column| column.value);
        let most = values.chain(self.usual).fold(1.0, f64::max) * 1.12;
        let count = self.columns.len();
        let frame = match self.axis {
            Some(_) => Frame::with_axis(size, count, most),
            None => Frame::new(size, count, size.width).up_to(most, 20.0),
        };
        let (right, foot) = (frame.right, frame.scale.bottom);
        let base = match self.axis {
            Some(short) => frame.axis(3, short),
            None => format!(r#"<path d="M0 {foot:.1}H{right:.1}" stroke="var(--line)"/>"#),
        };
        let bars: String = (0..count).map(|at| self.one(frame, at)).collect();
        let usual = self.usual.map(|usual| {
            let y = frame.scale.at(usual);
            format!(r#"<path d="M0 {y:.1}H{right:.1}" stroke="var(--mut)" stroke-width="1.5" stroke-dasharray="6 4"/>"#)
        });
        base + &bars + &usual.unwrap_or_default()
    }

    /// A bar, with its name and figure when they fit.
    fn one(&self, frame: Frame, at: usize) -> String {
        let column = &self.columns[at];
        let area = frame.upright(frame.middle(at), (frame.slot * 0.62).min(24.0), column.value);
        let mark = unseen(frame.place(at)) + &bar(area, "var(--out)");
        let mut out = tipped(&column.tip(), &mark);
        if at.is_multiple_of(frame.every(34.0)) {
            out += &frame.name(at, &column.label);
        }
        if self.axis.is_none() && at.is_multiple_of(frame.every(38.0)) {
            let look = Type {
                weight: 600,
                size: 12.5,
                ..LOUD
            };
            out += &text(frame.middle(at), area.y - 6.0, &column.short, look);
        }
        out
    }
}

impl Column {
    pub(super) fn tip(&self) -> String {
        let title = if self.title.is_empty() {
            &self.label
        } else {
            &self.title
        };
        tip(title, std::slice::from_ref(&self.exact))
    }
}
