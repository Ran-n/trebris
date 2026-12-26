/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.952077
+ Revised: 	2026/12/26 23:27:53.732459
*/

//! What only the running device knows: the time, today's date where the person is, and ids nobody else makes.

use jiff::{Timestamp, ZonedDateTime, civil::Date, tz::TimeZone};

/// Milliseconds since the Unix epoch.
#[must_use]
pub fn now_ms() -> i64 {
    Timestamp::now().as_millisecond()
}

/// Seconds since the Unix epoch.
#[must_use]
pub fn now_unix() -> i64 {
    Timestamp::now().as_second()
}

/// The day and the time of day at `at`, in Unix seconds, where the person is; the time as `14:02`.
#[must_use]
pub fn moment(at: i64) -> (Date, String) {
    let moment = Timestamp::from_second(at)
        .unwrap_or_default()
        .to_zoned_datetime(TimeZone::system());
    (moment.date(), format!("{:02}:{:02}", moment.hour(), moment.minute()))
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
