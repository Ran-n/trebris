/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:44:38.259338
+ Revised: 	2026/12/26 21:10:17.293174
*/

//! What the app says, in every language, and how it writes numbers and dates.

mod dates;
mod numbers;
mod texts;

pub use dates::{day, day_short, month, month_short, month_year};
pub use numbers::{Marks, parse_amount};
pub use texts::{Texts, fill};

use serde::{Deserialize, Serialize};

/// A language of the app.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    /// Galician.
    Gl,
    /// English.
    #[default]
    En,
}

impl Lang {
    /// Every language, in the order they are offered.
    pub const ALL: [Self; 2] = [Self::Gl, Self::En];

    /// Its code.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Gl => "gl",
            Self::En => "en",
        }
    }

    /// Its own name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Gl => "Galego",
            Self::En => "English",
        }
    }

    /// The language for a system set to `locale` ("gl-ES"); English when the app doesn't speak it.
    #[must_use]
    pub fn of_system(locale: &str) -> Self {
        let code = locale.split(['-', '_']).next().unwrap_or_default().to_lowercase();
        Self::ALL
            .into_iter()
            .find(|lang| lang.code() == code)
            .unwrap_or_default()
    }

    /// Its texts.
    #[must_use]
    pub fn texts(self) -> &'static Texts {
        match self {
            Self::Gl => &texts::GL,
            Self::En => &texts::EN,
        }
    }
}
