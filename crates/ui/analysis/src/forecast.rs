/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:15.917354
+ Revised: 	2026/12/26 21:10:18.944878
*/

//! When worth would reach a goal if things went on as they are.

use dioxus::prelude::*;
use trebris_figures::{Forecast, Month, MonthFlow, months_until, standings, usual_month};
use trebris_ledger::{Decimal, GoalKind};
use trebris_ui_charts::{Band, Chart, Line, Lines, Reference, Size, lines};
use trebris_ui_shared::{App, Panel, to_decimal, to_float};

/// Growth in percent a year: the edges of the band and the line between them.
const LOW: Decimal = Decimal::ZERO;
const MIDDLE: Decimal = Decimal::from_parts(25, 0, 0, false, 1);
const HIGH: Decimal = Decimal::from_parts(5, 0, 0, false, 0);
/// How far the graph goes: a year beyond the goal, within these.
const SHORTEST: usize = 60;
const LONGEST: usize = 360;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Ahead {
    now: Decimal,
    monthly: Decimal,
    goal: Decimal,
    /// The months until the goal.
    until: Option<usize>,
}

impl Ahead {
    fn of(app: &App) -> Option<Self> {
        let (book, today) = (app.book(), app.today());
        let book = book.read();
        let values = app.values(&book);
        let now = standings(&values, &[today]).first()?.worth();
        let monthly = usual_month(&values, today).map(MonthFlow::kept)?;
        let goals = book.goals().values().filter(|goal| goal.kind == GoalKind::Worth);
        let goal = goals.map(|goal| goal.target).max().unwrap_or_else(|| next_round(now));
        let until = months_until(&Self::grows(now, monthly, MIDDLE), goal);
        Some(Self {
            now,
            monthly,
            goal,
            until,
        })
    }

    fn grows(worth: Decimal, monthly: Decimal, yearly_percent: Decimal) -> Forecast {
        Forecast {
            worth,
            monthly,
            yearly_percent,
        }
    }
}

/// The next figure people celebrate: 10.000, 25.000, 50.000, 100.000 and so on.
fn next_round(now: Decimal) -> Decimal {
    let mut unit = Decimal::from(10_000);
    loop {
        for step in [Decimal::ONE, Decimal::from_parts(25, 0, 0, false, 1), Decimal::from(5)] {
            if unit * step > now {
                return unit * step;
            }
        }
        unit *= Decimal::TEN;
    }
}

#[component]
pub(crate) fn ForecastPanel() -> Element {
    let app = App::get();
    let (t, says) = (app.texts(), app.says());
    let ahead = use_memo(move || Ahead::of(&app));
    let Some(found) = ahead() else {
        return rsx! { Panel { span: 8, title: t.expected, p { class: "empty", {t.too_early} } } };
    };
    let goal = says.whole(found.goal);
    let title = match found.until {
        Some(0) => says.fill(t.reach_done, &[&goal]),
        Some(months) => {
            let month = Month::of(app.today()).plus(i32::try_from(months).unwrap_or_default());
            says.fill(t.reach, &[&goal, &says.month_year(month)])
        }
        None => says.fill(t.reach_never, &[&goal]),
    };
    rsx! {
        Panel { span: 8, title: title.clone(), sub: says.fill(t.reach_why, &[&says.whole(found.monthly)]),
            Chart { height: 250.0, label: title, draw: move |size| draw(&app, found, size) }
        }
    }
}

fn draw(app: &App, ahead: Ahead, size: Size) -> String {
    let (t, says) = (app.texts(), app.says());
    let months = ahead
        .until
        .map_or(SHORTEST, |until| until + 12)
        .clamp(SHORTEST, LONGEST);
    let line = |percent: Decimal| -> Vec<f64> {
        let forecast = Ahead::grows(ahead.now, ahead.monthly, percent);
        forecast.months(months).into_iter().map(to_float).collect()
    };
    let middle = Line {
        name: t.expected.into(),
        values: line(MIDDLE),
        ink: "var(--mine)",
        shaded: false,
    };
    let first = Month::of(app.today());
    let labels: Vec<_> = (0..=months)
        .filter_map(|at| i32::try_from(at).ok())
        .map(|at| says.month_year(first.plus(at)))
        .collect();
    lines(
        size,
        &Lines {
            band: Some(Band {
                high: line(HIGH),
                low: line(LOW),
            }),
            reference: Some(Reference {
                at: to_float(ahead.goal),
                label: says.fill(t.goal, &[&says.whole(ahead.goal)]),
            }),
            ..Lines::new(
                &[middle],
                &labels,
                (&|value| says.short(value), &|value| says.whole(to_decimal(value))),
            )
        },
    )
}

#[cfg(test)]
mod tests {
    use super::next_round;
    use trebris_ledger::Decimal;

    #[test]
    fn the_next_goal_is_a_round_one_above() {
        let next = |now: i64| next_round(Decimal::from(now));
        assert_eq!(
            [next(-500), next(0), next(10_000)].map(|goal| goal.to_string()),
            ["10000", "10000", "25000.0"]
        );
        assert_eq!(
            [next(237_173), next(999_999)],
            [Decimal::from(250_000), Decimal::from(1_000_000)]
        );
    }
}
