/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:46:40.029232
+ Revised: 	2026/12/26 21:10:19.990533
*/

//! Steps from one total to another.

use super::Column;
use super::frame::{Frame, MIDDLE};
use crate::Size;
use crate::axis::Scale;
use crate::draw::{Area, LOUD, Type, bar, hanging, text, tipped, unseen};

/// A step: where it starts, unless it is a total, and where it ends.
struct Step<'a> {
    column: &'a Column,
    from: Option<f64>,
    to: f64,
}

/// Steps from the first column to the last, which are totals; the ones between start where the one before ended.
#[must_use]
pub fn fall(size: Size, columns: &[Column]) -> String {
    if columns.len() < 2 {
        return String::new();
    }
    let steps = steps(columns);
    let mut frame = Frame::new(size, columns.len(), size.width);
    frame.scale = scale(size, &steps);
    let joined = |at: usize| draw(size, frame, (at, &steps[at])) + &joint(frame, at, &steps);
    (0..steps.len()).map(joined).collect()
}

fn steps(columns: &[Column]) -> Vec<Step<'_>> {
    let last = columns.len() - 1;
    let mut stands = 0.0;
    let step = |(at, column): (usize, &'_ Column)| {
        let from = (at != 0 && at != last).then_some(stands);
        stands = from.unwrap_or_default() + column.value;
        (from, stands)
    };
    let ends: Vec<_> = columns.iter().enumerate().map(step).collect();
    let step = |(column, (from, to))| Step { column, from, to };
    columns.iter().zip(ends).map(step).collect()
}

/// Totals start a little under everything, so the steps are large enough to see.
fn scale(size: Size, steps: &[Step]) -> Scale {
    let all = || steps.iter().flat_map(|step| step.from.into_iter().chain([step.to]));
    let (low, high) = (all().fold(f64::MAX, f64::min), all().fold(f64::MIN, f64::max));
    let under = low - (high - low).max(1.0) * 0.6;
    Scale {
        low: if low >= 0.0 { under.max(0.0) } else { under },
        high,
        bottom: size.height - 26.0,
        top: 26.0,
    }
}

fn draw(size: Size, frame: Frame, (at, step): (usize, &Step)) -> String {
    let from = step.from.unwrap_or(frame.scale.low);
    let (top, bottom) = (frame.scale.at(from.max(step.to)), frame.scale.at(from.min(step.to)));
    let width = width(frame);
    let middle = frame.middle(at);
    let area = Area {
        x: middle - width / 2.0,
        y: top,
        width,
        height: (bottom - top).max(3.0),
    };
    let mark = match step.from {
        None => bar(area, "var(--mut)"),
        Some(_) if step.column.value < 0.0 => hanging(area, "var(--out)"),
        Some(_) => bar(area, "var(--mine)"),
    };
    let (figure, name) = if size.is_narrow() { (12.0, 10.5) } else { (13.5, 12.5) };
    let whole = Area {
        height: size.height,
        ..frame.place(at)
    };
    tipped(&step.column.tip(), &(unseen(whole) + &mark))
        + &text(middle, top - 7.0, &step.column.short, Type { size: figure, ..LOUD })
        + &text(
            middle,
            size.height - 6.0,
            &step.column.label,
            Type { size: name, ..MIDDLE },
        )
}

/// The thin line from the end of a step to the start of the next.
fn joint(frame: Frame, at: usize, steps: &[Step]) -> String {
    if at + 1 == steps.len() {
        return String::new();
    }
    let from = frame.middle(at) + width(frame) / 2.0;
    let (to, y) = (from + frame.slot - width(frame), frame.scale.at(steps[at].to));
    format!(r#"<path d="M{from:.1} {y:.1}H{to:.1}" stroke="var(--line)"/>"#)
}

fn width(frame: Frame) -> f64 {
    (frame.slot * 0.62).min(46.0)
}
