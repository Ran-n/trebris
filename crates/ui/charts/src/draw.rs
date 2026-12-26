/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:44:38.565690
+ Revised: 	2026/12/26 21:10:20.322539
*/

//! Pieces of SVG.

use std::fmt::Write;

/// Text safe inside the markup.
#[must_use]
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Where a text starts from its point.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Anchor {
    Start,
    Middle,
    End,
}

/// How a text looks.
#[derive(Clone, Copy)]
pub(crate) struct Type {
    pub size: f64,
    pub weight: u16,
    pub ink: &'static str,
    pub anchor: Anchor,
}

/// Quiet text, for axes.
pub(crate) const QUIET: Type = Type {
    size: 12.5,
    weight: 500,
    ink: "var(--mut)",
    anchor: Anchor::Start,
};

/// Text that says a figure.
pub(crate) const LOUD: Type = Type {
    size: 13.5,
    weight: 650,
    ink: "var(--ink)",
    anchor: Anchor::Middle,
};

pub(crate) fn text(x: f64, y: f64, words: &str, look: Type) -> String {
    let anchor = match look.anchor {
        Anchor::Start => "start",
        Anchor::Middle => "middle",
        Anchor::End => "end",
    };
    let Type { size, weight, ink, .. } = look;
    let words = escape(words);
    format!(
        r#"<text x="{x:.1}" y="{y:.1}" font-size="{size}" text-anchor="{anchor}" fill="{ink}" font-weight="{weight}" style="font-variant-numeric:tabular-nums">{words}</text>"#
    )
}

pub(crate) fn path(points: &[(f64, f64)]) -> String {
    let mut out = String::new();
    for (at, (x, y)) in points.iter().enumerate() {
        let _ = write!(out, "{}{x:.1} {y:.1}", if at == 0 { 'M' } else { 'L' });
    }
    out
}

/// A box on the plot.
#[derive(Clone, Copy)]
pub(crate) struct Area {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

const ROUND: f64 = 4.0;

/// A bar standing on its foot, with its top rounded.
pub(crate) fn bar(area: Area, fill: &str) -> String {
    let foot = area.y + area.height;
    rounded(area, (foot, -1.0), fill)
}

/// A bar hanging from its top, with its foot rounded.
pub(crate) fn hanging(area: Area, fill: &str) -> String {
    rounded(area, (area.y, 1.0), fill)
}

/// A bar from the line at `from`, towards `way`: 1 is down and -1 up.
fn rounded(area: Area, (from, way): (f64, f64), fill: &str) -> String {
    let Area { x, width, height, .. } = area;
    if height < 0.5 {
        return String::new();
    }
    let r = ROUND.min(width / 2.0).min(height);
    let (side, corner, across) = (way * (height - r), way * r, width - 2.0 * r);
    format!(
        r#"<path d="M{x:.1} {from:.1}v{side:.1}q0 {corner:.1} {r:.1} {corner:.1}h{across:.1}q{r:.1} 0 {r:.1} {:.1}v{:.1}z" fill="{fill}"/>"#,
        -corner, -side
    )
}

/// A group that shows `tip` when pointed at or reached with the keyboard. `tip` is markup already.
pub(crate) fn tipped(tip: &str, inside: &str) -> String {
    format!(r#"<g data-tip="{}" tabindex="0">{inside}</g>"#, escape(tip))
}

/// An unseen box that makes a thin mark easy to point at.
pub(crate) fn unseen(area: Area) -> String {
    let Area { x, y, width, height } = area;
    format!(r#"<rect x="{x:.1}" y="{y:.1}" width="{width:.1}" height="{height:.1}" fill="transparent"/>"#)
}

/// A tip: a title and lines under it.
pub(crate) fn tip(title: &str, rows: &[String]) -> String {
    let title = format!("<b>{}</b>", escape(title));
    rows.iter().fold(title, |tip, row| tip + "<br>" + &escape(row))
}
