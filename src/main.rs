/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 18:32:00.600315
+ Revised: 	2026/12/26 19:15:58.470525
*/

use dioxus::prelude::*;
use directories::ProjectDirs;
use std::fs;

const STYLE: &str = include_str!("../assets/main.css");
const LOGO: &str = include_str!("../media/logo/trebris_logo_text_horizontal_dark.svg");
const LOGO_TOPBAR: &str = include_str!("../media/logo/trebris_logo_text_horizontal.svg");
const LOGO_MARK: &str = include_str!("../media/logo/trebris_logo_dark.svg");
const LOGO_ICON: &[u8] = include_bytes!("../media/logo/trebris_logo_dark.png");
const SUN_ICON: &str = r#"<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M12 2v2M12 20v2M4.93 4.93l1.42 1.42M17.65 17.65l1.42 1.42M2 12h2M20 12h2M4.93 19.07l1.42-1.42M17.65 6.35l1.42-1.42" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>"#;
const MOON_ICON: &str = r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 15.4A8.2 8.2 0 0 1 8.6 4a8.3 8.3 0 1 0 11.4 11.4Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/></svg>"#;

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Overview,
    Transactions,
    Accounts,
    Assets,
}

#[derive(Clone)]
struct AppSettings {
    dark_mode: bool,
    profile_name: String,
    saved_stock: Option<String>,
    page: Page,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            dark_mode: false,
            profile_name: "Ran".into(),
            saved_stock: Some("VWCE".into()),
            page: Page::Overview,
        }
    }
}

fn settings_path() -> Option<std::path::PathBuf> {
    ProjectDirs::from("com", "Trebris", "Trebris").map(|dirs| {
        let path = dirs.config_dir();
        let _ = fs::create_dir_all(path);
        path.join("settings.txt")
    })
}

fn load_settings() -> AppSettings {
    let mut settings = AppSettings::default();
    let Some(path) = settings_path() else {
        return settings;
    };
    let Ok(contents) = fs::read_to_string(path) else {
        return settings;
    };
    for line in contents.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key {
            "theme" => settings.dark_mode = value == "dark",
            "profile" if !value.trim().is_empty() => settings.profile_name = value.trim().into(),
            "stock" => {
                settings.saved_stock = (!value.trim().is_empty()).then(|| value.trim().into())
            }
            "page" => {
                settings.page = match value {
                    "transactions" => Page::Transactions,
                    "accounts" => Page::Accounts,
                    "assets" => Page::Assets,
                    _ => Page::Overview,
                }
            }
            _ => {}
        }
    }
    settings
}

fn save_settings(settings: &AppSettings) {
    let Some(path) = settings_path() else { return };
    let page = match settings.page {
        Page::Overview => "overview",
        Page::Transactions => "transactions",
        Page::Accounts => "accounts",
        Page::Assets => "assets",
    };
    let stock = settings.saved_stock.as_deref().unwrap_or("");
    let contents = format!(
        "theme={}\nprofile={}\nstock={}\npage={}\n",
        if settings.dark_mode { "dark" } else { "light" },
        settings.profile_name,
        stock,
        page
    );
    let _ = fs::write(path, contents);
}

