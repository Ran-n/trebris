/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:16.354698
+ Revised: 	2026/12/26 21:10:19.253852
*/

//! Saving a backup, and the code that opens it.

use dioxus::prelude::*;
use trebris_backup::{Code, make};
use trebris_storage::{backup_code, keep_backup_code};
use trebris_ui_shared::{Actions, App, Dialog, Failed, Icon, Nav, copy, save_file};

/// Whether the person has the code from an earlier backup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Knows {
    New,
    Already,
}

/// The backup dialog. The code stays the same for every backup of this device; it is new only the first time.
#[component]
pub(crate) fn BackupDialog() -> Element {
    let app = App::get();
    let t = app.texts();
    let code = use_resource(|| async {
        match backup_code().await {
            Ok(Some(code)) => Some((code, Knows::Already)),
            Ok(None) => Code::random().map(|code| (code, Knows::New)),
            Err(err) => {
                tracing::error!(%err, "the backup code can't be read");
                None
            }
        }
    });
    let found = code.read().clone();
    match found {
        Some(Some((code, is_known))) => rsx! { Known { code, is_known } },
        Some(None) => rsx! { Dialog { title: t.backup, on_save: |()| {}, Failed { why: t.backup_failed } } },
        None => VNode::empty(),
    }
}

#[component]
fn Known(code: Code, is_known: Knows) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let mut is_kept = use_signal(|| is_known == Knows::Already);
    let mut why = use_signal(String::new);
    let (groups, words) = (code.groups(), code.to_string());
    let save = move |()| {
        let code = code.clone();
        if !is_kept() {
            why.set(t.code_title.into());
            return;
        }
        spawn(async move {
            match write(&app, &code).await {
                Some(place) => {
                    nav.say(app.says().fill(t.backup_saved, &[&place]));
                    nav.answered();
                }
                None => why.set(t.backup_failed.into()),
            }
        });
    };
    rsx! {
        Dialog { title: t.backup, on_save: save,
            h3 { {t.code_title} }
            p { class: "mut", {t.code_why} }
            div { class: "code",
                for (at, group) in groups.into_iter().enumerate() {
                    span { key: "{at}", {group} }
                }
            }
            button {
                r#type: "button",
                class: "link",
                onclick: move |_| {
                    copy(&words);
                    nav.say(t.copied);
                },
                Icon { name: "copy" }
                {t.copy}
            }
            if is_known == Knows::New {
                label { class: "check",
                    input { r#type: "checkbox", checked: is_kept(), onchange: move |event| is_kept.set(event.checked()) }
                    {t.code_kept}
                }
            }
            Failed { why: why() }
            Actions { save: t.backup_make }
        }
    }
}

/// Keeps the code, writes the file, and answers where it is.
async fn write(app: &App, code: &Code) -> Option<String> {
    let file = make(code, &app.lines()).ok()?;
    let today = app.today();
    let place = save_file(&format!("trebris-{today}.txt"), &file).await?;
    if let Err(err) = keep_backup_code(code).await {
        // the person has it written down, and the next backup only gets a new one
        tracing::error!(%err, "the backup code could not be kept");
    }
    app.set_prefs(|prefs| prefs.backed_up_on = today.to_string());
    Some(place)
}
