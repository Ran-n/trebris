/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:18.371805
+ Revised: 	2026/12/26 21:10:21.478769
*/

//! Where this month's money came from and where it went.

use crate::months::ThisMonth;
use trebris_figures::{ratio, totals};
use trebris_ledger::{Decimal, FlowKind};
use trebris_ui_charts::{Size, Stream, streams};
use trebris_ui_shared::{App, to_float};

/// More streams than this can't be told apart: the smallest go together.
const MOST: usize = 9;

pub(crate) fn draw(app: &App, this: &ThisMonth, size: Size) -> String {
    let (t, says) = (app.texts(), app.says());
    let income = this.flows.iter().filter(|flow| flow.kind == FlowKind::Income);
    let mut sources: Vec<(String, Decimal)> = totals(income, |flow| flow.top.clone())
        .into_iter()
        .map(|total| (app.category(&total.of).1, total.amount))
        .collect();
    let mut ends: Vec<(String, Decimal)> = this
        .spent
        .iter()
        .map(|total| (app.category(&total.of).1, total.amount))
        .collect();
    // a refund larger than the spending beside it would be a stream of less than nothing
    sources.retain(|(_, amount)| *amount > Decimal::ZERO);
    ends.retain(|(_, amount)| *amount > Decimal::ZERO);
    let rest: Decimal = ends.iter().skip(MOST).map(|(_, amount)| *amount).sum();
    ends.truncate(MOST);
    if rest > Decimal::ZERO {
        ends.push((t.step_other.into(), rest));
    }
    let sum = |all: &[(String, Decimal)]| all.iter().map(|(_, amount)| *amount).sum::<Decimal>();
    let kept = sum(&sources) - sum(&ends);
    if kept < Decimal::ZERO {
        sources.push((t.from_savings.into(), -kept));
    }
    let total = sum(&sources);
    let stream = |(name, amount): (String, Decimal), is_mine: bool| Stream {
        name,
        value: to_float(amount),
        short: says.whole(amount),
        rows: vec![says.cents(amount), says.part(ratio(amount, total).unwrap_or_default())],
        is_mine,
    };
    let kept = (kept > Decimal::ZERO).then(|| stream((t.kept.into(), kept), true));
    let ends: Vec<_> = kept
        .into_iter()
        .chain(ends.into_iter().map(|end| stream(end, false)))
        .collect();
    let sources: Vec<_> = sources.into_iter().map(|source| stream(source, true)).collect();
    streams(size, &sources, &ends, &says.whole(total))
}
