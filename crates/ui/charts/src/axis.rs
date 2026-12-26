/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:44:38.423916
+ Revised: 	2026/12/26 21:10:19.882139
*/

//! Round steps for an axis.

/// Round values between `low` and `high`, about `count` of them.
pub(crate) fn ticks(low: f64, high: f64, count: u8) -> Vec<f64> {
    let rough = (high - low) / f64::from(count.max(1));
    if !rough.is_finite() || rough <= 0.0 {
        return Vec::new();
    }
    let power = 10_f64.powf(rough.log10().floor());
    let round = [1.0, 2.0, 2.5, 5.0, 10.0].map(|step| step * power);
    let step = round.into_iter().find(|step| *step >= rough).unwrap_or(rough);
    let first = (low / step).ceil();
    (0..=u32::from(count) * 3)
        .map(|at| (first + f64::from(at)) * step)
        .take_while(|value| *value <= high + step * 1e-9)
        .collect()
}

/// A straight scale from values to pixels.
#[derive(Clone, Copy)]
pub(crate) struct Scale {
    pub low: f64,
    pub high: f64,
    pub bottom: f64,
    pub top: f64,
}

impl Scale {
    pub(crate) fn at(self, value: f64) -> f64 {
        let span = self.high - self.low;
        let part = if span > 0.0 { (value - self.low) / span } else { 0.0 };
        self.bottom - (self.bottom - self.top) * part
    }
}

#[cfg(test)]
mod tests {
    use super::ticks;

    #[test]
    fn steps_are_round_and_inside() {
        assert_eq!(ticks(0.0, 3_700.0, 4), [0.0, 1_000.0, 2_000.0, 3_000.0]);
        assert_eq!(ticks(140_000.0, 240_000.0, 2), [150_000.0, 200_000.0]);
        assert_eq!(ticks(-0.1, 0.4, 4), [0.0, 0.2, 0.4]);
        assert!(ticks(5.0, 5.0, 4).is_empty());
    }
}
