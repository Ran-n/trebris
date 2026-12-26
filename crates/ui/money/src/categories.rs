/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:18.105015
+ Revised: 	2026/12/26 21:10:20.866745
*/

//! A year of spending and income by category, and one of them from inside.

use crate::history::bars;
use dioxus::prelude::*;
use trebris_figures::{Flow, Month, Total, flows, inside, month_flows, ratio, totals};
use trebris_ledger::{Book, Category, CategoryId, Decimal, FlowKind, Place};
use trebris_records::newest_first;
use trebris_ui_charts::{Chart, Column, Columns, Size};
use trebris_ui_shared::{App, Ask, Bar, Bars, Filter, Icon, MoneyPart, Movements, Nav, Screen, to_float};

const LATEST: usize = 5;

/// The last twelve months of both kinds.
#[derive(Clone, Debug, PartialEq)]
struct Year {
    flows: Vec<Flow>,
    spending: Vec<Total<CategoryId>>,
    income: Vec<Total<CategoryId>>,
}

impl Year {
    fn of(app: &App, book: &Book) -> Self {
        let months = Month::of(app.today()).back(12);
        let flows = flows(&app.values(book), &(months[0].first()..=app.today()));
        let of = |kind: FlowKind| {
            let mut sums = totals(flows.iter().filter(|flow| flow.kind == kind), |flow| flow.top.clone());
            // the ones nothing went on are there too, to be opened and changed
            let idle = book
                .categories()
                .values()
                .filter(|category| category.place == Place::Top(kind));
            let idle = idle.filter(|category| !sums.iter().any(|total| total.of == category.id));
            let idle: Vec<_> = idle
                .map(|c| Total {
                    of: c.id.clone(),
                    amount: Decimal::ZERO,
                })
                .collect();
            sums.extend(idle);
            sums
        };
        Self {
            spending: of(FlowKind::Spending),
            income: of(FlowKind::Income),
            flows,
        }
    }
}

/// The categories, with one of them open.
#[component]
pub(crate) fn Categories(chosen: ReadSignal<Option<CategoryId>>) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let (t, says, book) = (app.texts(), app.says(), app.book());
    let year = use_memo(move || Year::of(&app, &app.book().read()));
    let sums = year.read();
    let known = chosen
        .read()
        .clone()
        .filter(|id| book.read().categories().contains_key(id));
    let open = known.or_else(|| sums.spending.first().map(|total| total.of.clone()));
    let on_press = move |id: String| nav.go(Screen::Money(MoneyPart::Categories(Some(CategoryId::new(id)))));
    let kinds = [
        (
            FlowKind::Spending,
            &sums.spending,
            t.spending_year.to_owned(),
            "var(--out)",
        ),
        (FlowKind::Income, &sums.income, t.received.to_owned(), "var(--mine)"),
    ];
    let key = open.as_ref().map(ToString::to_string).unwrap_or_default();
    rsx! {
        div { class: "g",
            div { class: "stack w5",
                for (kind, totals, title, ink) in kinds {
                    section { key: "{title}", class: "p",
                        h2 { {title} }
                        div { class: "mut", {says.fill(t.in_all, &[&says.whole(sum(totals))])} }
                        Bars { bars: bars(&app, totals, sum(totals)), ink, chosen: key.clone(), on_press }
                        button { r#type: "button", class: "link", onclick: move |_| nav.ask(Ask::NewCategory(Place::Top(kind))), Icon { name: "plus" } {t.new_category} }
                    }
                }
            }
            if let Some(open) = open {
                div { class: "stack w7",
                    Open { key: "{open}", category: open, year }
                }
            }
        }
    }
}

fn sum(totals: &[Total<CategoryId>]) -> Decimal {
    totals.iter().map(|total| total.amount).sum()
}

