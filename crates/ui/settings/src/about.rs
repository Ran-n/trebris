/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 23:00:52.480493
+ Revised: 	2026/12/26 23:27:53.977311
*/

//! Who made the app, under what terms, and where to find the rest.

use dioxus::prelude::*;
use trebris_ui_shared::{App, Logo, Panel, save_file};

const BREREN: Asset = asset!("/assets/breren-logo.svg");
const SOURCE: &str = "https://github.com/Ran-n/trebris";
const CONTACT: &str = "mailto:ran.hash@proton.me";
/// The licences of the crates and the typeface inside the app; `packaging/licences/make.sh` writes it.
const THIRD_PARTY: &str = include_str!("../assets/third-party-licences.txt");

/// The About section.
#[component]
pub(crate) fn About() -> Element {
    let app = App::get();
    let t = app.texts();
    let mut saved = use_signal(String::new);
    let third_party = move |_| async move {
        saved.set(match save_file("trebris-licences.txt", THIRD_PARTY).await {
            Some(place) => app.says().fill(t.file_saved, &[&place]),
            None => t.backup_failed.into(),
        });
    };
    let made = option_env!("TREBRIS_RELEASE_TARGET").unwrap_or(t.from_source);
    let page = |path: &str| format!("{SOURCE}/{path}");
    let links = [
        ("PayBack License v2.1", page("blob/main/LICENSE")),
        (t.source_code, SOURCE.to_owned()),
        (t.releases, page("releases")),
        (t.changelog, page("blob/main/CHANGELOG.md")),
        (t.report, page("issues")),
    ];
    rsx! {
        Panel { span: 12, title: t.about,
            div { class: "made",
                {Logo::Door.draw()}
                b { {t.welcome} }
            }
            p { class: "about", {t.about_private} }
            p { class: "about mut", {t.about_name} }
            div { class: "made",
                a { href: "https://breren.com", target: "_blank", aria_label: "Breren", img { src: BREREN, alt: "" } }
                div {
                    a { href: CONTACT, target: "_blank", b { {t.made_by} } }
                    div { class: "mut sm", "Breren · Trebris " {env!("CARGO_PKG_VERSION")} " · {made}" }
                }
            }
            div { class: "links",
                for (name, address) in links {
                    a { key: "{address}", href: "{address}", target: "_blank", {name} }
                }
                button { r#type: "button", onclick: third_party, {t.third_party} }
            }
            if !saved.read().is_empty() {
                p { class: "mut sm", role: "status", {saved} }
            }
        }
    }
}
