use std::time::Duration;

use semver::Version;
use serde::Deserialize;

const RELEASE_API: &str = "https://api.github.com/repos/RohitNale/aegispq/releases/latest";
const RELEASE_PATH_PREFIX: &str = "/RohitNale/aegispq/releases/";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseCheck {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_url: String,
    pub checksums_url: Option<String>,
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: String,
    assets: Vec<ReleaseAsset>,
}

#[derive(Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
}

pub async fn check_latest_release() -> Result<ReleaseCheck, String> {
    let user_agent = format!("AegisPQ/{}", env!("CARGO_PKG_VERSION"));
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .build()
        .map_err(|error| format!("Could not initialize the update check: {error}"))?;
    let release = client
        .get(RELEASE_API)
        .header(reqwest::header::USER_AGENT, user_agent)
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .await
        .map_err(|error| format!("Could not reach GitHub Releases: {error}"))?
        .error_for_status()
        .map_err(|error| format!("GitHub Releases returned an error: {error}"))?
        .json::<GitHubRelease>()
        .await
        .map_err(|error| format!("GitHub returned an invalid release response: {error}"))?;

    let release_url = validate_release_url(&release.html_url)
        .ok_or_else(|| "GitHub returned an unexpected release URL.".to_owned())?;
    let latest_version = release
        .tag_name
        .strip_prefix('v')
        .unwrap_or(&release.tag_name);
    let latest = Version::parse(latest_version).map_err(|_| {
        format!(
            "GitHub returned an invalid release tag: {}",
            release.tag_name
        )
    })?;
    let current = Version::parse(env!("CARGO_PKG_VERSION"))
        .map_err(|_| "The installed application version is invalid.".to_owned())?;
    let checksums_url = release
        .assets
        .iter()
        .find(|asset| matches!(asset.name.as_str(), "SHA256SUMS.txt" | "SHA256SUMS"))
        .and_then(|asset| validate_release_url(&asset.browser_download_url));

    Ok(ReleaseCheck {
        current_version: current.to_string(),
        latest_version: latest.to_string(),
        update_available: latest > current,
        release_url,
        checksums_url,
    })
}

fn validate_release_url(value: &str) -> Option<String> {
    let url = reqwest::Url::parse(value).ok()?;
    (url.scheme() == "https"
        && url.host_str() == Some("github.com")
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.path().starts_with(RELEASE_PATH_PREFIX))
    .then(|| url.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_https_links_to_this_github_release() {
        assert!(
            validate_release_url("https://github.com/RohitNale/aegispq/releases/tag/v0.2.0")
                .is_some()
        );
        assert!(
            validate_release_url("http://github.com/RohitNale/aegispq/releases/tag/v0.2.0")
                .is_none()
        );
        assert!(
            validate_release_url(
                "https://github.com.evil.invalid/RohitNale/aegispq/releases/tag/v0.2.0"
            )
            .is_none()
        );
        assert!(
            validate_release_url("https://github.com/other/project/releases/tag/v0.2.0").is_none()
        );
    }
}
