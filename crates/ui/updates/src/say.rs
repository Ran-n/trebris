/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:47.626269
+ Revised: 	2026/12/26 23:27:54.272706
*/

//! What the updater says, in the app's language.

use semver::Version;
use trebris_i18n::{Texts, fill};
use trebris_network::HttpError;
use trebris_updater::{DownloadError, Progress, ReleaseError, Status, UpdateError};

/// The last answer, as Settings says it; `checked` is when the forges last answered, and `waiting` a newer version
/// an earlier run found.
pub(crate) fn status(
    words: &Texts,
    found: Option<&Status>,
    checked: Option<&str>,
    waiting: Option<&Version>,
) -> String {
    match found {
        None if let Some(version) = waiting => fill(words.up_available, &[&version.to_string()]),
        None if checked.is_none() => words.up_never.to_owned(),
        None | Some(Status::UpToDate) => fill(words.up_latest, &[checked.unwrap_or_default()]),
        Some(Status::SourceBuild) => words.up_source.to_owned(),
        Some(Status::Available(offer)) => fill(words.up_available, &[&offer.release.version.to_string()]),
        Some(Status::NoBuild(version)) => fill(words.up_no_build, &[&version.to_string()]),
        Some(Status::Skipped(version)) => fill(words.up_skipped, &[&version.to_string()]),
        Some(Status::Failed(reasons)) => fill(words.up_failed, &[&each(words, reasons)]),
    }
}

/// Every forge with its own reason.
fn each(words: &Texts, reasons: &[(String, ReleaseError)]) -> String {
    if reasons.is_empty() {
        return words.up_senseless.to_owned();
    }
    let said = reasons.iter().map(|(forge, err)| {
        let why = match err {
            ReleaseError::Http(err) => network(words, err),
            _ => words.up_senseless.to_owned(),
        };
        format!("{forge}: {why}")
    });
    said.collect::<Vec<_>>().join("; ")
}

fn network(words: &Texts, err: &HttpError) -> String {
    match err {
        HttpError::Timeout => words.up_slow.to_owned(),
        HttpError::HostNotFound => words.up_no_server.to_owned(),
        HttpError::ConnectionFailed => words.up_no_connection.to_owned(),
        HttpError::TooLarge => words.up_senseless.to_owned(),
        HttpError::NotHttps | HttpError::Tls => words.up_not_secure.to_owned(),
        HttpError::Status(code) => fill(words.up_answered, &[&code.to_string()]),
    }
}

/// Why `version` couldn't be made the running one.
pub(crate) fn failure(words: &Texts, version: &Version, err: &UpdateError) -> String {
    let version = version.to_string();
    let why = match err {
        UpdateError::Install(err) => {
            // the system's own words come in its language, and are for the log
            tracing::error!(%err, "the update wasn't installed");
            return fill(words.up_no_place, &[&version]);
        }
        UpdateError::Download(err) => err,
    };
    let reason = match why {
        DownloadError::ChecksumMismatch => return fill(words.up_bad_sum, &[&version]),
        DownloadError::Signature(_) => return fill(words.up_bad_sign, &[&version]),
        DownloadError::Http(err) => &network(words, err),
        DownloadError::Stalled | DownloadError::TookTooLong => words.up_slow,
        DownloadError::Disk(_) => words.up_disk,
        DownloadError::BadChecksumFile | DownloadError::TooLarge => words.up_senseless,
        DownloadError::Truncated | DownloadError::Cancelled | DownloadError::Interrupted => words.up_no_connection,
    };
    fill(words.up_no_download, &[&version, reason])
}

/// How far the download of `version` is.
pub(crate) fn progress(words: &Texts, version: &Version, step: Option<Progress>) -> String {
    let version = version.to_string();
    match step {
        Some(Progress::Percent(100)) => fill(words.up_installing, &[&version]),
        Some(Progress::Percent(done)) => fill(words.up_downloading, &[&version, &format!("{done} %")]),
        Some(Progress::Bytes(done)) => fill(words.up_downloading, &[&version, &format!("{} MiB", done >> 20)]),
        None => fill(words.up_downloading, &[&version, ""]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use trebris_i18n::Lang;
    use trebris_updater::InstallError;

    #[test]
    fn a_failed_check_names_each_forge_and_its_reason() {
        let words = Lang::En.texts();
        let failed = Status::Failed(vec![
            ("GitHub".into(), HttpError::Status(429).into()),
            ("GitLab".into(), ReleaseError::Unparsable),
        ]);
        assert_eq!(
            status(words, Some(&failed), None, None),
            "Couldn’t check for updates: GitHub: the server answered 429; GitLab: the answer made no sense."
        );
    }

    #[test]
    fn a_version_found_before_the_restart_is_no_up_to_date() {
        let words = Lang::En.texts();
        let newer = Version::new(1, 2, 3);
        assert_eq!(
            status(words, None, Some("14:03"), Some(&newer)),
            "Trebris 1.2.3 is available."
        );
        assert!(status(words, None, Some("14:03"), None).contains("14:03"));
    }

    #[test]
    fn a_refused_download_says_so_in_every_language() {
        let version = Version::new(1, 2, 3);
        for lang in Lang::ALL {
            let words = lang.texts();
            let sum = failure(words, &version, &DownloadError::ChecksumMismatch.into());
            let place = failure(words, &version, &InstallError::Replace("no room".into()).into());
            assert!(sum.contains("1.2.3") && !sum.contains("{0}"), "{sum}");
            assert!(place.contains("1.2.3") && !place.contains("no room"), "{place}");
        }
    }
}
