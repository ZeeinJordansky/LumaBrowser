use serde::Deserialize;
use std::time::Duration;

const RELEASE_API: &str =
    "https://api.github.com/repos/ZeeinJordansky/LumaBrowser/releases/latest";

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub version: String,
    pub url: String,
    pub notes: String,
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: String,
    draft: bool,
    prerelease: bool,
}

pub fn check_for_updates(current_version: &str) -> Result<Option<UpdateInfo>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(8)))
        .build()
        .into();

    let response = agent
        .get(RELEASE_API)
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", "LumaBrowser-Updater")
        .call()
        .map_err(|error| format!("GitHub update check failed: {error}"))?;

    let release: GitHubRelease = response
        .into_body()
        .read_json()
        .map_err(|error| format!("Could not parse update metadata: {error}"))?;

    if release.draft || release.prerelease {
        return Ok(None);
    }

    let remote = release.tag_name.trim_start_matches('v');
    let current = current_version.trim_start_matches('v');

    let remote_version = semver::Version::parse(remote)
        .map_err(|error| format!("Invalid release version: {error}"))?;
    let current_version = semver::Version::parse(current)
        .map_err(|error| format!("Invalid installed version: {error}"))?;

    if remote_version > current_version {
        Ok(Some(UpdateInfo {
            version: remote_version.to_string(),
            url: release.html_url,
            notes: release.body,
        }))
    } else {
        Ok(None)
    }
}
