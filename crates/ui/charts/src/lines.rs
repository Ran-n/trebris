/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:44:38.701503
+ Revised: 	2026/12/26 23:27:53.857303
*/

//! Lines over time.

use crate::Size;
use crate::axis::{Scale, ticks};
use crate::draw::Anchor;
use crate::draw::{LOUD, QUIET, Type, escape, path, text};

/// One line.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// Its name, for the tip; empty when there is only one.
    pub name: String,
    /// A value for each point in time.
    pub values: Vec<f64>,
    /// Its colour.
    pub ink: &'static str,
    /// Whether the space under it is shaded.
    pub shaded: bool,
}

/// A shaded space between two lines of values.
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    /// The upper values.
    pub high: Vec<f64>,
    /// The lower ones.
    pub low: Vec<f64>,
}

/// A dashed line across at one value.
#[derive(Clone, Debug, PartialEq)]
pub struct Reference {
    /// The value.
    pub at: f64,
    /// What it is.
    pub label: String,
}

/// Where the graph stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    /// On a card.
    #[default]
    Card,
    /// On the dark blue panel, the same in both themes.
    Navy,
}

/// A graph of lines.
pub struct Lines<'a> {
    /// The lines, all as long as `labels`.
    pub lines: &'a [Line],
    /// The name of each point in time.
    pub labels: &'a [String],
    /// Writes a value on the axis.
    pub short: &'a (dyn Fn(f64) -> String + 'a),
    /// Writes a value in the tip.
    pub exact: &'a (dyn Fn(f64) -> String + 'a),
    /// Whether the axis starts at zero.
    pub from_zero: bool,
    /// A band behind the lines.
    pub band: Option<Band>,
    /// A value to compare with.
    pub reference: Option<Reference>,
    /// Where it stands.
    pub look: Look,
}

const LEFT: f64 = 4.0;
const RIGHT: f64 = 46.0;
const TOP: f64 = 8.0;
const FOOT: f64 = 24.0;
/// The room a label under the axis needs.
const LABEL: f64 = 92.0;

struct Plot {
    scale: Scale,
    right: f64,
    points: usize,
    quiet: Type,
    grid: &'static str,
    ring: &'static str,
}

impl Plot {
    #[expect(clippy::cast_precision_loss, reason = "a graph has far fewer points than that")]
    fn x(&self, at: usize) -> f64 {
        LEFT + (self.right - LEFT) * at as f64 / (self.points.max(2) - 1) as f64
    }

    fn trace(&self, values: &[f64]) -> Vec<(f64, f64)> {
        values
            .iter()
            .enumerate()
            .map(|(at, value)| (self.x(at), self.scale.at(*value)))
            .collect()
    }

