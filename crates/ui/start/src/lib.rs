/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:20.545039
+ Revised: 	2026/12/26 23:27:54.180687
*/

//! The first time: the language, the currency, and what is in each account today.

use dioxus::prelude::*;
use trebris_clock::new_id;
use trebris_i18n::Lang;
use trebris_ledger::{AccountKind, Change};
use trebris_records::{CURRENCIES, account, currency, opened, starters};
use trebris_ui_shared::{App, Ask, Failed, Icon, Logo, Nav, Screen, SelectField, TextLine, Typed, icon_of, use_typed};

/// How many accounts can be written down here; more can be made later.
const LINES: usize = 6;

/// A line for an account.
#[derive(Clone, Copy, PartialEq)]
struct Account {
    kind: Signal<AccountKind>,
    name: Typed,
    there_is: Typed,
    is_used: Signal<bool>,
}

fn use_accounts() -> [Account; LINES] {
    std::array::from_fn(|at| Account {
        kind: use_signal(|| {
            [AccountKind::Bank, AccountKind::Savings, AccountKind::Cash]
                .get(at)
                .copied()
                .unwrap_or(AccountKind::Bank)
        }),
        name: use_typed(String::new),
        there_is: use_typed(String::new),
        is_used: use_signal(|| at < 3),
    })
}

/// The first screen of a new ledger.
#[component]
pub fn Start() -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let accounts = use_accounts();
    let mut typing = nav.typing;
    use_effect(move || {
        let is_typed = |line: &Account| !line.name.get().is_empty() || !line.there_is.get().is_empty();
        typing.set(accounts.iter().any(is_typed));
    });
    use_drop(move || typing.set(false));
    let mut code = use_signal(|| "EUR".to_owned());
    let mut why = use_signal(String::new);
    let langs = Lang::ALL
        .map(|lang| (lang.code().to_owned(), lang.name().to_owned()))
        .to_vec();
    let currencies = CURRENCIES
        .map(|(code, name, symbol, _)| (code.to_owned(), format!("{name} ({symbol})")))
        .to_vec();
    let start = move |event: FormEvent| {
        event.prevent_default();
        match begin(&app, &accounts, &code.peek()) {
            Ok(()) => nav.go(Screen::Overview),
            Err(said) => why.set(said),
        }
    };
    let free = accounts.into_iter().find(|line| !(line.is_used)());
    rsx! {
        div { class: "start",
            div { class: "art", {Logo::Named.draw()} }
            div { class: "body",
                form { class: "inner", onsubmit: start,
                    h1 { {t.welcome} }
                    p { class: "mut why", {t.welcome_why} }
                    div { class: "pair",
                        SelectField { label: t.language, choices: langs, value: app.lang().code(), on_choose: move |code: String| app.set_prefs(|prefs| prefs.lang = Some(Lang::of_system(&code))) }
                        SelectField { label: t.main_currency, choices: currencies, value: code(), on_choose: move |chosen| code.set(chosen) }
                    }
                    div { class: "lb", {t.your_accounts} }
                    for (at, line) in accounts.into_iter().enumerate().filter(|(_, line)| (line.is_used)()) {
                        AccountLine { key: "{at}", line }
                    }
                    if let Some(mut line) = free {
                        button { r#type: "button", class: "link", onclick: move |_| line.is_used.set(true), Icon { name: "plus" } {t.another_account} }
                    }
                    Failed { why: why() }
                    button { r#type: "submit", class: "btn", {t.start} }
                    button { r#type: "button", class: "link", onclick: move |_| nav.ask(Ask::Restore), {t.have_backup} }
                }
            }
        }
    }
}

/// What an account is called when nobody names it.
fn usual_name(app: &App, kind: AccountKind) -> &'static str {
    let t = app.texts();
    match kind {
        AccountKind::Savings => t.savings,
        AccountKind::Cash => t.wallet,
        _ => t.current_account,
    }
}

#[component]
fn AccountLine(line: Account) -> Element {
    let app = App::get();
    let t = app.texts();
    let mut is_used = line.is_used;
    let kind = (line.kind)();
    rsx! {
        div { class: "acc-line",
            span { class: "ic", Icon { name: icon_of(kind) } }
            label { class: "field",
                small { {t.name} }
                TextLine { typed: line.name, placeholder: usual_name(&app, kind), maxlength: 60 }
            }
            label { class: "field",
                small { {t.how_much_now} }
                TextLine { typed: line.there_is, placeholder: "0", verbatim: true, "inputmode": "decimal", maxlength: 16 }
            }
            button { r#type: "button", class: "icb", aria_label: t.delete, onclick: move |_| is_used.set(false), Icon { name: "close" } }
        }
    }
}

/// Writes the currency, the accounts and the first categories.
fn begin(app: &App, accounts: &[Account], code: &str) -> Result<(), String> {
    let main = currency(code);
    let id = main.id.clone();
    let mut change = Change::put(main);
    let used: Vec<_> = accounts.iter().filter(|line| *line.is_used.peek()).collect();
    if used.is_empty() {
        return Err(app.texts().need_account_line.into());
    }
    for line in used {
        let kind = *line.kind.peek();
        let name = line.name.peek();
        let name = if name.trim().is_empty() {
            usual_name(app, kind)
        } else {
            &name
        };
        let made = account(&new_id(), kind, name);
        let there_is = app.figure(line.there_is)?.filter(|amount| !amount.is_zero());
        let held = there_is.map(|amount| (made.id.clone(), id.clone(), amount));
        change = change.and(made);
        if let Some(held) = held {
            change = change.and(opened(&new_id(), app.today(), held));
        }
    }
    // a ledger whose accounts were all deleted still has them
    let is_new = app.book().peek().categories().is_empty();
    let first = if is_new {
        starters(app.lang(), new_id)
    } else {
        Vec::new()
    };
    let change = first.into_iter().fold(change, Change::and);
    app.try_change(change)?;
    app.set_prefs(|prefs| code.clone_into(&mut prefs.currency));
    Ok(())
}
