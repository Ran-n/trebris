/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:19.786736
+ Revised: 	2026/12/26 23:27:54.122872
*/

//! Where the person is: the screen, what is open over it, and the message at the bottom.

use dioxus::prelude::*;
use trebris_figures::Due;
use trebris_ledger::{AccountId, AssetId, CategoryId, Change, EventId, GoalId, Place, TagId};

/// A screen.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Screen {
    /// All of it at once.
    #[default]
    Overview,
    /// Accounts, payments, categories and tags.
    Money(MoneyPart),
    /// Everything owned.
    Owned,
    /// One thing.
    Thing(AssetId),
    /// The forecast, goals and changes by month.
    Analysis,
    /// Settings and data.
    You,
}

/// A part of the money screen.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum MoneyPart {
    /// Accounts and this month.
    #[default]
    Summary,
    /// Every movement that a filter lets through.
    History(Filter),
    /// Spending by category, one of them open.
    Categories(Option<CategoryId>),
    /// What each tag cost, one of them open.
    Tags(Option<TagId>),
}

/// Which movements to show.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filter {
    /// Words in the name, category or tags.
    pub words: String,
    /// Of this account.
    pub account: Option<AccountId>,
    /// Of this category or one under it.
    pub category: Option<CategoryId>,
    /// With this tag.
    pub tag: Option<TagId>,
}

/// What can be added.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Adding {
    /// A payment.
    #[default]
    Spent,
    /// An income.
    Received,
    /// Money from one account to another.
    Moved,
    /// A thing.
    Bought,
}

/// The large sheet over a screen.
#[derive(Clone, Debug, PartialEq)]
pub enum Sheet {
    /// Something new.
    Add(Adding),
    /// An event that is there already.
    Change(EventId),
}

/// A small dialog, over the sheet too.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    /// A new category in this place.
    NewCategory(Place),
    /// A category there is.
    Category(CategoryId),
    /// A new tag.
    NewTag,
    /// A tag there is.
    Tag(TagId),
    /// A new account.
    NewAccount,
    /// An account there is.
    Account(AccountId),
    /// What a thing is worth today.
    Price(AssetId),
    /// Selling a thing.
    Sell(AssetId),
    /// Writing down the loan that pays for a thing.
    Loan(AssetId),
    /// Paying a loan.
    PayLoan(AccountId),
    /// Deleting a thing.
    Delete(AssetId),
    /// A goal, new or there already.
    Goal(Option<GoalId>),
    /// Something due.
    Due(Due),
    /// Saving a backup.
    Backup,
    /// Opening one.
    Restore,
}

/// A message at the bottom, and what undoes what it says.
#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    /// The message.
    pub text: String,
    /// The change that takes it back.
    pub undo: Option<Change>,
}

/// The handles to where the person is.
#[derive(Clone, Copy, PartialEq)]
pub struct Nav {
    /// The screen.
    pub screen: Signal<Screen>,
    /// The sheet over it.
    pub sheet: Signal<Option<Sheet>>,
    /// The dialog over both.
    pub ask: Signal<Option<Ask>>,
    /// The message.
    pub toast: Signal<Option<Toast>>,
    /// Whether the first screen holds something typed.
    pub typing: Signal<bool>,
    /// The category last made in a dialog, for the sheet that asked for it.
    pub made: Signal<Option<CategoryId>>,
}

impl Nav {
    /// Provides the handles to every component below. Call it once, at the root.
    pub fn provide() -> Self {
        let nav = Self {
            screen: use_signal(Screen::default),
            sheet: use_signal(|| None),
            ask: use_signal(|| None),
            toast: use_signal(|| None),
            typing: use_signal(|| false),
            made: use_signal(|| None),
        };
        use_context_provider(|| nav)
    }

    /// The handles, from any component under the root.
    #[must_use]
    pub fn get() -> Self {
        use_context()
    }

    /// Whether the person is in the middle of writing something down.
    #[must_use]
    pub fn is_busy(&self) -> bool {
        self.sheet.read().is_some() || self.ask.read().is_some() || (self.typing)()
    }

    /// Goes to a screen, from its top.
    pub fn go(&self, screen: Screen) {
        let mut shown = self.screen;
        shown.set(screen);
        document::eval("scrollTo(0, 0);");
    }

    /// Opens the sheet.
    pub fn open(&self, sheet: Sheet) {
        let mut shown = self.sheet;
        shown.set(Some(sheet));
    }

    /// Opens a dialog.
    pub fn ask(&self, ask: Ask) {
        let mut shown = self.ask;
        shown.set(Some(ask));
    }

    /// Closes the dialog.
    pub fn answered(&self) {
        let mut shown = self.ask;
        shown.set(None);
    }

    /// Says something at the bottom.
    pub fn say(&self, text: impl Into<String>) {
        self.say_undo(text, None);
    }

    /// Says something, with the change that takes it back.
    pub fn say_undo(&self, text: impl Into<String>, undo: Option<Change>) {
        let mut shown = self.toast;
        shown.set(Some(Toast {
            text: text.into(),
            undo,
        }));
    }
}
