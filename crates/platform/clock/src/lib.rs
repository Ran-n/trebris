/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.952077
+ Revised: 	2026/12/26 19:38:39.033835
*/

//! What only the running device knows: the time, today's date where the person is, and ids nobody else makes.

use jiff::{Timestamp, ZonedDateTime, civil::Date};

/// Milliseconds since the Unix epoch.
#[must_use]
pub fn now_ms() -> i64 {
    Timestamp::now().as_millisecond()
}

/// Today where the person is.
#[must_use]
pub fn today() -> Date {
    ZonedDateTime::now().date()
}

/// An id nobody else makes. Later ones sort after earlier ones.
#[must_use]
pub fn new_id() -> String {
    uuid::Uuid::now_v7().simple().to_string()
}
