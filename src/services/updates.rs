//! Optional update check. Network access happens only when the user clicks
//! "Check for updates", and only against a repository URL the user has set.

use serde::Deserialize;

use crate::{Result, SoftfernError};

#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseInfo {
    pub version: String,
    pub url: String,
    pub notes: String,
}

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: String,
}

/// Compares two semantic versions without extra dependencies.
pub fn is_newer(latest: &str, current: &str) -> bool {
    fn parse(value: &str) -> Option<(u64, u64, u64)> {
        let trimmed = value.trim().trim_start_matches('v');
        let mut parts = trimmed.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next().unwrap_or("0").parse().ok()?;
        let patch = parts.next().unwrap_or("0").parse().ok()?;
        Some((major, minor, patch))
    }
    match (parse(latest), parse(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

/// Queries GitHub's public releases API. Called only on explicit request.
pub fn check(repository_url: &str, current_version: &str) -> Result<Option<ReleaseInfo>> {
    let base = repository_url.trim_end_matches('/');
    if !base.starts_with("https://github.com/") {
        return Err(SoftfernError::Network(
            "No repository configured. Set one in Settings → About.".to_owned(),
        ));
    }
    let url = format!("{base}/releases/latest");
    let response = ureq::get(&url)
        .set("Accept", "application/vnd.github+json")
        .set("User-Agent", "softfern-notes-update-check")
        .call()
        .map_err(|error| SoftfernError::Network(error.to_string()))?;
    let release: GithubRelease = response
        .into_json()
        .map_err(|error| SoftfernError::Network(error.to_string()))?;
    if is_newer(&release.tag_name, current_version) {
        Ok(Some(ReleaseInfo {
            version: release.tag_name,
            url: release.html_url,
            notes: release.body,
        }))
    } else {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison() {
        assert!(is_newer("v1.2.0", "1.1.9"));
        assert!(is_newer("0.4.1", "0.4.0"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("0.9.9", "1.0.0"));
        assert!(!is_newer("garbage", "1.0.0"));
    }

    #[test]
    fn refuses_unconfigured_repository() {
        assert!(check("", "1.0.0").is_err());
        assert!(check("https://example.com/a/b", "1.0.0").is_err());
    }
}
