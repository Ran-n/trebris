/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:44:38.523383
+ Revised: 	2026/12/26 21:10:20.248320
*/

//! The safe's dial, which says how much of something is one's own, and the small lines in lists.

use crate::draw::{escape, path};
use std::f64::consts::PI;

const MARKS: u8 = 60;

/// A dial with `part` of its marks in gold, and words in its middle.
#[must_use]
pub fn dial(part: f64, figure: &str, words: &str) -> String {
    let marks = (0..MARKS).map(|at| {
        let angle = f64::from(at) * 2.0 * PI / f64::from(MARKS);
        let (x, y) = (angle.sin(), -angle.cos());
        let is_long = at % 5 == 0;
        let inner = if is_long { 80.0 } else { 84.0 };
        let width = if is_long { 4.5 } else { 3.0 };
        let ink = if f64::from(at) / f64::from(MARKS) < part { "#CDB67C" } else { "#3A5475" };
        format!(
            r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{ink}" stroke-width="{width}" stroke-linecap="round"/>"#,
            100.0 + inner * x,
            100.0 + inner * y,
            100.0 + 95.0 * x,
            100.0 + 95.0 * y
        )
    });
    marks.collect::<String>()
        + &format!(
            r##"<text x="100" y="107" text-anchor="middle" font-weight="700" font-size="40" fill="#fff">{}</text><text x="100" y="130" text-anchor="middle" font-size="16" fill="#B4C0D0">{}</text>"##,
            escape(figure),
            escape(words)
        )
}

/// A small line without axes, 94 by 28.
#[must_use]
pub fn spark(values: &[f64]) -> String {
    if values.len() < 2 {
        return String::new();
    }
    let (low, high) = values.iter().fold((f64::MAX, f64::MIN), |(low, high), value| {
        (low.min(*value), high.max(*value))
    });
    let span = if high > low { high - low } else { 1.0 };
    #[expect(clippy::cast_precision_loss, reason = "a small line has few points")]
    let at = |(i, value): (usize, &f64)| {
        (
            2.0 + i as f64 * 86.0 / (values.len() - 1) as f64,
            24.0 - (value - low) / span * 20.0,
        )
    };
    let points: Vec<_> = values.iter().enumerate().map(at).collect();
    let (x, y) = points[points.len() - 1];
    format!(
        r#"<path d="{}" fill="none" stroke="var(--mine)" stroke-width="1.8" stroke-linejoin="round"/><circle cx="{x:.1}" cy="{y:.1}" r="2.8" fill="var(--mine)"/>"#,
        path(&points)
    )
}
