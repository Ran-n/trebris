/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.836397
+ Revised: 	2026/12/27 02:18:05.128570
*/

//! When the next automatic check is due. Only this run's own checks count: every start asks again, however recent the
//! last check was, so a new version shows seconds after the app is opened.

use std::time::Duration;

/// The first automatic check waits this long after the window opens, so it doesn't compete with start-up.
pub const FIRST_CHECK_DELAY: Duration = Duration::from_secs(2);
/// After an answer, while the app stays open.
pub const CHECK_INTERVAL: Duration = Duration::from_hours(1);
/// After a failed check, or a release that still lacks this system's file.
pub const RETRY_INTERVAL: Duration = Duration::from_mins(15);

/// Seconds since the epoch when the next automatic check is due.
///
/// `started_at` is this run's start, `answered_at` its last answered check and `failed_at` its last failed one. When
/// one of them is in the future the clock was set back, and nobody can tell how long ago it was: a check is due now.
#[must_use]
pub fn next_check_at(started_at: i64, answered_at: Option<i64>, failed_at: Option<i64>, now: i64) -> i64 {
    let after = |at: i64, wait: Duration| {
        if at > now {
            return now;
        }
        at.saturating_add(i64::try_from(wait.as_secs()).unwrap_or(i64::MAX))
    };
    match (answered_at, failed_at) {
        (answered, Some(failed)) if answered.is_none_or(|at| failed >= at) => after(failed, RETRY_INTERVAL),
        (Some(answered), _) => after(answered, CHECK_INTERVAL),
        (None, _) => after(started_at, FIRST_CHECK_DELAY),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_000_000_000;
    const MINUTE: i64 = 60;
    const HOUR: i64 = 60 * MINUTE;

    #[test]
    fn a_start_checks_after_two_seconds() {
        assert_eq!(next_check_at(NOW, None, None, NOW), NOW + 2);
        assert_eq!(next_check_at(NOW, None, None, NOW + 60), NOW + 2, "and stays due");
    }

    #[test]
    fn an_hour_after_an_answer() {
        assert_eq!(next_check_at(NOW, Some(NOW + 3), None, NOW + 9), NOW + 3 + HOUR);
    }

    #[test]
    fn a_quarter_of_an_hour_after_a_failure() {
        assert_eq!(next_check_at(NOW, None, Some(NOW + 3), NOW + 9), NOW + 3 + 15 * MINUTE);
        let (answered, failed) = (Some(NOW), Some(NOW + HOUR));
        assert_eq!(
            next_check_at(NOW, answered, failed, NOW + HOUR),
            NOW + HOUR + 15 * MINUTE
        );
    }

    #[test]
    fn a_release_half_way_up_is_asked_for_again_soon() {
        // it is an answer and counts as a failure too, at the same moment
        assert_eq!(next_check_at(NOW, Some(NOW), Some(NOW), NOW), NOW + 15 * MINUTE);
    }

    #[test]
    fn a_failure_before_the_last_answer_doesnt_count() {
        assert_eq!(next_check_at(NOW, Some(NOW), Some(NOW - 10), NOW), NOW + HOUR);
    }

    #[test]
    fn a_clock_set_back_puts_nothing_off() {
        assert_eq!(next_check_at(NOW + HOUR, None, None, NOW), NOW);
        assert_eq!(next_check_at(NOW, Some(NOW + 9 * HOUR), None, NOW), NOW);
        assert_eq!(next_check_at(NOW, None, Some(NOW + 9 * HOUR), NOW), NOW);
    }
}
