/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:44:38.607794
+ Revised: 	2026/12/26 21:10:20.406011
*/

//! Where money came from and where it went, as streams through one total.

use crate::Size;
use crate::draw::{Anchor, LOUD, QUIET, Type, text, tip, tipped};

/// A stream.
#[derive(Clone, Debug, PartialEq)]
pub struct Stream {
    /// Its name.
    pub name: String,
    /// How wide it is.
    pub value: f64,
    /// Beside it.
    pub short: String,
    /// The tip's lines.
    pub rows: Vec<String>,
    /// Whether it is kept, and so gold.
    pub is_mine: bool,
}

const NODE: f64 = 10.0;
const APART: f64 = 26.0;

/// Where everything goes, for the room there is.
struct Plan {
    size: Size,
    /// Pixels for one unit of money.
    scale: f64,
    /// Where the total stands, and where it starts.
    middle: f64,
    start: f64,
    /// Where the ends stand.
    right: f64,
    /// The space between two ends.
    gap: f64,
    /// All of it, in pixels.
    height: f64,
}

/// Draws `sources` into one total called `total`, and out of it into `ends`. Both sides have to add up to the same.
#[must_use]
pub fn streams(size: Size, sources: &[Stream], ends: &[Stream], total: &str) -> String {
    let sum: f64 = ends.iter().map(|end| end.value).sum();
    if sum <= 0.0 || sources.is_empty() {
        return String::new();
    }
    let plan = plan(size, (sources.len(), ends.len()), sum);
    let look = Type {
        size: 15.0,
        weight: 700,
        ..LOUD
    };
    let (middle, start) = (plan.middle, plan.start);
    arriving(&plan, sources)
        + &node((middle, start), plan.height, "var(--mut)")
        + &text(middle + 5.0, (start - 9.0).max(12.0), total, look)
        + &leaving(&plan, ends)
}

#[expect(clippy::cast_precision_loss, reason = "a graph has far fewer streams than that")]
fn gaps(count: usize, gap: f64) -> f64 {
    gap * count.saturating_sub(1) as f64
}

fn plan(size: Size, (sources, ends): (usize, usize), sum: f64) -> Plan {
    let (gap, middle, words) = if size.is_narrow() {
        (9.0, 0.4, 118.0)
    } else {
        (11.0, 0.44, 176.0)
    };
    let room = gaps(ends, gap).max(gaps(sources, APART));
    let height = (size.height - room).max(20.0);
    Plan {
        size,
        scale: height / sum,
        middle: size.width * middle,
        start: (size.height - height) / 2.0,
        right: size.width - words,
        gap,
        height,
    }
}

fn arriving(plan: &Plan, sources: &[Stream]) -> String {
    let mut y = (plan.size.height - plan.height - gaps(sources.len(), APART)) / 2.0;
    let mut into = plan.start;
    let look = Type {
        anchor: Anchor::Start,
        size: if plan.size.is_narrow() { 12.5 } else { 14.0 },
        ..LOUD
    };
    let one = |source: &Stream| {
        let height = source.value * plan.scale;
        let shape = ribbon((NODE, y), (plan.middle, into), height);
        let shape = tinted(&shape, "var(--mine)", 0.26) + &node((0.0, y), height, "var(--mine)");
        let (x, beside) = (NODE + 9.0, y + height / 2.0);
        y += height + APART;
        into += height;
        tipped(&tip(&source.name, &source.rows), &shape)
            + &text(x, beside - 2.0, &source.name, look)
            + &text(x, beside + 15.0, &source.short, QUIET)
    };
    sources.iter().map(one).collect()
}

fn leaving(plan: &Plan, ends: &[Stream]) -> String {
    let (mut y, mut from) = (0.0, plan.start);
    let one = |end: &Stream| {
        let height = end.value * plan.scale;
        let (ink, opacity) = if end.is_mine {
            ("var(--mine)", 0.3)
        } else {
            ("var(--out)", 0.2)
        };
        let shape = ribbon((plan.middle + NODE, from), (plan.right, y), height);
        let shape = tinted(&shape, ink, opacity) + &node((plan.right, y), height, ink);
        let words = beside(plan, end, y + height / 2.0 + 4.5);
        y += height + plan.gap;
        from += height;
        tipped(&tip(&end.name, &end.rows), &shape) + &words
    };
    ends.iter().map(one).collect()
}

/// The name of an end, and its figure where there is room.
fn beside(plan: &Plan, end: &Stream, y: f64) -> String {
    let narrow = plan.size.is_narrow();
    let name = Type {
        anchor: Anchor::Start,
        weight: if end.is_mine { 700 } else { 550 },
        size: if narrow { 12.0 } else { 13.5 },
        ..LOUD
    };
    let name = text(plan.right + NODE + 8.0, y, &end.name, name);
    if narrow {
        return name;
    }
    let figure = Type {
        anchor: Anchor::End,
        ..QUIET
    };
    name + &text(plan.size.width, y, &end.short, figure)
}

fn node((x, y): (f64, f64), height: f64, ink: &str) -> String {
    let (round, height) = ((height / 2.0).min(3.0), height.max(2.0));
    format!(r#"<rect x="{x:.1}" y="{y:.1}" width="{NODE}" height="{height:.1}" rx="{round:.1}" fill="{ink}"/>"#)
}

fn tinted(shape: &str, ink: &str, opacity: f64) -> String {
    format!(r#"<path d="{shape}" fill="{ink}" opacity="{opacity}"/>"#)
}

fn ribbon((x0, y0): (f64, f64), (x1, y1): (f64, f64), height: f64) -> String {
    let (half, y0b, y1b) = (f64::midpoint(x0, x1), y0 + height, y1 + height);
    format!(
        "M{x0:.1} {y0:.1}C{half:.1} {y0:.1} {half:.1} {y1:.1} {x1:.1} {y1:.1}V{y1b:.1}C{half:.1} {y1b:.1} {half:.1} {y0b:.1} {x0:.1} {y0b:.1}z"
    )
}