    fn between(&self, high: &[f64], low: &[f64], opacity: f64) -> String {
        let mut edge = self.trace(high);
        edge.extend(self.trace(low).into_iter().rev());
        format!(r#"<path d="{}z" fill="var(--mine)" opacity="{opacity}"/>"#, path(&edge))
    }
}

/// Draws the lines. Nothing is drawn without at least one point.
#[must_use]
pub fn lines(size: Size, graph: &Lines) -> String {
    let Some(plot) = plot(size, graph) else {
        return String::new();
    };
    let band = graph
        .band
        .as_ref()
        .map(|band| plot.between(&band.high, &band.low, 0.16));
    let reference = graph.reference.as_ref().map(|reference| {
        let y = plot.scale.at(reference.at);
        // at the end where the line is further away, so that it isn't crossed by it
        let far = |value: Option<&f64>| value.map_or(0.0, |value| (value - reference.at).abs());
        let is_left = graph
            .lines
            .first()
            .is_none_or(|line| far(line.values.first()) >= far(line.values.last()));
        let (at, anchor) = if is_left {
            (LEFT + 2.0, Anchor::Start)
        } else {
            (plot.right - 2.0, Anchor::End)
        };
        let look = Type { anchor, ..LOUD };
        let ink = plot.quiet.ink;
        format!(
            r#"<path d="M{LEFT} {y:.1}H{:.1}" stroke="{ink}" stroke-width="1.5" stroke-dasharray="6 4"/>"#,
            plot.right
        ) + &text(at, y - 7.0, &reference.label, look)
    });
    let traces: String = graph.lines.iter().map(|line| trace(&plot, graph, line)).collect();
    grid(size, graph, &plot)
        + &band.unwrap_or_default()
        + &reference.unwrap_or_default()
        + &traces
        + &pointer(size, graph, &plot)
}

fn plot(size: Size, graph: &Lines) -> Option<Plot> {
    let lengths = graph.lines.iter().map(|line| line.values.len());
    let points = lengths.min().filter(|points| *points > 0)?;
    let (low, high) = range(graph);
    let (ink, grid, ring) = match graph.look {
        Look::Navy => ("#B4C0D0", "#274362", "var(--navy)"),
        Look::Card => (QUIET.ink, "var(--grid)", "var(--pan)"),
    };
    let scale = Scale {
        low,
        high,
        bottom: size.height - FOOT,
        top: TOP,
    };
    let quiet = Type { ink, ..QUIET };
    let right = size.width - RIGHT;
    Some(Plot {
        scale,
        right,
        points,
        quiet,
        grid,
        ring,
    })
}

/// The lowest and highest values of the axis, with a little air.
fn range(graph: &Lines) -> (f64, f64) {
    let band = graph.band.iter().flat_map(|band| band.high.iter().chain(&band.low));
    let lines = graph.lines.iter().flat_map(|line| &line.values);
    let reference = graph.reference.iter().map(|reference| &reference.at);
    let widen = |(low, high): (f64, f64), value: &f64| (low.min(*value), high.max(*value));
    let (low, high) = lines.chain(band).chain(reference).fold((f64::MAX, f64::MIN), widen);
    // a flat line, such as the first day's, runs through the middle
    let air = if high > low { 0.0 } else { high.abs() * 0.1 };
    let (low, high) = (low - air, high + air);
    let low = if graph.from_zero {
        low.min(0.0) * 1.15
    } else {
        low - (high - low).max(high.abs() * 0.02) * 0.12
    };
    (low, high + (high - low).max(1e-6) * 0.05)
}

fn grid(size: Size, graph: &Lines, plot: &Plot) -> String {
    let count = if size.height < 150.0 { 2 } else { 4 };
    let mut said = String::new();
    let across = ticks(plot.scale.low, plot.scale.high, count).into_iter().map(|value| {
        let y = plot.scale.at(value);
        let line = format!(r#"<path d="M{LEFT} {y:.1}H{:.1}" stroke="{}"/>"#, plot.right, plot.grid);
        // values so close that they read the same are named once
        let name = (graph.short)(value);
        if name == said {
            return line;
        }
        let words = text(plot.right + 8.0, y + 4.0, &name, plot.quiet);
        said = name;
        line + &words
    });
    let mut free_from = f64::MIN;
    let times = graph
        .labels
        .iter()
        .take(plot.points)
        .enumerate()
        .filter_map(|(at, label)| {
            let x = plot.x(at);
            let fits = x >= free_from && (at == 0 || x < plot.right - LABEL / 2.0);
            fits.then(|| {
                free_from = x + LABEL;
                text(x, size.height - 5.0, label, plot.quiet)
            })
        });
    across.chain(times).collect()
}

fn trace(plot: &Plot, graph: &Lines, line: &Line) -> String {
    let points = plot.trace(&line.values);
    let ink = line.ink;
    let floor = plot.scale.at(plot.scale.low.max(0.0).min(plot.scale.high));
    let floor = if plot.scale.low < 0.0 { floor } else { plot.scale.bottom };
    let shade = line.shaded.then(|| {
        let opacity = if graph.look == Look::Navy { 0.16 } else { 0.1 };
        let (from, to) = (points[0].0, points[points.len() - 1].0);
        format!(
            r#"<path d="{}L{to:.1} {floor:.1}L{from:.1} {floor:.1}z" fill="{ink}" opacity="{opacity}"/>"#,
            path(&points)
        )
    });
    let (x, y) = points[points.len() - 1];
    let line = format!(
        r#"<path d="{}" fill="none" stroke="{ink}" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"/><circle cx="{x:.1}" cy="{y:.1}" r="4.5" fill="{ink}" stroke="{}" stroke-width="2"/>"#,
        path(&points),
        plot.ring
    );
    shade.unwrap_or_default() + &line
}

/// The line that follows the pointer, and what the tip says at each point: `tips.js` reads both.
fn pointer(size: Size, graph: &Lines, plot: &Plot) -> String {
    let rows = (0..plot.points).map(|at| {
        let figure = |line: &Line| {
            let value = (graph.exact)(line.values[at]);
            let words = if line.name.is_empty() {
                value
            } else {
                format!("{} {value}", line.name)
            };
            format!("<br>{}", escape(&words))
        };
        let title = graph.labels.get(at).map(|label| escape(label)).unwrap_or_default();
        format!("<b>{title}</b>{}", graph.lines.iter().map(figure).collect::<String>())
    });
    let rows = rows.collect::<Vec<_>>().join("\n");
    format!(
        r#"<path class="cur" stroke="{}" d="" data-t="{TOP}" data-b="{:.1}"/><rect class="hit" x="0" y="0" width="{:.1}" height="{:.1}" fill="transparent" data-l="{LEFT}" data-r="{:.1}" data-rows="{}"/>"#,
        plot.quiet.ink,
        plot.scale.bottom,
        size.width,
        size.height,
        plot.right,
        escape(&rows)
    )
}

impl<'a> Lines<'a> {
    /// Lines on a card, with nothing more. `says` writes a value on the axis, and in the tip.
    #[must_use]
    pub fn new(
        lines: &'a [Line],
        labels: &'a [String],
        says: (&'a (dyn Fn(f64) -> String + 'a), &'a (dyn Fn(f64) -> String + 'a)),
    ) -> Self {
        Self {
            lines,
            labels,
            short: says.0,
            exact: says.1,
            from_zero: false,
            band: None,
            reference: None,
            look: Look::Card,
        }
    }

    /// The space between the first two lines, as a band.
    #[must_use]
    pub fn gap(lines: &[Line]) -> Option<Band> {
        let [high, low, ..] = lines else { return None };
        Some(Band {
            high: high.values.clone(),
            low: low.values.clone(),
        })
    }
}
