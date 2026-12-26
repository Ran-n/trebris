/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:46:40.085188
+ Revised: 	2026/12/26 21:10:20.043458
*/

//! What every graph of bars shares: equal places from left to right, over one foot line.

use crate::Size;
use crate::axis::{Scale, ticks};
use crate::draw::{Anchor, Area, QUIET, Type, text};

pub(super) const FOOT: f64 = 24.0;
const SIDE: f64 = 44.0;

/// Centred quiet words.
pub(super) const MIDDLE: Type = Type {
    anchor: Anchor::Middle,
    size: 12.0,
    ..QUIET
};

/// Equal places for the bars.
#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub scale: Scale,
    /// Where the bars end and the axis begins.
    pub right: f64,
    /// The room of one place.
    pub slot: f64,
    /// The height of the whole graph.
    pub height: f64,
}

impl Frame {
    /// A frame from zero to `most`, with room for an axis on the right.
    pub fn with_axis(size: Size, count: usize, most: f64) -> Self {
        Self::new(size, count, size.width - SIDE).up_to(most, 6.0)
    }

    #[expect(clippy::cast_precision_loss, reason = "a graph has far fewer bars than that")]
    pub fn new(size: Size, count: usize, right: f64) -> Self {
        let scale = Scale {
            low: 0.0,
            high: 1.0,
            bottom: size.height - FOOT,
            top: 0.0,
        };
        Self {
            scale,
            right,
            slot: right / count.max(1) as f64,
            height: size.height,
        }
    }

    pub fn up_to(mut self, most: f64, top: f64) -> Self {
        (self.scale.high, self.scale.top) = (most, top);
        self
    }

    #[expect(clippy::cast_precision_loss, reason = "a graph has far fewer bars than that")]
    pub fn left(self, at: usize) -> f64 {
        at as f64 * self.slot
    }

    pub fn middle(self, at: usize) -> f64 {
        self.left(at) + self.slot / 2.0
    }

    /// The whole place of a bar, which is what can be pointed at.
    pub fn place(self, at: usize) -> Area {
        Area {
            x: self.left(at),
            y: 0.0,
            width: self.slot,
            height: self.scale.bottom,
        }
    }

    /// The place of a bar `width` wide around `middle`, from the foot up to `value`.
    pub fn upright(self, middle: f64, width: f64, value: f64) -> Area {
        let y = self.scale.at(value.max(0.0));
        Area {
            x: middle - width / 2.0,
            y,
            width,
            height: self.scale.bottom - y,
        }
    }

    /// One in how many bars can carry words that need `room`.
    pub fn every(self, room: f64) -> usize {
        (1..100).find(|count| self.left(*count) >= room).unwrap_or(100)
    }

    /// The name under a bar.
    pub fn name(self, at: usize, words: &str) -> String {
        text(self.middle(at), self.height - 6.0, words, MIDDLE)
    }

    /// The lines across and their figures.
    pub fn axis(self, count: u8, short: &dyn Fn(f64) -> String) -> String {
        let right = self.right;
        let line = |value: f64| {
            let y = self.scale.at(value);
            format!(r#"<path d="M0 {y:.1}H{right:.1}" stroke="var(--grid)"/>"#)
                + &text(right + 8.0, y + 4.0, &short(value), QUIET)
        };
        ticks(0.0, self.scale.high, count).into_iter().map(line).collect()
    }
}
