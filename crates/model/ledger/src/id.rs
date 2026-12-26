/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:21:19.571047
+ Revised: 	2026/12/26 19:21:19.571047
*/

//! Names of rows. Each kind has its own type, so an account can't be passed for a category.

use serde::{Deserialize, Serialize};
use std::fmt;

macro_rules! ids {
    ($($(#[$doc:meta])* $name:ident),* $(,)?) => {$(
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            /// The id written as `text`.
            #[must_use]
            pub fn new(text: impl Into<String>) -> Self {
                Self(text.into())
            }

            /// The id as text.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    )*};
}

ids! {
    /// Names an account.
    AccountId,
    /// Names an asset. A currency's is its ISO code, a metal's its element, anything the person adds a fresh id.
    AssetId,
    /// Names a category.
    CategoryId,
    /// Names an event.
    EventId,
    /// Names a goal.
    GoalId,
    /// Names a person or business.
    PartyId,
    /// Names something that repeats.
    RecurringId,
    /// Names a tag.
    TagId,
}
