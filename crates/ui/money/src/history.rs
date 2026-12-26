/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:18.162905
+ Revised: 	2026/12/26 21:10:20.917637
*/

//! Every movement, with a search and filters.

use crate::accounts::kind_name;
use dioxus::prelude::*;
use trebris_figures::{Total, ratio};
use trebris_ledger::{AccountId, Book, CategoryId, Decimal, Place, TagId};
use trebris_records::{Movement, Sort, balance_of, newest_first};
use trebris_ui_shared::{
    App, Ask, Bar, Bars, Filter, Icon, MoneyPart, Movements, Nav, Panel, Screen, TextLine, icon_of, to_float, use_typed,
};

/// How many movements are drawn at first, and more with each press.
const STEP: usize = 60;

/// The movements a filter lets through.
#[component]
pub(crate) fn History(filter: ReadSignal<Filter>) -> Element {
    let app = App::get();
    let t = app.texts();
    let mut shown = use_signal(|| STEP);
    let found = use_memo(move || found(&app, &app.book().read(), &filter.read()));
    let count = found.read().len();
    let mut lines = found();
    lines.truncate(shown());
    rsx! {
        Filters { filter }
        if let Some(account) = filter.read().account.clone() {
            AccountHead { account }
        }
        div { class: "g",
            Panel { span: 8,
                if lines.is_empty() {
                    p { class: "empty", if app.book().read().events().is_empty() { {t.nothing_yet} } else { {t.nothing_matches} } }
                } else {
                    Movements { movements: lines, days: true }
                }
                if count > shown() {
                    button { r#type: "button", class: "link", onclick: move |_| shown += STEP, {t.show_more} }
                }
            }
            Sums { found }
        }
    }
}

fn found(app: &App, book: &Book, filter: &Filter) -> Vec<Movement> {
    let words = filter.words.trim().to_lowercase();
    let under = |category: &CategoryId, top: &CategoryId| {
        let place = book.categories().get(category).map(|category| &category.place);
        category == top || matches!(place, Some(Place::Under(parent)) if parent == top)
    };
    let says = |movement: &Movement| {
        let (_, top, part) = movement.category().map(|id| app.category(id)).unwrap_or_default();
        let tags = movement.tags.iter().filter_map(|tag| book.tags().get(tag));
        let tags: Vec<_> = tags.map(|tag| tag.name.as_str()).collect();
        let thing = match &movement.sort {
            Sort::Bought(asset) | Sort::Sold(asset) | Sort::Opening(Some(asset)) => book.assets().get(asset),
            _ => None,
        };
        let thing = thing.map(|asset| asset.name.as_str()).unwrap_or_default();
        format!("{} {top} {part} {thing} {}", movement.title, tags.join(" ")).to_lowercase()
    };
    let mut all = newest_first(&app.values(book));
    all.retain(|movement| {
        filter.account.as_ref().is_none_or(|account| movement.touches(account))
            && filter.tag.as_ref().is_none_or(|tag| movement.tags.contains(tag))
            && filter
                .category
                .as_ref()
                .is_none_or(|top| movement.category().is_some_and(|own| under(own, top)))
            && (words.is_empty() || says(movement).contains(&words))
    });
    all
}

#[component]
fn Filters(filter: ReadSignal<Filter>) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let (t, book) = (app.texts(), app.book());
    let words = use_typed(|| filter.peek().words.clone());
    let set = move |change: &dyn Fn(&mut Filter)| {
        let mut fresh = filter.peek().clone();
        change(&mut fresh);
        let mut screen = nav.screen;
        screen.set(Screen::Money(MoneyPart::History(fresh)));
    };
    let some = |text: String| (!text.is_empty()).then_some(text);
    let accounts = book
        .read()
        .accounts()
        .values()
        .map(|a| (a.id.to_string(), a.name.clone()))
        .collect();
    let rows = book.read();
    let tops = rows.categories().values().filter(|c| matches!(c.place, Place::Top(_)));
    let categories = tops.map(|c| (c.id.to_string(), c.name.clone())).collect();
    let tags = book
        .read()
        .tags()
        .values()
        .map(|tag| (tag.id.to_string(), tag.name.clone()))
        .collect();
    let now = filter.read();
    let chosen = |id: Option<String>| id.unwrap_or_default();
    rsx! {
        div { class: "fil",
            label { class: "srch",
                Icon { name: "find" }
                TextLine {
                    typed: words,
                    kind: "search",
                    placeholder: t.search,
                    "aria-label": t.search,
                    on_type: move |text: String| set(&|filter| filter.words.clone_from(&text)),
                }
            }
            Select { all: t.all_accounts, choices: accounts, value: chosen(now.account.as_ref().map(ToString::to_string)), on_choose: move |id| set(&|filter| filter.account = some(String::clone(&id)).map(AccountId::new)) }
            Select { all: t.all_categories, choices: categories, value: chosen(now.category.as_ref().map(ToString::to_string)), on_choose: move |id| set(&|filter| filter.category = some(String::clone(&id)).map(CategoryId::new)) }
            Select { all: t.all_tags, choices: tags, value: chosen(now.tag.as_ref().map(ToString::to_string)), on_choose: move |id| set(&|filter| filter.tag = some(String::clone(&id)).map(TagId::new)) }
        }
    }
}

