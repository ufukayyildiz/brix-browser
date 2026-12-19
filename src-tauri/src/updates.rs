#[cfg(not(brix_app_store))]
use serde::Deserialize;
use serde::Serialize;
#[cfg(not(brix_app_store))]
use std::time::Duration;

#[cfg(not(brix_app_store))]
const RELEASE_ORIGIN: &str = "https://brix-browser-updates.devfox.workers.dev";

#[derive(Deserialize)]
#[cfg(not(brix_app_store))]
struct Release {
    version: String,
    url: String,
    #[serde(rename = "downloadUrl")]
    download_url: String,
    sha256: String,
    size: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStatus {
    pub status: &'static str,
    pub version: Option<String>,
}

#[cfg(not(brix_app_store))]
fn evaluate(current: &str, release: Release) -> Result<UpdateStatus, String> {
    let current = semver::Version::parse(current).map_err(|_| "error.updateCurrentVersion")?;
    let published = semver::Version::parse(&release.version)
        .map_err(|_| "error.updateReleaseVersion")?;
    let valid_link = |value: &str, path: String| {
        url::Url::parse(value).is_ok_and(|url| {
            url.origin().ascii_serialization() == RELEASE_ORIGIN
                && url.username().is_empty()
                && url.password().is_none()
                && url.query().is_none()
                && url.fragment().is_none()
                && url.path() == path
        })
    };
    if !valid_link(&release.url, format!("/releases/{published}"))
        || !valid_link(
            &release.download_url,
            format!(
                "/downloads/{published}/{}/{}",
                platform(),
                std::env::consts::ARCH
            ),
        )
        || release.sha256.len() != 64
        || !release
            .sha256
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        || release.size == 0
    {
        return Err("error.updateOrigin".into());
    }
    if !published.pre.is_empty() {
        return Ok(UpdateStatus {
            status: "unavailable",
            version: None,
        });
    }
    Ok(UpdateStatus {
        status: if published > current {
            "available"
        } else {
            "current"
        },
        version: Some(published.to_string()),
    })
}

#[cfg(not(brix_app_store))]
fn platform() -> &'static str {
    match std::env::consts::OS {
        "macos" => "macos",
        "windows" => "windows",
        _ => "linux",
    }
}

#[cfg(not(brix_app_store))]
pub async fn check(current: &str) -> Result<UpdateStatus, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(format!("Brix-Browser/{current}"))
        .build()
        .map_err(|_| "error.updateClient")?;
    let response = client
        .get(format!("{RELEASE_ORIGIN}/v1/releases/latest"))
        .query(&[("platform", platform()), ("arch", std::env::consts::ARCH)])
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|_| "error.updateConnection")?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(UpdateStatus {
            status: "unavailable",
            version: None,
        });
    }
    if response.status() == reqwest::StatusCode::FORBIDDEN
        || response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS
    {
        return Err("error.updateBusy".into());
    }
    let release = response
        .error_for_status()
        .map_err(|_| "error.updateUnavailable")?
        .json::<Release>()
        .await
        .map_err(|_| "error.updateUnreadable")?;
    evaluate(current, release)
}

#[cfg(all(test, not(brix_app_store)))]
mod tests {
    use super::*;
    fn release(version: &str) -> Release {
        Release {
            version: version.into(),
            url: format!("{RELEASE_ORIGIN}/releases/{version}"),
            download_url: format!(
                "{RELEASE_ORIGIN}/downloads/{version}/{}/{}",
                platform(),
                std::env::consts::ARCH
            ),
            sha256: "a".repeat(64),
            size: 123,
        }
    }
    #[test]
    fn compares_versions_numerically_and_never_offers_downgrades() {
        assert_eq!(
            evaluate("0.1.9", release("0.1.10")).unwrap().status,
            "available"
        );
        for tag in ["0.1.9", "0.1.8"] {
            let result = evaluate("0.1.9", release(tag)).unwrap();
            assert_eq!(result.status, "current");
        }
    }
    #[test]
    fn rejects_foreign_release_links_and_unpublished_releases() {
        let mut foreign = release("1.0.0");
        foreign.url = "https://example.com/download".into();
        assert!(evaluate("0.1.1", foreign).is_err());
        let draft = release("1.0.0-beta.1");
        assert_eq!(evaluate("0.1.1", draft).unwrap().status, "unavailable");
        assert!(evaluate("0.1.1", release("not-a-version")).is_err());
        let mut credentials = release("1.0.0");
        credentials.download_url = format!(
            "https://user:pass@brix-browser-updates.devfox.workers.dev/downloads/1.0.0/{}/{}",
            platform(),
            std::env::consts::ARCH
        );
        assert!(evaluate("0.1.1", credentials).is_err());
    }
}
