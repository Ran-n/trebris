/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:17.067534
+ Revised: 	2026/12/26 21:10:19.674066
*/

//! Going on from a backup.

use dioxus::prelude::*;
use trebris_backup::{BackupError, Code, check, open};
use trebris_storage::keep_backup_code;
use trebris_ui_shared::{Actions, App, Dialog, Failed, Field, Icon, Nav, Opening, read_file, use_typed};

#[component]
pub(crate) fn RestoreDialog() -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let mut file = use_signal(String::new);
    let typed = use_typed(String::new);
    let mut why = use_signal(String::new);
    let choose = move |_| {
        spawn(async move {
            let Some(text) = read_file().await else { return };
            match check(&text) {
                Ok(()) => {
                    why.set(String::new());
                    file.set(text);
                }
                Err(err) => why.set(said(&app, err)),
            }
        });
    };
    let mut is_busy = use_signal(|| false);
    let restore = move || async move {
        let code = Code::read(&typed.peek()).map_err(|_| t.code_typo.to_owned())?;
        let lines = open(&code, &file.peek()).map_err(|err| said(&app, err))?;
        app.restore(lines).await.map_err(|trouble| match trouble {
            Opening::Newer => t.newer.to_owned(),
            _ => t.restore_failed.to_owned(),
        })?;
        Ok::<_, String>(code)
    };
    let save = move |()| {
        if is_busy.replace(true) {
            return;
        }
        spawn(async move {
            match restore().await {
                Ok(code) => {
                    nav.say(t.restored);
                    nav.answered();
                    dioxus::core::spawn_forever(async move {
                        if let Err(err) = keep_backup_code(&code).await {
                            tracing::error!(%err, "the backup code could not be kept");
                        }
                    });
                }
                Err(said) => why.set(said),
            }
            is_busy.set(false);
        });
    };
    let has_file = !file.read().is_empty();
    rsx! {
        Dialog { title: t.backup_open, on_save: save,
            div { class: "fields",
                button { r#type: "button", class: if has_file { "field chosen" } else { "field" }, onclick: choose,
                    small { {t.backup} }
                    span { class: "gold pick-file", Icon { name: "file" } {if has_file { t.file_chosen } else { t.choose_file }} }
                }
                if has_file {
                    Field { label: t.code, typed, is_code: true, starts: true }
                }
            }
            Failed { why: why() }
            if has_file {
                Actions { save: t.backup_open }
            }
        }
    }
}

fn said(app: &App, err: BackupError) -> String {
    let t = app.texts();
    let said = match err {
        BackupError::WrongCode => t.code_wrong,
        BackupError::Newer => t.newer,
        BackupError::NotABackup | BackupError::NoRandom => t.file_wrong,
    };
    said.into()
}