#[component]
fn Select(
    all: &'static str,
    choices: Vec<(String, String)>,
    value: String,
    on_choose: EventHandler<String>,
) -> Element {
    rsx! {
        label { class: "sel",
            span { class: "vh", {all} }
            select { onchange: move |event| on_choose.call(event.value()),
                option { value: "", selected: value.is_empty(), {all} }
                for (key, name) in choices {
                    option { key: "{key}", value: "{key}", selected: key == value, {name} }
                }
            }
        }
    }
}

/// The account the movements are of, with what is in it.
#[component]
fn AccountHead(account: AccountId) -> Element {
    let (app, nav, book) = (App::get(), Nav::get(), App::get().book());
    let book = book.read();
    let Some(row) = book.accounts().get(&account) else {
        return VNode::empty();
    };
    let balance = balance_of(&book, &account, &app.currency(), app.today());
    rsx! {
        section { class: "p account",
            div { class: "about-row",
                span { class: "ic", Icon { name: icon_of(row.kind) } }
                div { class: "t",
                    h2 { {row.name.clone()} }
                    span { class: "mut sm", {if row.note.is_empty() { kind_name(&app, row.kind).to_owned() } else { row.note.clone() }} }
                }
                div { class: "num", {app.says().cents(balance)} }
                button { r#type: "button", class: "icb", aria_label: app.texts().change, title: app.texts().change, onclick: move |_| nav.ask(Ask::Account(account.clone())), Icon { name: "pen" } }
            }
        }
    }
}

/// What the movements shown add up to.
#[component]
fn Sums(found: ReadSignal<Vec<Movement>>) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let (t, says, found) = (app.texts(), app.says(), found.read());
    let costs = found.iter().filter_map(|movement| movement.cost.as_ref());
    let spent = -costs.clone().map(|(_, amount)| *amount).sum::<Decimal>();
    let received = found
        .iter()
        .filter(|movement| matches!(movement.sort, Sort::Received(_)));
    let received: Decimal = received.map(|movement| movement.amount).sum();
    let mut by_top: std::collections::BTreeMap<CategoryId, Decimal> = std::collections::BTreeMap::new();
    for (category, amount) in costs {
        *by_top.entry(top_of(&app.book().read(), category)).or_default() -= amount;
    }
    let mut totals: Vec<_> = by_top.into_iter().map(|(of, amount)| Total { of, amount }).collect();
    totals.sort_by_key(|total| std::cmp::Reverse(total.amount));
    let count = found.len();
    let title = if count == 1 {
        t.movement.into()
    } else {
        says.fill(t.movements, &[&count.to_string()])
    };
    rsx! {
        Panel { span: 4, class: "side", title,
            div { class: "facts2",
                div { div { class: "mut sm", {t.spent} } div { class: "num", {says.whole(spent)} } }
                div { div { class: "mut sm", {t.received} } div { class: "num", {says.whole(received)} } }
            }
            Bars { bars: bars(&app, &totals, spent), on_press: move |id: String| nav.go(Screen::Money(MoneyPart::Categories(Some(CategoryId::new(id))))) }
        }
    }
}

fn top_of(book: &Book, id: &CategoryId) -> CategoryId {
    match book.categories().get(id).map(|category| &category.place) {
        Some(Place::Under(top)) => top.clone(),
        _ => id.clone(),
    }
}

/// Categories against each other, each with its part of `all`.
pub(crate) fn bars(app: &App, totals: &[Total<CategoryId>], all: Decimal) -> Vec<Bar> {
    let says = app.says();
    let bar = |total: &Total<CategoryId>| {
        let (icon, name, _) = app.category(&total.of);
        Bar {
            key: total.of.to_string(),
            name,
            icon: Some(icon),
            size: to_float(total.amount),
            value: says.whole(total.amount),
            part: ratio(total.amount, all).map(|part| says.part(part)).unwrap_or_default(),
            usual: None,
        }
    };
    totals.iter().map(bar).collect()
}