#[derive(Clone, Copy, PartialEq)]
struct Account {
    name: &'static str,
    kind: &'static str,
    balance: &'static str,
    currency: &'static str,
    tone: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
struct Asset {
    name: &'static str,
    kind: &'static str,
    value: &'static str,
    change: &'static str,
    note: &'static str,
}

#[derive(Clone, PartialEq)]
struct Activity {
    date: String,
    title: String,
    detail: String,
    amount: String,
    positive: bool,
    icon: String,
}

#[derive(Clone, PartialEq)]
struct NewTransaction {
    title: String,
    amount: String,
    account: String,
    direction: Direction,
}

#[derive(Clone, Copy, PartialEq)]
enum Direction {
    In,
    Out,
}

const ACCOUNTS: [Account; 4] = [
    Account {
        name: "Daily account",
        kind: "Checking · EUR",
        balance: "€ 4,286.40",
        currency: "EUR",
        tone: "blue",
    },
    Account {
        name: "Savings",
        kind: "Reserve · EUR",
        balance: "€ 12,840.00",
        currency: "EUR",
        tone: "green",
    },
    Account {
        name: "Cash wallet",
        kind: "Cash · EUR",
        balance: "€ 320.00",
        currency: "EUR",
        tone: "sand",
    },
    Account {
        name: "Bitcoin",
        kind: "Currency · BTC",
        balance: "₿ 0.0814",
        currency: "BTC",
        tone: "orange",
    },
];

const ASSETS: [Asset; 5] = [
    Asset {
        name: "Silver coins",
        kind: "Precious metal",
        value: "€ 1,240.00",
        change: "+ 3.1%",
        note: "20 oz",
    },
    Asset {
        name: "Camera kit",
        kind: "Personal property",
        value: "€ 1,100.00",
        change: "—",
        note: "Purchased Mar 2025",
    },
    Asset {
        name: "Gold ring",
        kind: "Precious metal",
        value: "€ 680.00",
        change: "+ 1.9%",
        note: "18 g · 18 karat",
    },
    Asset {
        name: "Bicycle",
        kind: "Personal property",
        value: "€ 450.00",
        change: "—",
        note: "Purchased Jun 2024",
    },
    Asset {
        name: "VWCE",
        kind: "Stock / ETF",
        value: "€ 1,925.00",
        change: "+ 7.2%",
        note: "12 shares · saved locally",
    },
];

fn sample_activity() -> Vec<Activity> {
    vec![
        Activity {
            date: "Today".into(),
            title: "Salary".into(),
            detail: "Daily account".into(),
            amount: "+ € 2,450.00".into(),
            positive: true,
            icon: "↗".into(),
        },
        Activity {
            date: "Today".into(),
            title: "Groceries".into(),
            detail: "Daily account · Food".into(),
            amount: "− € 48.26".into(),
            positive: false,
            icon: "⌁".into(),
        },
        Activity {
            date: "Yesterday".into(),
            title: "Transfer to savings".into(),
            detail: "Daily account → Savings".into(),
            amount: "− € 300.00".into(),
            positive: false,
            icon: "⇄".into(),
        },
        Activity {
            date: "Yesterday".into(),
            title: "Transfer to savings".into(),
            detail: "Savings · internal transfer".into(),
            amount: "+ € 300.00".into(),
            positive: true,
            icon: "⇄".into(),
        },
        Activity {
            date: "Monday".into(),
            title: "Metro card".into(),
            detail: "Daily account · Transport".into(),
            amount: "− € 12.50".into(),
            positive: false,
            icon: "▱".into(),
        },
    ]
}

fn main() {
    let mut config = dioxus::desktop::Config::new().with_window(
        dioxus::desktop::WindowBuilder::new()
            .with_title("Trebris")
            .with_inner_size(dioxus::desktop::LogicalSize::new(1280.0, 820.0)),
    );
    if let Some(icon) = window_icon() {
        config = config.with_icon(icon);
    }
    dioxus::LaunchBuilder::desktop()
        .with_cfg(config)
        .launch(App);
}

fn window_icon() -> Option<dioxus::desktop::tao::window::Icon> {
    let image = image::load_from_memory(LOGO_ICON).ok()?.into_rgba8();
    let (width, height) = image.dimensions();
    dioxus::desktop::tao::window::Icon::from_rgba(image.into_raw(), width, height).ok()
}

#[component]
fn App() -> Element {
    let initial_settings = load_settings();
    let mut page = use_signal(|| initial_settings.page);
    let mut show_form = use_signal(|| false);
    let mut show_profile = use_signal(|| false);
    let mut show_stock_form = use_signal(|| false);
    let mut selected_account = use_signal(|| None::<Account>);
    let mut profile_name = use_signal(|| initial_settings.profile_name.clone());
    let mut saved_stock = use_signal(|| initial_settings.saved_stock.clone());
    let mut dark_mode = use_signal(|| initial_settings.dark_mode);
    let mut activity = use_signal(sample_activity);

    rsx! {
        style { {STYLE} }
        div { class: if dark_mode() { "app-shell dark-mode" } else { "app-shell" },
            aside { class: "sidebar",
                div { class: "brand",
                    div { class: "brand-logo", dangerous_inner_html: LOGO }
                }
                div { class: "workspace-label", "Personal ledger" }
                div { class: "mobile-toolbar-brand", dangerous_inner_html: LOGO_MARK }
                nav { class: "nav-list", aria_label: "Main navigation",
                    NavItem { label: "Overview", icon: "⌂", active: page() == Page::Overview, onclick: move |_| { page.set(Page::Overview); selected_account.set(None); save_settings(&AppSettings { page: Page::Overview, dark_mode: dark_mode(), profile_name: profile_name(), saved_stock: saved_stock() }); } }
                    NavItem { label: "Transactions", icon: "⇄", active: page() == Page::Transactions, onclick: move |_| { page.set(Page::Transactions); selected_account.set(None); save_settings(&AppSettings { page: Page::Transactions, dark_mode: dark_mode(), profile_name: profile_name(), saved_stock: saved_stock() }); } }
                    NavItem { label: "Accounts", icon: "▣", active: page() == Page::Accounts, onclick: move |_| { page.set(Page::Accounts); selected_account.set(None); save_settings(&AppSettings { page: Page::Accounts, dark_mode: dark_mode(), profile_name: profile_name(), saved_stock: saved_stock() }); } }
                    NavItem { label: "Assets", icon: "◒", active: page() == Page::Assets, onclick: move |_| { page.set(Page::Assets); selected_account.set(None); save_settings(&AppSettings { page: Page::Assets, dark_mode: dark_mode(), profile_name: profile_name(), saved_stock: saved_stock() }); } }
                }
                div { class: "sidebar-bottom",
                    div { class: "local-status", span { class: "status-dot" }, span { "Local data" } }
                    button { class: "profile profile-button", onclick: move |_| show_profile.set(true),
                        div { class: "avatar", "{profile_name().chars().next().unwrap_or('R')}" }
                        div { class: "profile-copy", strong { "{profile_name()}" }, small { "Local account" } }
                        span { class: "profile-more", "•••" }
                    }
                }
            }
            main { class: "main-content",
                header { class: "topbar",
                    div { class: "topbar-context",
                        div { class: "topbar-logo", dangerous_inner_html: if dark_mode() { LOGO } else { LOGO_TOPBAR } }
                        div { class: "breadcrumbs", "Workspace", span { "/" }, strong { match page() { Page::Overview => "Overview", Page::Transactions => "Transactions", Page::Accounts => "Accounts", Page::Assets => "Assets" } } }
                    }
                    div { class: "top-actions",
                        div { class: "sync-status", span { class: "status-dot" }, "Saved locally" }
                        button { class: "theme-button", aria_label: "Toggle dark mode", title: "Toggle dark mode", onclick: move |_| { let next = !dark_mode(); dark_mode.set(next); save_settings(&AppSettings { page: page(), dark_mode: next, profile_name: profile_name(), saved_stock: saved_stock() }); }, dangerous_inner_html: if dark_mode() { SUN_ICON } else { MOON_ICON } }
                        button { class: "primary-button", onclick: move |_| show_form.set(true), "＋  Add transaction" }
                    }
                }
                if let Some(account) = selected_account() {
                    AccountDetail { account, on_back: move |_| selected_account.set(None) }
                } else if page() == Page::Overview {
                    Overview { activity: activity(), on_add: move |_| show_form.set(true), on_account: move |account| selected_account.set(Some(account)) }
                } else {
                    SectionPage { page: page(), activity: activity(), on_account: move |account| selected_account.set(Some(account)), on_add_stock: move |_| show_stock_form.set(true), saved_stock: saved_stock() }
                }
            }
            if show_form() {
                AddTransactionModal {
                    on_close: move |_| show_form.set(false),
                    on_save: move |transaction: NewTransaction| {
                        let amount = transaction.amount.parse::<f64>().unwrap_or(0.0);
                        let signed_amount = match transaction.direction {
                            Direction::In => format!("+ € {amount:.2}"),
                            Direction::Out => format!("− € {amount:.2}"),
                        };
                        activity.write().insert(0, Activity {
                            date: "Just now".into(),
                            title: transaction.title,
                            detail: format!("{} · {}", transaction.account, if transaction.direction == Direction::In { "Income" } else { "Expense" }),
                            amount: signed_amount,
                            positive: transaction.direction == Direction::In,
                            icon: if transaction.direction == Direction::In { "↗".into() } else { "⌁".into() },
                        });
                        show_form.set(false);
                    }
                }
            }
            if show_profile() {
                ProfileModal { current_name: profile_name(), on_close: move |_| show_profile.set(false), on_save: move |name: String| { profile_name.set(name.clone()); save_settings(&AppSettings { page: page(), dark_mode: dark_mode(), profile_name: name, saved_stock: saved_stock() }); show_profile.set(false); } }
            }
            if show_stock_form() {
                AddStockModal { on_close: move |_| show_stock_form.set(false), on_save: move |symbol: String| { saved_stock.set(Some(symbol.clone())); save_settings(&AppSettings { page: page(), dark_mode: dark_mode(), profile_name: profile_name(), saved_stock: Some(symbol), }); show_stock_form.set(false); } }
            }
        }
    }
}

#[component]
fn NavItem(
    label: &'static str,
    icon: &'static str,
    active: bool,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! { button { class: if active { "nav-item active" } else { "nav-item" }, onclick, span { class: "nav-icon", "{icon}" }, span { "{label}" } } }
}

#[component]
fn Overview(
    activity: Vec<Activity>,
    on_add: EventHandler<MouseEvent>,
    on_account: EventHandler<Account>,
) -> Element {
    rsx! {
        section { class: "page-body",
            div { class: "welcome-row",
                div { h1 { "Your money, accounted for." }, p { "A clear view of where value is held and how it moves." } }
                button { class: "text-button", onclick: on_add, "＋ Record activity" }
            }
            div { class: "hero-grid",
                article { class: "net-worth-card",
                    div { class: "card-kicker", "Total value" }
                    div { class: "net-worth", "€ 17,446.40" }
                    div { class: "change positive", "↑ 2.8%" span { " this month" } }
                    div { class: "sparkline", aria_label: "Value rising over the last six months",
                        span { style: "height: 27%" } span { style: "height: 35%" } span { style: "height: 31%" } span { style: "height: 48%" } span { style: "height: 45%" } span { style: "height: 65%" } span { style: "height: 59%" } span { style: "height: 74%" } span { style: "height: 83%" } span { style: "height: 94%" }
                    }
                    div { class: "chart-labels", span { "Jun" }, span { "Jul" }, span { "Aug" }, span { "Sep" }, span { "Oct" }, span { "Nov" } }
                }
                article { class: "balance-card",
                    div { class: "card-heading", span { class: "card-kicker", "Liquid balance" }, span { class: "card-meta", "EUR" } }
                    div { class: "balance-number", "€ 17,446.40" }
                    div { class: "balance-breakdown", span { "4 accounts" }, span { "EUR" } }
                    div { class: "balance-rule" }
                    div { class: "mini-stat", span { "Income this month" }, strong { "+ € 3,010.00" } }
                    div { class: "mini-stat", span { "Spending this month" }, strong { "− € 1,264.86" } }
                }
            }
            div { class: "content-grid",
                section { class: "panel activity-panel",
                    div { class: "panel-heading", h2 { "Recent activity" }, span { class: "panel-meta", "Latest postings" } }
                    div { class: "activity-list", for item in activity.iter() { ActivityRow { item: item.clone() } } }
                }
                section { class: "panel accounts-panel",
                    div { class: "panel-heading", h2 { "Accounts" }, span { class: "panel-meta", "4 active" } }
                    div { class: "account-list", for account in ACCOUNTS.iter() { AccountRow { account: *account, onclick: move |_| on_account.call(*account) } } }
                }
            }
        }
    }
}

#[component]
fn ActivityRow(item: Activity) -> Element {
    rsx! { div { class: "activity-row",
        div { class: "activity-icon", "{item.icon}" }
        div { class: "activity-copy", strong { "{item.title}" }, small { "{item.detail}" } }
        div { class: "activity-date", "{item.date}" }
        div { class: if item.positive { "activity-amount positive" } else { "activity-amount" }, "{item.amount}" }
    } }
}

#[component]
fn AccountRow(account: Account, onclick: EventHandler<MouseEvent>) -> Element {
    rsx! { button { class: "account-row", onclick,
        div { class: "account-symbol {account.tone}", "{account.name.chars().next().unwrap_or('A')}" }
        div { class: "account-copy", strong { "{account.name}" }, small { "{account.kind}" } }
        div { class: "account-balance", strong { "{account.balance}" }, small { "{account.currency}" } }
    } }
}

#[component]
fn SectionPage(
    page: Page,
    activity: Vec<Activity>,
    on_account: EventHandler<Account>,
    on_add_stock: EventHandler<MouseEvent>,
    saved_stock: Option<String>,
) -> Element {
    let (title, description) = match page {
        Page::Transactions => ("Transactions", "Every movement, explained."),
        Page::Accounts => ("Accounts", "The places where value is held."),
        Page::Assets => ("Assets", "Things worth tracking over time."),
        Page::Overview => ("Overview", ""),
    };
    rsx! { section { class: "page-body section-page",
        div { class: "welcome-row", div { h1 { "{title}" }, p { "{description}" } }, if page == Page::Assets { button { class: "primary-button", onclick: on_add_stock, "Add stock" } } }
        MockSectionContent { page, activity, on_account, saved_stock }
    } }
}

#[component]
fn MockSectionContent(
    page: Page,
    activity: Vec<Activity>,
    on_account: EventHandler<Account>,
    saved_stock: Option<String>,
) -> Element {
    match page {
        Page::Transactions => {
            rsx! { section { class: "panel transaction-table", div { class: "panel-heading", h2 { "Posting history" }, span { class: "panel-meta", "November 2026" } }, div { class: "table-head", span { "Description" }, span { "Account" }, span { "Date" }, span { "Amount" } }, div { class: "activity-list", for item in activity.iter() { ActivityRow { item: item.clone() } } } } }
        }
        Page::Accounts => {
            rsx! { div { class: "accounts-layout", section { class: "panel account-directory", div { class: "panel-heading", h2 { "Your accounts" }, span { class: "panel-meta", "4 active" } }, div { class: "account-list", for account in ACCOUNTS.iter() { AccountRow { account: *account, onclick: move |_| on_account.call(*account) } } } }, aside { class: "account-insight", div { class: "card-kicker", "Account health" }, strong { "Most value is held in savings." }, p { "€ 12,840.00 · 73.6% of total value" }, div { class: "allocation-bar", span { style: "width:74%" }, span { style: "width:16%" }, span { style: "width:10%" } }, small { "Savings · Daily account · Other" } } } }
        }
        Page::Assets => {
            rsx! { div { class: "asset-total", div { class: "card-kicker", "Tracked value" }, strong { "€ 5,395.00" }, span { class: "positive", "↑ 2.4% this year" } } section { class: "panel asset-table", div { class: "panel-heading", h2 { "Holdings and valuations" }, span { class: "panel-meta", "Updated today" } }, div { class: "asset-list", for asset in ASSETS.iter() { AssetRow { asset: *asset } } if let Some(stock) = saved_stock { div { class: "asset-row saved-stock", div { class: "asset-token", "{stock.chars().next().unwrap_or('S')}" }, div { class: "asset-copy", strong { "{stock}" }, small { "Stock / ETF" } }, small { "Saved locally" }, div { class: "asset-value", strong { "EUR 500.00" }, span { class: "positive", "Mocked" } } } } } } }
        }
        Page::Overview => rsx! {},
    }
}

#[component]
fn AssetRow(asset: Asset) -> Element {
    rsx! { div { class: "asset-row", div { class: "asset-token", "{asset.name.chars().next().unwrap_or('A')}" }, div { class: "asset-copy", strong { "{asset.name}" }, small { "{asset.kind}" } }, small { "{asset.note}" }, div { class: "asset-value", strong { "{asset.value}" }, span { class: "positive", "{asset.change}" } } } }
}

#[component]
fn AccountDetail(account: Account, on_back: EventHandler<MouseEvent>) -> Element {
    rsx! { section { class: "page-body account-detail-page",
        button { class: "back-button", onclick: on_back, "← Back to accounts" }
        div { class: "detail-heading", h1 { "{account.name}" }, p { "{account.kind}" } }
        section { class: "detail-balance",
            div { class: "card-kicker", "Current balance" }
            strong { "{account.balance}" }
            small { "{account.currency} account" }
        }
        if account.currency == "BTC" {
            section { class: "fiat-estimate",
                div { class: "card-kicker", "Estimated value in EUR" }
                strong { "EUR 2,846.40" }
                p { "0.0814 BTC · mocked rate EUR 35,017.20/BTC" }
            }
        }
        section { class: "panel detail-panel",
            div { class: "panel-heading", h2 { "Recent activity" }, span { class: "panel-meta", "Mocked ledger" } }
            div { class: "activity-list", for item in sample_activity().iter().take(3) { ActivityRow { item: item.clone() } } }
        }
    } }
}

#[component]
fn ProfileModal(
    current_name: String,
    on_close: EventHandler<MouseEvent>,
    on_save: EventHandler<String>,
) -> Element {
    let mut name = use_signal(|| current_name);
    let mut error = use_signal(|| false);
    rsx! { div { class: "modal-backdrop", onclick: on_close,
        div { class: "modal", onclick: move |event| event.stop_propagation(),
            div { class: "modal-heading", h2 { "Profile" }, button { class: "close-button", onclick: on_close, "×" } }
            p { class: "modal-description", "Your local identity for this Trebris workspace." }
            label { "Display name", input { autofocus: true, value: "{name}", oninput: move |event| name.set(event.value()) } }
            div { class: "profile-setting", span { "Storage" }, strong { "Local device" } }
            div { class: "profile-setting", span { "Workspace" }, strong { "Personal ledger" } }
            if error() { div { class: "form-error", "Enter a display name." } }
            div { class: "modal-actions", button { class: "secondary-button", onclick: on_close, "Cancel" }, button { class: "primary-button", onclick: move |_| { if name().trim().is_empty() { error.set(true) } else { on_save.call(name().trim().to_string()) } }, "Save profile" } }
        }
    } }
}

#[component]
fn AddStockModal(on_close: EventHandler<MouseEvent>, on_save: EventHandler<String>) -> Element {
    let mut symbol = use_signal(String::new);
    let mut error = use_signal(|| false);
    rsx! { div { class: "modal-backdrop", onclick: on_close,
        div { class: "modal", onclick: move |event| event.stop_propagation(),
            div { class: "modal-heading", h2 { "Save a stock" }, button { class: "close-button", onclick: on_close, "×" } }
            p { class: "modal-description", "Add a ticker to your mocked holdings." }
            label { "Ticker symbol", input { autofocus: true, value: "{symbol}", placeholder: "e.g. VWCE", oninput: move |event| symbol.set(event.value()) } }
            if error() { div { class: "form-error", "Enter a ticker symbol." } }
            div { class: "modal-actions", button { class: "secondary-button", onclick: on_close, "Cancel" }, button { class: "primary-button", onclick: move |_| { if symbol().trim().is_empty() { error.set(true) } else { on_save.call(symbol().trim().to_uppercase()) } }, "Save stock" } }
        }
    } }
}

#[component]
fn AddTransactionModal(
    on_close: EventHandler<MouseEvent>,
    on_save: EventHandler<NewTransaction>,
) -> Element {
    let mut title = use_signal(String::new);
    let mut amount = use_signal(String::new);
    let mut account = use_signal(|| "Daily account".to_string());
    let mut direction = use_signal(|| Direction::Out);
    let mut error = use_signal(|| None::<String>);

    let save = move |_| {
        let trimmed_title = title().trim().to_string();
        let parsed_amount = amount().trim().parse::<f64>();
        if trimmed_title.is_empty() {
            error.set(Some("Add a short description first.".to_string()));
        } else if parsed_amount.is_err() || parsed_amount.unwrap_or(0.0) <= 0.0 {
            error.set(Some("Enter an amount greater than zero.".to_string()));
        } else {
            on_save.call(NewTransaction {
                title: trimmed_title,
                amount: amount(),
                account: account(),
                direction: direction(),
            });
        }
    };

    rsx! { div { class: "modal-backdrop", onclick: on_close,
        div { class: "modal", onclick: move |event| event.stop_propagation(),
            div { class: "modal-heading", h2 { "Record activity" }, button { class: "close-button", onclick: on_close, "×" } }
            p { class: "modal-description", "A simple entry now. The full posting editor will follow when the ledger is connected." }
            label { "Description", input { autofocus: true, value: "{title}", placeholder: "e.g. Weekly groceries", oninput: move |event| title.set(event.value()) } }
            div { class: "direction-toggle", button { class: if direction() == Direction::Out { "direction active" } else { "direction" }, onclick: move |_| direction.set(Direction::Out), "Money out" }, button { class: if direction() == Direction::In { "direction active" } else { "direction" }, onclick: move |_| direction.set(Direction::In), "Money in" } }
            div { class: "form-grid", label { "Amount", input { value: "{amount}", placeholder: "0.00", r#type: "number", step: "0.01", oninput: move |event| amount.set(event.value()) } }, label { "Account", select { value: "{account}", onchange: move |event| account.set(event.value()), option { "Daily account" }, option { "Savings" }, option { "Cash wallet" } } } }
            if let Some(message) = error() { div { class: "form-error", "{message}" } }
            div { class: "modal-actions", button { class: "secondary-button", onclick: on_close, "Cancel" }, button { class: "primary-button", onclick: save, "Save transaction" } }
        }
    } }
}
