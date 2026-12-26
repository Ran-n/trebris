/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:02:48.539761
+ Revised: 	2026/12/26 21:10:18.326511
*/

//! The backup file: every line of the ledger, sealed with a key that only the recovery code gives. The file is text, so
//! that it survives any way of moving it: a first line that says what it is, and the sealed block in Base64.

mod code;

pub use code::{Code, CodeError};

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use trebris_vault::SealError;

const FIRST_LINE: &str = "trebris backup 1";
/// The first line of a backup of any version.
const ANY_VERSION: &str = "trebris backup ";
/// What the block is sealed as.
const LEDGER: &str = "trebris backup";

/// A backup that can't be made or opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum BackupError {
    /// It isn't a backup, or was cut short.
    #[error("this is no backup file")]
    NotABackup,
    /// A later version of the app made it.
    #[error("a later version made this backup")]
    Newer,
    /// Another code sealed it, or it was altered.
    #[error("this code doesn't open the file")]
    WrongCode,
    /// The system gave no random numbers.
    #[error("the system gave no random numbers")]
    NoRandom,
}

/// The file for the ledger's `lines`, which only `code` opens.
///
/// # Errors
/// [`BackupError::NoRandom`].
pub fn make(code: &Code, lines: &[String]) -> Result<String, BackupError> {
    let sealed = code.key().seal(LEDGER, &lines.join("\n"));
    let sealed = sealed.map_err(|_| BackupError::NoRandom)?;
    Ok(format!("{FIRST_LINE}\n{}\n", BASE64_STANDARD.encode(sealed)))
}

/// Whether `file` looks like a backup this version can read, before asking for its code.
///
/// # Errors
/// [`BackupError::NotABackup`] or [`BackupError::Newer`].
pub fn check(file: &str) -> Result<(), BackupError> {
    block(file).map(drop)
}

/// The ledger's lines in `file`.
///
/// # Errors
/// [`BackupError`].
pub fn open(code: &Code, file: &str) -> Result<Vec<String>, BackupError> {
    let opened = code.key().open(LEDGER, &block(file)?).map_err(|why| match why {
        SealError::Newer => BackupError::Newer,
        SealError::Refused | SealError::NoRandom => BackupError::WrongCode,
    })?;
    Ok(opened.lines().map(str::to_owned).collect())
}

fn block(file: &str) -> Result<Vec<u8>, BackupError> {
    // an editor or a mail program may have put a mark in front or changed the line ends
    let (first, rest) = file
        .trim_start_matches('\u{feff}')
        .trim()
        .split_once('\n')
        .ok_or(BackupError::NotABackup)?;
    match first.trim() {
        FIRST_LINE => {}
        other if other.starts_with(ANY_VERSION) => return Err(BackupError::Newer),
        _ => return Err(BackupError::NotABackup),
    }
    let text: String = rest.split_whitespace().collect();
    BASE64_STANDARD.decode(text).map_err(|_| BackupError::NotABackup)
}
