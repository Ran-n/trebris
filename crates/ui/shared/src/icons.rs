/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:19.566000
+ Revised: 	2026/12/27 02:08:23.066077
*/

//! The icons, drawn as lines of 24 by 24.

use dioxus::prelude::*;

/// The icons a category can have.
pub const FOR_CATEGORIES: [&str; 24] = [
    "bolt", "cart", "mask", "plane", "car", "heart", "bag", "home", "money", "pct", "gift", "book", "phone", "paw",
    "child", "tools", "cup", "bus", "shirt", "leaf", "bank", "pig", "card", "up",
];

/// Draws the icon `name`; a bag when there is none called so.
#[component]
pub fn Icon(#[props(into)] name: String) -> Element {
    rsx! {
        svg { class: "i", view_box: "0 0 24 24", "aria-hidden": "true", dangerous_inner_html: lines(&name) }
    }
}

fn lines(name: &str) -> &'static str {
    ICONS
        .iter()
        .find(|(known, _)| *known == name)
        .map_or(BAG, |(_, lines)| lines)
}

const BAG: &str = r#"<path d="M5 8h14l1 12H4zM9 8a3 3 0 0 1 6 0"/>"#;

const ICONS: &[(&str, &str)] = &[
    ("ana", r#"<path d="M4 4v16h16M8 15v-4M12 15V7M16 15v-6"/>"#),
    ("arrow", r#"<path d="M5 12h14M13 6l6 6-6 6"/>"#),
    ("back", r#"<path d="M15 5l-7 7 7 7"/>"#),
    (
        "bank",
        r#"<path d="M3 9l9-5 9 5zM5 9v8M10 9v8M14 9v8M19 9v8M3 20h18"/>"#,
    ),
    ("bar", r#"<path d="M7 8h10l3.500 9h-17z"/><path d="M9.500 12.500h5"/>"#),
    ("bolt", r#"<path d="M13 3 5 14h6l-1 7 8-11h-6z"/>"#),
    (
        "book",
        r#"<path d="M12 6c-2-1.500-4.500-2-8-2v14c3.500 0 6 .5 8 2 2-1.500 4.500-2 8-2V4c-3.500 0-6 .5-8 2zM12 6v14"/>"#,
    ),
    (
        "bus",
        r#"<rect x="5" y="4" width="14" height="13" rx="2.500"/><path d="M5 11h14M8 17v2.500M16 17v2.500"/><path d="M8.500 14h.1M15.500 14h.1"/>"#,
    ),
    (
        "car",
        r#"<path d="M5.200 16H3v-3.500l3-.7L8.500 8H15l3.200 3.600 2.800.9V16h-2.200M9.200 16h5.600M6 11.800h12"/><circle cx="7.200" cy="16.200" r="2"/><circle cx="16.800" cy="16.200" r="2"/>"#,
    ),
    (
        "card",
        r#"<rect x="6" y="3" width="12" height="18" rx="2"/><path d="m12 8 1.300 2.700 2.900.4-2.100 2 .5 2.900L12 14.600 9.400 16l.5-2.900-2.100-2 2.900-.4z"/>"#,
    ),
    (
        "cart",
        r#"<path d="M4 5h2l2 10h9l2-7H7"/><circle cx="9.500" cy="19" r="1.200"/><circle cx="16" cy="19" r="1.200"/>"#,
    ),
    ("chart", r#"<path d="M4 18 10 11l4 3 6-8M15 6h5v5"/>"#),
    (
        "child",
        r#"<circle cx="12" cy="6" r="2.800"/><path d="M12 9v6M7.500 11h9M12 15l-3 5M12 15l3 5"/>"#,
    ),
    ("close", r#"<path d="M6 6l12 12M18 6 6 18"/>"#),
    (
        "coin",
        r#"<circle cx="12" cy="12" r="8"/><path d="M9.500 8.500h3.700a1.900 1.900 0 0 1 0 3.700H9.500zM9.500 12.200h4.200a1.900 1.900 0 0 1 0 3.500H9.500z"/>"#,
    ),
    (
        "copy",
        r#"<rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V4H4v12h4"/>"#,
    ),
    (
        "cup",
        r#"<path d="M5 8h12v6a5 5 0 0 1-5 5h-2a5 5 0 0 1-5-5zM17 9.500h1.500a2.500 2.500 0 0 1 0 5H17M9 3v2M13 3v2"/>"#,
    ),
    (
        "eye",
        r#"<path d="M2.500 12S6 5.500 12 5.500 21.500 12 21.500 12 18 18.500 12 18.500 2.500 12 2.500 12z"/><circle cx="12" cy="12" r="3"/>"#,
    ),
    (
        "eye_off",
        r#"<path d="M4 4l16 16M9.500 6A9 9 0 0 1 12 5.500c6 0 9.500 6.500 9.500 6.500a17 17 0 0 1-3 3.800M6.500 7.700A17 17 0 0 0 2.500 12S6 18.500 12 18.500a9 9 0 0 0 4-1"/>"#,
    ),
    ("file", r#"<path d="M6 3h8l4 4v14H6zM14 3v4h4M9 13h6M9 17h6"/>"#),
    (
        "find",
        r#"<circle cx="11" cy="11" r="6"/><path d="M15.500 15.500 20 20"/>"#,
    ),
    (
        "gift",
        r#"<rect x="4" y="9" width="16" height="11" rx="1.5"/><path d="M4 13h16M12 9v11M12 9S10.500 4 8 4.500 7.500 9 12 9zM12 9s1.500-5 4-4.500S16.500 9 12 9z"/>"#,
    ),
    (
        "heart",
        r#"<path d="M12 20S4 15 4 9.500A4.200 4.200 0 0 1 12 7.500a4.200 4.200 0 0 1 8 2C20 15 12 20 12 20z"/>"#,
    ),
    ("home", r#"<path d="M4 11 12 4l8 7v9h-5v-6H9v6H4z"/>"#),
    (
        "leaf",
        r#"<path d="M5 19C4 9 10 4 20 4c0 10-5 16-13 13M5 20c1-5 4-8 8-10"/>"#,
    ),
    (
        "mask",
        r#"<path d="M9 18V6l10-2v11"/><circle cx="6.500" cy="18" r="2.500"/><circle cx="16.500" cy="15" r="2.500"/>"#,
    ),
    (
        "money",
        r#"<rect x="3" y="6" width="18" height="13" rx="2.500"/><path d="M3 10h18M15 15h3"/>"#,
    ),
    (
        "moon",
        r#"<path d="M20 15.400A8.200 8.200 0 0 1 8.600 4a8.300 8.300 0 1 0 11.400 11.400Z"/>"#,
    ),
    (
        "over",
        r#"<path d="M4 13h6V4H4zM14 20h6v-9h-6zM4 20h6v-3H4zM14 7h6V4h-6z"/>"#,
    ),
    (
        "own",
        r#"<rect x="4" y="4" width="16" height="16" rx="3"/><circle cx="12" cy="12" r="3.600"/><path d="M7 12h10M12 12v5"/>"#,
    ),
    (
        "paw",
        r#"<circle cx="7" cy="10" r="1.800"/><circle cx="17" cy="10" r="1.800"/><circle cx="10" cy="6" r="1.800"/><circle cx="14" cy="6" r="1.800"/><path d="M12 11.500c-2.500 0-5 3-5 5.300 0 3.200 3 1.700 5 1.700s5 1.500 5-1.700c0-2.300-2.500-5.300-5-5.300z"/>"#,
    ),
    (
        "pct",
        r#"<path d="M6 18 18 6"/><circle cx="7.500" cy="7.500" r="2.500"/><circle cx="16.500" cy="16.500" r="2.500"/>"#,
    ),
    ("pen", r#"<path d="M4 20l1-4L16 5l3 3L8 19zM14 7l3 3"/>"#),
    (
        "phone",
        r#"<rect x="7" y="3" width="10" height="18" rx="2"/><path d="M11 18h2"/>"#,
    ),
    (
        "pig",
        r#"<path d="M4 12a7 5.500 0 0 1 11-4.500L18 6v3.500l2.500 1.500v3L18 15.500 17 19h-3v-1.500H9.500V19h-3l-.8-3A5 5 0 0 1 4 12z"/>"#,
    ),
    (
        "plane",
        r#"<rect x="4" y="8" width="16" height="12" rx="2"/><path d="M9 8V5h6v3M9 8v12M15 8v12"/>"#,
    ),
    ("plus", r#"<path d="M12 5v14M5 12h14"/>"#),
    ("share", r#"<path d="M12 15V4M8 8l4-4 4 4M5 13v6h14v-6"/>"#),
    (
        "shirt",
        r#"<path d="M8 4 3 7l2 4 2-1v10h10V10l2 1 2-4-5-3a4 4 0 0 1-8 0z"/>"#,
    ),
    ("swap", r#"<path d="M4 9h15l-4-4M20 15H5l4 4"/>"#),
    (
        "tag",
        r#"<path d="M4 4h8l8 8-8 8-8-8z"/><circle cx="8.500" cy="8.500" r="1.200"/>"#,
    ),
    (
        "tools",
        r#"<path d="M14.500 6.500a4 4 0 0 1 5-1L17 8l1 2 2.500-1a4 4 0 0 1-5.500 3L8 20l-3-3 7.500-7.500a4 4 0 0 1 2-3z"/>"#,
    ),
    ("tick", r#"<path d="M5 12.500 10 17.500 19 7"/>"#),
    ("trash", r#"<path d="M5 7h14M10 7V4h4v3M7 7l1 13h8l1-13"/>"#),
    ("unfold", r#"<path d="M6 9l6 6 6-6"/>"#),
    ("up", r#"<path d="M7 17 17 7M9 7h8v8"/>"#),
    ("warn", r#"<path d="M12 4 21 19.500H3zM12 10v4.500M12 17.200v.1"/>"#),
    (
        "you",
        r#"<circle cx="12" cy="8" r="4"/><path d="M4.500 20c.8-4 3.700-6 7.500-6s6.700 2 7.500 6"/>"#,
    ),
];

#[cfg(test)]
mod tests {
    use super::{BAG, FOR_CATEGORIES, lines};

    #[test]
    fn every_category_icon_is_drawn() {
        for name in FOR_CATEGORIES {
            assert!(name == "bag" || lines(name) != BAG, "{name}");
        }
        assert_eq!(lines("something from a later version"), BAG);
    }
}
