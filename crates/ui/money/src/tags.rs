/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:18.498861
+ Revised: 	2026/12/26 21:10:21.578630
*/

//! What each tag cost, whatever the category.

use crate::history::bars;
use dioxus::prelude::*;
use std::collections::BTreeMap;
use trebris_figures::{Flow, Month, by_category, by_day, of_tag};
use trebris_ledger::{Book, CategoryId, Date, Decimal, FlowKind, TagId};
use trebris_records::{Movement, newest_first};
use trebris_ui_charts::{Chart, Column, Columns, Size};
use trebris_ui_shared::{App, Ask, Bars, Filter, Icon, MoneyPart, Movements, Nav, Panel, Screen, to_float};

/// The most columns drawn one by one.
const COLUMNS: usize = 31;
/// The longest a trip lasts, in days: what goes on for longer is drawn by months.
const TRIP: i32 = 30;
/// The payments shown before asking for the rest.
const SHOWN: usize = 12;

/// The tags, with one of them open: the one used last when nobody chose.
#[component]
pub(crate) fn Tags(chosen: ReadSignal<Option<TagId>>) -> Element {
    let (app, nav, book) = (App::get(), Nav::get(), App::get().book());
    let (t, says) = (app.texts(), app.says());
    let costs = use_memo(move || costs(&app, &app.book().read()));
    let known = chosen.read().clone().filter(|id| book.read().tags().contains_key(id));
    let open = known.or_else(|| costs.read().first().map(|(id, _, _)| id.clone()));
    rsx! {
        div { class: "tl",
            for (id, name, cost) in costs() {
                button {
                    key: "{id}",
                    r#type: "button",
                    class: if open.as_ref() == Some(&id) { "on" },
                    aria_pressed: open.as_ref() == Some(&id),
                    onclick: move |_| nav.go(Screen::Money(MoneyPart::Tags(Some(id.clone())))),
                    Icon { name: "tag" }
                    span { b { {name} } span { {says.whole(cost)} } }
                }
            }
            button { r#type: "button", onclick: move |_| nav.ask(Ask::NewTag), Icon { name: "plus" } span { b { {t.new_tag} } } }
        }
        if let Some(open) = open {
            Open { key: "{open}", tag: open }
        } else {
            section { class: "p", p { class: "empty", {t.tags_empty} } }
        }
    }
}

/// Every tag with its name and what was spent under it, the one used last first.
fn costs(app: &App, book: &Book) -> Vec<(TagId, String, Decimal)> {
    let mut used: BTreeMap<TagId, (Date, Decimal)> = BTreeMap::new();
    for movement in newest_first(&app.values(book)) {
        for tag in &movement.tags {
            let entry = used.entry(tag.clone()).or_insert((movement.on, Decimal::ZERO));
            if matches!(movement.sort, trebris_records::Sort::Spent(_)) {
                entry.1 -= movement.amount;
            }
        }
    }
    let mut tags: Vec<_> = book
        .tags()
        .values()
        .map(|tag| (tag, used.get(&tag.id).copied()))
        .collect();
    tags.sort_by(|a, b| {
        b.1.map(|used| used.0)
            .cmp(&a.1.map(|used| used.0))
            .then(a.0.name.cmp(&b.0.name))
    });
    let cost = |used: Option<(_, Decimal)>| used.map(|used| used.1).unwrap_or_default();
    tags.into_iter()
        .map(|(tag, used)| (tag.id.clone(), tag.name.clone(), cost(used)))
        .collect()
}

#[component]
fn Open(tag: TagId) -> Element {
    let (app, nav, book) = (App::get(), Nav::get(), App::get().book());
    let t = app.texts();
    let of = tag.clone();
    let flows = use_memo(move || {
        let mut flows = of_tag(&app.values(&app.book().read()), &of);
        flows.retain(|flow| flow.kind == FlowKind::Spending);
        flows
    });
    let mut movements = newest_first(&app.values(&book.read()));
    movements.retain(|movement| movement.tags.contains(&tag));
    let all: Decimal = flows.read().iter().map(|flow| flow.amount).sum();
    let by = by_category(&flows.read());
    let open = move |id: String| nav.go(Screen::Money(MoneyPart::Categories(Some(CategoryId::new(id)))));
    let title = if is_long(&by_day(&flows.read())) {
        t.month_by_month
    } else {
        t.day_by_day
    };
    let (first, has_more) = (
        movements.iter().take(SHOWN).cloned().collect::<Vec<_>>(),
        movements.len() > SHOWN,
    );
    let rest = Filter {
        tag: Some(tag.clone()),
        ..Filter::default()
    };
    rsx! {
        div { class: "g",
            Cost { tag: tag.clone(), flows, movements: movements.clone() }
            Panel { span: 8, title,
                if flows.read().is_empty() {
                    p { class: "empty", {t.tag_empty} }
                } else {
                    Chart { height: 210.0, label: title, draw: move |size| over_time(&app, &flows.read(), size) }
                }
            }
            if !movements.is_empty() {
                Panel { span: 5, class: "short", title: t.went_on, Bars { bars: bars(&app, &by, all), on_press: open } }
                Panel { span: 7, title: t.every_payment,
                    Movements { movements: first, hidden: tag }
                    if has_more {
                        button { r#type: "button", class: "link", onclick: move |_| nav.go(Screen::Money(MoneyPart::History(rest.clone()))), {t.see_everything} }
                    }
                }
            }
        }
    }
}

/// What it cost, and a few figures more.
#[component]
fn Cost(tag: TagId, flows: ReadSignal<Vec<Flow>>, movements: Vec<Movement>) -> Element {
    let (app, nav, book) = (App::get(), Nav::get(), App::get().book());
    let (t, says) = (app.texts(), app.says());
    let name = book
        .read()
        .tags()
        .get(&tag)
        .map(|tag| tag.name.clone())
        .unwrap_or_default();
    let flows = flows.read();
    let all: Decimal = flows.iter().map(|flow| flow.amount).sum();
    let biggest = flows.iter().map(|flow| flow.amount).max();
    let rows = [
        (t.payments, movements.len().to_string()),
        (t.days_spending, by_day(&flows).len().to_string()),
        (
            t.biggest,
            biggest.map_or_else(|| "–".into(), |amount| says.cents(amount)),
        ),
    ];
    rsx! {
        section { class: "p navy w4",
            div { class: "about-row",
                div { class: "mut t", {says.fill(t.cost_you, &[&name])} }
                button { r#type: "button", aria_label: t.change, title: t.change, onclick: move |_| nav.ask(Ask::Tag(tag.clone())), Icon { name: "pen" } }
            }
            div { class: "num cost", {says.whole(all)} }
            for (name, value) in rows {
                div { key: "{name}", class: "row", div { class: "t mut", {name} } b { class: "v", {value} } }
            }
        }
    }
}

type Days = [(Date, Decimal)];

fn is_long(days: &Days) -> bool {
    let ends = days.first().zip(days.last());
    ends.is_some_and(|((first, _), (last, _))| (*last - *first).get_days() > TRIP)
}

/// What was spent each day of a trip, or each month of something that goes on.
fn over_time(app: &App, flows: &[Flow], size: Size) -> String {
    let (says, today) = (app.says(), app.today());
    let days = by_day(flows);
    let column = |label: String, title: String, amount: Decimal| Column {
        label,
        value: to_float(amount),
        short: says.marks.number(amount, 0),
        exact: says.cents(amount),
        title,
    };
    let columns: Vec<_> = if is_long(&days) {
        let of = |month: Month| -> Decimal {
            let inside = days.iter().filter(|(on, _)| Month::of(*on) == month);
            inside.map(|(_, amount)| *amount).sum()
        };
        let (first, last) = (Month::of(days[0].0), Month::of(days[days.len() - 1].0));
        let months = last.back(first.until(last) + 1);
        let named = |month: Month| column(says.month_short(month), says.month_year(month), of(month));
        months.into_iter().map(named).collect()
    } else {
        let named =
            |(on, amount): &(Date, Decimal)| column(says.short_day(*on, *on), says.short_day(*on, today), *amount);
        days.iter().map(named).collect()
    };
    let last = columns.len().saturating_sub(COLUMNS);
    Columns {
        columns: &columns[last..],
        axis: None,
        usual: None,
    }
    .draw(size)
}
