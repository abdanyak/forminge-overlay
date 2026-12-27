use crate::state::{AppContext, APP_VERSION};
use semver::Version;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub release_url: Option<String>,
    pub release_notes: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
    body: Option<String>,
}

pub async fn check_github_release(ctx: &AppContext) -> UpdateCheckResult {
    let repo = {
        let cfg = ctx.config.read().await;
        cfg.updater.github_repo.trim().to_string()
    };

    if repo.is_empty() || !repo.contains('/') {
        return UpdateCheckResult {
            current_version: APP_VERSION.to_string(),
            latest_version: None,
            update_available: false,
            release_url: None,
            release_notes: None,
            error: Some("Invalid GitHub repository setting".to_string()),
        };
    }

    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let resp = ctx
        .http_client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await;

    let response = match resp {
        Ok(r) => r,
        Err(e) => {
            return UpdateCheckResult {
                current_version: APP_VERSION.to_string(),
                latest_version: None,
                update_available: false,
                release_url: None,
                release_notes: None,
                error: Some(format!("Network error checking updates: {e}")),
            };
        }
    };

    if response.status().as_u16() == 404 {
        return UpdateCheckResult {
            current_version: APP_VERSION.to_string(),
            latest_version: None,
            update_available: false,
            release_url: Some(format!("https://github.com/{repo}/releases")),
            release_notes: None,
            error: None, // No published releases yet
        };
    }

    if !response.status().is_success() {
        return UpdateCheckResult {
            current_version: APP_VERSION.to_string(),
            latest_version: None,
            update_available: false,
            release_url: None,
            release_notes: None,
            error: Some(format!("GitHub API returned HTTP {}", response.status())),
        };
    }

    let rel = match response.json::<GithubRelease>().await {
        Ok(r) => r,
        Err(e) => {
            return UpdateCheckResult {
                current_version: APP_VERSION.to_string(),
                latest_version: None,
                update_available: false,
                release_url: None,
                release_notes: None,
                error: Some(format!("Failed parsing release metadata: {e}")),
            };
        }
    };

    let clean_latest = rel.tag_name.trim_start_matches(['v', 'V']);
    let update_available = match (Version::parse(clean_latest), Version::parse(APP_VERSION)) {
        (Ok(latest), Ok(current)) => latest > current,
        _ => false,
    };

    UpdateCheckResult {
        current_version: APP_VERSION.to_string(),
        latest_version: Some(clean_latest.to_string()),
        update_available,
        release_url: Some(rel.html_url),
        release_notes: rel.body,
        error: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions() {
        assert!(Version::parse("0.2.0").unwrap() > Version::parse("0.1.0").unwrap());
        assert!(Version::parse("0.1.0").unwrap() <= Version::parse("0.1.0").unwrap());
    }
}