/// A category from inside: month by month, its parts, and the latest movements.
#[component]
fn Open(category: CategoryId, year: ReadSignal<Year>) -> Element {
    let (app, nav, book) = (App::get(), Nav::get(), App::get().book());
    let (t, says) = (app.texts(), app.says());
    let row = book.read().categories().get(&category).cloned();
    let Some(row) = row else { return VNode::empty() };
    let all: Decimal = year
        .read()
        .flows
        .iter()
        .filter(|flow| flow.top == category)
        .map(|flow| flow.amount)
        .sum();
    let mut latest = newest_first(&app.values(&book.read()));
    let is_inside = |id: &CategoryId| {
        *id == category
            || book
                .read()
                .categories()
                .get(id)
                .is_some_and(|c| c.place == Place::Under(category.clone()))
    };
    latest.retain(|movement| movement.category().is_some_and(is_inside));
    latest.truncate(LATEST);
    let filter = Filter {
        category: Some(category.clone()),
        ..Filter::default()
    };
    let (pen, under) = (category.clone(), category.clone());
    rsx! {
        section { class: "p",
            div { class: "about-row",
                span { class: "ic", Icon { name: row.icon.clone() } }
                h2 { {row.name.clone()} }
                div {
                    div { class: "num", {says.whole(all)} }
                    div { class: "mut sm v", {says.fill(t.a_month, &[&says.whole(all / Decimal::from(12))])} }
                }
                button { r#type: "button", class: "icb", aria_label: t.change, title: t.change, onclick: move |_| nav.ask(Ask::Category(pen.clone())), Icon { name: "pen" } }
            }
            Chart { height: 180.0, label: row.name.clone(), draw: {
                let category = category.clone();
                move |size| months(&app, &year.read(), &category, size)
            } }
        }
        section { class: "p",
            h2 { {says.fill(t.inside, &[&row.name])} }
            Parts { row: row.clone(), year, all }
            button { r#type: "button", class: "link", onclick: move |_| nav.ask(Ask::NewCategory(Place::Under(under.clone()))), Icon { name: "plus" } {t.new_subcategory} }
        }
        section { class: "p",
            h2 { {says.fill(t.latest_in, &[&row.name])} }
            Movements { movements: latest }
            button { r#type: "button", class: "link", onclick: move |_| nav.go(Screen::Money(MoneyPart::History(filter.clone()))), {t.see_everything} }
        }
    }
}

fn months(app: &App, year: &Year, category: &CategoryId, size: Size) -> String {
    let says = app.says();
    let months = Month::of(app.today()).back(12);
    let own: Vec<_> = year
        .flows
        .iter()
        .filter(|flow| flow.top == *category)
        .cloned()
        .collect();
    let sums = month_flows(&own, &months);
    let column = |(month, sum): (&Month, &trebris_figures::MonthFlow)| {
        let amount = sum.income + sum.spending;
        Column {
            label: says.month_short(*month),
            value: to_float(amount),
            short: String::new(),
            exact: says.cents(amount),
            title: says.month_year(*month),
        }
    };
    let columns: Vec<_> = months.iter().zip(&sums).map(column).collect();
    let lived = columns.iter().skip_while(|column| column.value == 0.0).count();
    let all: f64 = columns.iter().map(|column| column.value).sum();
    #[expect(clippy::cast_precision_loss, reason = "there are twelve")]
    let usual = (lived > 1).then(|| all / lived as f64);
    Columns {
        columns: &columns,
        axis: Some(&|value| says.short(value)),
        usual,
    }
    .draw(size)
}

/// What a category holds. A press changes a part.
#[component]
fn Parts(row: Category, year: ReadSignal<Year>, all: Decimal) -> Element {
    let (app, nav, book) = (App::get(), Nav::get(), App::get().book());
    let (t, says, book) = (app.texts(), app.says(), book.read());
    let sums = inside(&year.read().flows, &row.id);
    let name = |id: &Option<CategoryId>| match id {
        Some(id) => book
            .categories()
            .get(id)
            .map(|part| part.name.clone())
            .unwrap_or_default(),
        None => t.not_sorted.to_owned(),
    };
    let bar = |id: Option<CategoryId>, amount: Decimal| Bar {
        name: name(&id),
        key: id.map(|id| id.to_string()).unwrap_or_default(),
        icon: None,
        size: to_float(amount),
        value: says.whole(amount),
        part: ratio(amount, all).map(|part| says.part(part)).unwrap_or_default(),
        usual: None,
    };
    let idle = book
        .categories()
        .values()
        .filter(|part| part.place == Place::Under(row.id.clone()));
    let idle = idle.filter(|part| !sums.iter().any(|sum| sum.of.as_ref() == Some(&part.id)));
    let idle: Vec<_> = idle.map(|part| bar(Some(part.id.clone()), Decimal::ZERO)).collect();
    let bars: Vec<_> = sums
        .into_iter()
        .map(|sum| bar(sum.of, sum.amount))
        .chain(idle)
        .collect();
    let change = move |id: String| {
        let id = if id.is_empty() {
            row.id.clone()
        } else {
            CategoryId::new(id)
        };
        nav.ask(Ask::Category(id));
    };
    rsx! { Bars { bars, on_press: change } }
}
