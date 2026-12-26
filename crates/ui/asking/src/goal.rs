/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:16.572349
+ Revised: 	2026/12/26 21:10:19.401136
*/

//! A goal: what to reach, and how much of it.

use dioxus::prelude::*;
use trebris_clock::new_id;
use trebris_ledger::{AccountId, AssetId, AssetKind, Change, Goal, GoalId, GoalKind, Key};
use trebris_ui_shared::{Actions, App, Dialog, Failed, Field, Nav, SelectField, Typed, goal_name, use_typed};

/// The kinds, by the key of the list.
const KINDS: [&str; 5] = ["worth", "saved", "monthly", "runway", "own"];

fn key(kind: &GoalKind) -> (&'static str, String) {
    match kind {
        GoalKind::Worth => ("worth", String::new()),
        GoalKind::Saved(account) => ("saved", account.to_string()),
        GoalKind::KeepMonthly => ("monthly", String::new()),
        GoalKind::Runway => ("runway", String::new()),
        GoalKind::Own(asset) => ("own", asset.to_string()),
    }
}

/// A new goal, or the one called `id`.
#[component]
pub(crate) fn GoalDialog(id: Option<GoalId>) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let kept = use_hook(|| id.as_ref().and_then(|id| app.book().peek().goals().get(id).cloned()));
    let (kind_key, of_key) = kept.as_ref().map_or(("worth", String::new()), |goal| key(&goal.kind));
    let mut kind = use_signal(|| kind_key.to_owned());
    let mut of = use_signal(|| of_key);
    let target = use_typed(|| {
        kept.as_ref()
            .map(|goal| app.marks().exact(goal.target, 8))
            .unwrap_or_default()
    });
    let mut why = use_signal(String::new);
    let names = [t.goal_worth, t.goal_saved, t.goal_monthly, t.goal_runway, t.goal_own];
    let kinds = KINDS
        .iter()
        .zip(names)
        .map(|(key, name)| ((*key).to_owned(), name.to_owned()))
        .collect();
    let choices = choices(&app, &kind.read());
    // the list begins at its first line, and so does the choice
    let first = choices.first().map(|(key, _)| key.clone()).unwrap_or_default();
    let chosen = if of.read().is_empty() { first } else { of() };
    let id = kept.as_ref().map(|goal| goal.id.clone());
    let (row, picked) = (id.clone(), chosen.clone());
    let save = move |()| match make(&app, row.clone(), (kind(), picked.clone()), target) {
        Ok(goal) => match app.try_change(Change::put(goal)) {
            Ok(_) => nav.answered(),
            Err(said) => why.set(said),
        },
        Err(said) => why.set(said),
    };
    rsx! {
        Dialog { title: if id.is_some() { t.goals } else { t.new_goal }, on_save: save,
            div { class: "fields",
                SelectField { label: t.what_it_is, choices: kinds, value: kind(), on_choose: move |key| { kind.set(key); of.set(String::new()); } }
                if !choices.is_empty() {
                    SelectField { label: t.name, choices, value: chosen, on_choose: move |key| of.set(key) }
                }
                Field { label: t.target, typed: target, is_figure: true, starts: true }
            }
            Failed { why: why() }
            Actions { save: t.save,
                if let Some(id) = id {
                    button {
                        r#type: "button",
                        class: "link danger",
                        onclick: move |_| {
                            if let Ok(back) = app.try_change(Change::drop(Key::Goal(id.clone()))) {
                                nav.say_undo(t.deleted, Some(back));
                                nav.answered();
                            }
                        },
                        {t.delete}
                    }
                }
            }
        }
    }
}

/// What a kind of goal can be about: accounts, or things.
fn choices(app: &App, kind: &str) -> Vec<(String, String)> {
    let book = app.book();
    let book = book.read();
    match kind {
        "saved" => app
            .money_accounts()
            .into_iter()
            .map(|a| (a.id.to_string(), a.name))
            .collect(),
        "own" => {
            let things = book.assets().values();
            let things = things.filter(|asset| !matches!(asset.kind, AssetKind::Currency | AssetKind::Metal));
            things.map(|asset| (asset.id.to_string(), asset.name.clone())).collect()
        }
        _ => Vec::new(),
    }
}

fn make(app: &App, id: Option<GoalId>, (kind, of): (String, String), target: Typed) -> Result<Goal, String> {
    let target = app.amount(target)?;
    let of = Some(of).filter(|of| !of.is_empty()).ok_or(app.texts().need_name);
    let kind = match kind.as_str() {
        "saved" => GoalKind::Saved(AccountId::new(of?)),
        "monthly" => GoalKind::KeepMonthly,
        "runway" => GoalKind::Runway,
        "own" => GoalKind::Own(AssetId::new(of?)),
        _ => GoalKind::Worth,
    };
    let mut goal = Goal {
        id: id.unwrap_or_else(|| GoalId::new(new_id())),
        name: String::new(),
        kind,
        target,
        due_on: None,
    };
    goal.name = goal_name(&app.says(), &app.book().peek(), &goal);
    Ok(goal)
}
