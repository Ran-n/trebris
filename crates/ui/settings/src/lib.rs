/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:19.425043
+ Revised: 	2026/12/26 21:10:22.199097
*/

//! The settings of this device, the backup, and what Trebris is.

use dioxus::prelude::*;
use trebris_i18n::{Lang, Marks};
use trebris_ledger::{AssetKind, Date};
use trebris_ui_shared::{App, Ask, Head, Icon, Line, Nav, Panel, SelectField, Theme, open_page};

const SOURCE: &str = "https://github.com/Ran-n/trebris";
const LICENSE: &str = "https://github.com/Ran-n/trebris/blob/main/LICENSE";

/// The screen about the person and their app.
#[component]
pub fn Settings() -> Element {
    let app = App::get();
    let t = app.texts();
    rsx! {
        Head { title: t.you }
        div { class: "g",
            Data {}
            Looks {}
            Panel { span: 12, title: t.about,
                p { class: "about", {t.about_private} }
                p { class: "about mut", {t.about_name} }
                div { class: "list",
                    div { class: "row", Line { name: t.version, value: env!("CARGO_PKG_VERSION") } }
                    button { r#type: "button", class: "row", onclick: |_| open_page(LICENSE), Line { name: t.license, value: "PayBack License v2.1" } }
                    button { r#type: "button", class: "row", onclick: |_| open_page(SOURCE), Line { name: t.source_code, value: "github.com/Ran-n/trebris" } }
                }
            }
        }
    }
}

#[component]
fn Data() -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let (t, says) = (app.texts(), app.says());
    let last = app.prefs().read().backed_up_on.parse::<Date>();
    let last = last.map_or_else(|_| t.never_saved.into(), |on| says.short_day(on, app.today()));
    rsx! {
        Panel { span: 6, title: t.your_data,
            div { class: "list",
                div { class: "row", Line { name: t.backup, sub: t.backup_why, value: last } }
            }
            button { r#type: "button", class: "link", onclick: move |_| nav.ask(Ask::Backup), Icon { name: "file" } {t.backup_make} }
        }
    }
}

#[component]
fn Looks() -> Element {
    let app = App::get();
    let (t, prefs) = (app.texts(), app.prefs());
    let langs = Lang::ALL
        .map(|lang| (lang.code().to_owned(), lang.name().to_owned()))
        .to_vec();
    let themes = [
        ("system", t.theme_system),
        ("light", t.theme_light),
        ("dark", t.theme_dark),
    ];
    let themes = themes.map(|(key, name)| (key.to_owned(), name.to_owned())).to_vec();
    let theme = match prefs.read().theme {
        Theme::System => "system",
        Theme::Light => "light",
        Theme::Dark => "dark",
    };
    let marks = vec![
        ("comma".to_owned(), "1.234,56".to_owned()),
        ("point".to_owned(), "1,234.56".to_owned()),
    ];
    let mark = if app.marks() == Marks::Comma { "comma" } else { "point" };
    let choose_theme = move |key: String| {
        let theme = match key.as_str() {
            "light" => Theme::Light,
            "dark" => Theme::Dark,
            _ => Theme::System,
        };
        app.set_prefs(|prefs| prefs.theme = theme);
    };
    let choose_marks = move |key: String| {
        let marks = if key == "point" { Marks::Point } else { Marks::Comma };
        app.set_prefs(|prefs| prefs.marks = Some(marks));
    };
    rsx! {
        Panel { span: 6, title: t.settings,
            div { class: "fields settings",
                SelectField { label: t.language, choices: langs, value: app.lang().code(), on_choose: move |code: String| app.set_prefs(|prefs| prefs.lang = Some(Lang::of_system(&code))) }
                SelectField { label: t.number_marks, choices: marks, value: mark, on_choose: choose_marks }
                SelectField { label: t.theme, choices: themes, value: theme, on_choose: choose_theme }
                Currency {}
            }
        }
    }
}

/// The main currency, to choose from when the ledger has more than one.
#[component]
fn Currency() -> Element {
    let app = App::get();
    let book = app.book();
    let rows = book.read();
    let choices = rows.assets().values().filter(|asset| asset.kind == AssetKind::Currency);
    let choices = choices.map(|asset| (asset.id.to_string(), format!("{} ({})", asset.name, asset.symbol)));
    let choices: Vec<_> = choices.collect();
    rsx! {
        if choices.len() > 1 {
            SelectField { label: app.texts().main_currency, choices, value: app.currency().to_string(), on_choose: move |id| app.set_prefs(|prefs| prefs.currency = id) }
        }
    }
}
