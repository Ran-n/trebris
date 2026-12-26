/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:18.806333
+ Revised: 	2026/12/26 21:10:21.783114
*/

//! The figures of the overview.

use trebris_figures::{
    Class, Month, MonthFlow, Step, StepKind, beginning, flows, month_flows, ratio, runway, standings, steps,
};
use trebris_ledger::{Book, Date, Decimal};
use trebris_ui_charts::{Column, Pair};
use trebris_ui_shared::{App, Bar, class_icon, class_name, step_name, to_float};

/// What the overview says.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Sums {
    /// Owned minus owed, today.
    pub worth: Decimal,
    /// The same at the start of the year, or when the ledger began if that was later.
    pub before: Decimal,
    /// When the ledger began.
    pub begins: Date,
    /// Whether the year is compared from its first day.
    pub is_whole_year: bool,
    /// Whether anything is owed.
    pub owes: bool,
    /// What each group is worth.
    pub classes: Vec<(Class, Decimal)>,
    /// What moved worth since `before`.
    pub steps: Vec<Step>,
    /// What came in and went out since then.
    pub year: MonthFlow,
    /// The months one could live on the money there is.
    pub runway: Option<Decimal>,
}

impl Sums {
    pub fn of(app: &App, book: &Book) -> Self {
        let (values, today) = (app.values(book), app.today());
        let begins = beginning(book).unwrap_or(today);
        let last_year = Date::constant(today.year() - 1, 12, 31);
        let from = last_year.max(begins).min(today);
        let both = standings(&values, &[from, today]);
        let mut classes: Vec<_> = both[1].classes.clone().into_iter().collect();
        classes.sort_by_key(|(_, worth)| std::cmp::Reverse(*worth));
        let days = Date::constant(today.year(), 1, 1)..=today;
        let months = Month::of(today).back(i32::from(today.month()));
        let year = month_flows(&flows(&values, &days), &months);
        let add = |sum: MonthFlow, month: MonthFlow| MonthFlow {
            income: sum.income + month.income,
            spending: sum.spending + month.spending,
        };
        Self {
            worth: both[1].worth(),
            before: both[0].worth(),
            begins,
            is_whole_year: begins <= last_year,
            owes: !both[1].owed.is_zero(),
            classes,
            steps: steps(&values, from, today),
            year: year.into_iter().fold(MonthFlow::default(), add),
            runway: runway(&values, today),
        }
    }

    /// What was there already and got written down since `before`.
    pub fn written(&self) -> Decimal {
        let written = self.steps.iter().filter(|step| step.kind == StepKind::Written);
        written.map(|step| step.amount).sum()
    }
}

/// The start, each reason, and today.
pub(crate) fn columns(app: &App, sums: &Sums) -> Vec<Column> {
    let (t, says) = (app.texts(), app.says());
    let total = |label: &str, amount: Decimal| Column {
        label: label.into(),
        value: to_float(amount),
        short: says.short(to_float(amount)),
        exact: says.whole(amount),
        title: String::new(),
    };
    let step = |step: &Step| {
        let value = to_float(step.amount);
        let sign = if value > 0.0 { "+" } else { "" };
        Column {
            label: step_name(t, step.kind).into(),
            value,
            short: format!("{sign}{}", says.short(value)),
            exact: says.signed(step.amount),
            title: String::new(),
        }
    };
    let first = [total(t.step_start, sums.before)];
    let steps = sums.steps.iter().map(step);
    first
        .into_iter()
        .chain(steps)
        .chain([total(t.today, sums.worth)])
        .collect()
}

/// What each group is worth, against all of them.
pub(crate) fn places(app: &App, sums: &Sums) -> Vec<Bar> {
    let (t, says) = (app.texts(), app.says());
    let bar = |(class, worth): &(Class, Decimal)| Bar {
        key: if *class == Class::Money {
            "money".into()
        } else {
            format!("{class:?}")
        },
        name: class_name(t, *class).into(),
        icon: Some(class_icon(*class).into()),
        size: to_float(*worth),
        value: says.whole(*worth),
        part: ratio(*worth, sums.worth)
            .filter(|_| sums.worth > Decimal::ZERO)
            .map(|part| says.part(part))
            .unwrap_or_default(),
        usual: None,
    };
    sums.classes.iter().map(bar).collect()
}

/// Up to three things worth knowing: a figure and what it is.
pub(crate) fn facts(app: &App, sums: &Sums) -> Vec<(String, &'static str)> {
    let (t, says) = (app.texts(), app.says());
    let property = sums.classes.iter().find(|(class, _)| *class == Class::Property);
    let property = property.and_then(|(_, worth)| ratio(*worth, sums.worth));
    let property = property.filter(|part| *part > Decimal::ZERO);
    let kept = ratio(sums.year.kept(), sums.year.income);
    let facts = [
        property.map(|part| (says.part(part), t.fact_property)),
        sums.runway.map(|months| (says.marks.number(months, 1), t.fact_runway)),
        kept.map(|part| (says.part(part), t.fact_kept)),
    ];
    let facts: Vec<_> = facts.into_iter().flatten().collect();
    if facts.is_empty() {
        vec![(String::new(), t.too_early)]
    } else {
        facts
    }
}

/// What came in and went out in each of the last twelve months.
pub(crate) fn twelve_months(app: &App, book: &Book) -> Vec<Pair> {
    let (t, says) = (app.texts(), app.says());
    let months = Month::of(app.today()).back(12);
    let days = months[0].first()..=app.today();
    let sums = month_flows(&flows(&app.values(book), &days), &months);
    let pair = |(month, sum): (&Month, &MonthFlow)| Pair {
        label: says.month_short(*month),
        mine: to_float(sum.income),
        out: to_float(sum.spending),
        title: says.month_year(*month),
        rows: vec![
            format!("{} {}", t.came_in, says.whole(sum.income)),
            format!("{} {}", t.went_out, says.whole(sum.spending)),
            format!("{} {}", t.kept, says.whole(sum.kept())),
        ],
    };
    months.iter().zip(&sums).map(pair).collect()
}
