//! Opt-in update check against the project's public GitHub releases.
//!
//! Nothing runs on its own: the caller asks for a check from Preferences, and
//! the request happens on a worker thread so the window never blocks.

use std::time::Duration;

use serde::Deserialize;

pub const RELEASES_URL: &str = "https://github.com/CrazyOldWizard/envelist/releases/latest";
const API: &str = "https://api.github.com/repos/CrazyOldWizard/envelist/releases/latest";

pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Status {
    /// No check has run yet in this session.
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available {
        version: String,
        url: String,
    },
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub url: String,
}

#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    html_url: String,
}

/// Fetches the latest published release and compares it with this build.
pub fn check() -> Status {
    match fetch() {
        Ok(release) => {
            if is_newer(&release.version, current_version()) {
                Status::Available {
                    version: display_version(&release.version),
                    url: release.url,
                }
            } else {
                Status::UpToDate
            }
        }
        Err(err) => Status::Failed(err),
    }
}

fn fetch() -> Result<Release, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(10))
        .build();
    let response = agent
        .get(API)
        .set("Accept", "application/vnd.github+json")
        .set(
            "User-Agent",
            concat!("Envelist/", env!("CARGO_PKG_VERSION")),
        )
        .call()
        .map_err(|err| err.to_string())?;
    let api: ApiRelease = response.into_json().map_err(|err| err.to_string())?;
    Ok(Release {
        version: api.tag_name,
        url: if api.html_url.is_empty() {
            RELEASES_URL.to_owned()
        } else {
            api.html_url
        },
    })
}

/// `v1.2.3`, `1.2` and pre-release suffixes all parse; anything else is `None`.
pub fn parse_version(value: &str) -> Option<(u64, u64, u64)> {
    let value = value.trim().trim_start_matches(['v', 'V']);
    let core = value.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

/// True only when `latest` is a higher released version than `current`; an
/// unparseable tag never reports an update.
pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

pub fn display_version(tag: &str) -> String {
    tag.trim().trim_start_matches(['v', 'V']).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_tags_parse_with_prefix_and_suffix() {
        assert_eq!(parse_version("v0.5.0"), Some((0, 5, 0)));
        assert_eq!(parse_version("0.5"), Some((0, 5, 0)));
        assert_eq!(parse_version("1.2.3-beta.1"), Some((1, 2, 3)));
        assert_eq!(parse_version("1.2.3+build"), Some((1, 2, 3)));
        assert_eq!(parse_version("nightly"), None);
        assert_eq!(parse_version("1.2.3.4"), None);
    }

    #[test]
    fn only_a_higher_release_counts_as_an_update() {
        assert!(is_newer("v0.5.1", "0.5.0"));
        assert!(is_newer("0.6.0", "0.5.9"));
        assert!(!is_newer("v0.5.0", "0.5.0"));
        assert!(!is_newer("0.4.9", "0.5.0"));
        assert!(!is_newer("nonsense", "0.5.0"));
    }

    #[test]
    fn release_json_yields_a_version_and_page() {
        let api: ApiRelease = serde_json::from_str(
            r#"{"tag_name":"v0.6.0","html_url":"https://github.com/CrazyOldWizard/envelist/releases/tag/v0.6.0"}"#,
        )
        .unwrap();
        assert_eq!(display_version(&api.tag_name), "0.6.0");
        assert!(api.html_url.ends_with("/v0.6.0"));
    }

    #[test]
    #[ignore = "hits the GitHub releases API"]
    fn live_release_lookup_succeeds() {
        match check() {
            Status::UpToDate | Status::Available { .. } => {}
            Status::Failed(err) => panic!("GitHub lookup failed: {err}"),
            Status::Idle | Status::Checking => unreachable!(),
        }
    }
}
