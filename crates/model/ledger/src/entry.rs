/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:23:07.494120
+ Revised: 	2026/12/26 19:23:07.494120
*/

//! One line of the log. The format is for good: a line written today has to open in every later version
//! (`tests/it/lines.rs` holds examples that may never change).

use crate::Change;
use serde::{Deserialize, Serialize};

/// The format this version writes.
pub const FORMAT: u16 = 1;

/// When and where a change was made. Of two changes to one row the later one holds; devices and numbers only settle a
/// draw, the same way everywhere.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Stamp {
    /// Unix milliseconds, moved on when needed so that a change never comes before one its device had seen.
    pub at: i64,
    /// The device's id.
    pub device: String,
    /// Counts the device's changes from 1.
    pub seq: u64,
}

/// A change with its stamp, as the log keeps it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// The format it is written in.
    pub v: u16,
    /// When and where it was made.
    #[serde(flatten)]
    pub stamp: Stamp,
    /// The fingerprint (BLAKE3) of the device's line before this one, so a line left out or swapped is noticed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prev: Option<String>,
    /// The change.
    #[serde(flatten)]
    pub change: Change,
}

/// A line that can't be used.
#[derive(Debug, thiserror::Error)]
pub enum EntryError {
    /// A later version wrote it.
    #[error("a later version of Trebris wrote this (format {0})")]
    Newer(u16),
    /// It is damaged.
    #[error("not a change: {0}")]
    Damaged(#[from] serde_json::Error),
}

#[derive(Deserialize)]
struct Version {
    v: u16,
}

impl Entry {
    /// The entry as a line of JSON.
    ///
    /// # Errors
    /// [`EntryError::Damaged`] if it can't be written, which no entry made here is known to do.
    pub fn to_line(&self) -> Result<String, EntryError> {
        Ok(serde_json::to_string(self)?)
    }

    /// Reads a line.
    ///
    /// # Errors
    /// [`EntryError`] when a later version wrote it or it is damaged.
    pub fn from_line(line: &str) -> Result<Self, EntryError> {
        let Version { v } = serde_json::from_str(line)?;
        if v > FORMAT {
            return Err(EntryError::Newer(v));
        }
        Ok(serde_json::from_str(line)?)
    }
}

/// The fingerprint of a line.
pub(crate) fn fingerprint(line: &str) -> String {
    blake3::hash(line.as_bytes()).to_hex().to_string()
}
