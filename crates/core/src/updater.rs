use crate::state::{AppContext, APP_VERSION};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub release_url: Option<String>,
    pub release_notes: Option<String>,
    pub installer_url: Option<String>,
    pub installer_name: Option<String>,
    pub installer_size: Option<u64>,
    pub error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
    body: Option<String>,
    #[serde(default)]
    assets: Vec<GithubAsset>,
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
            installer_url: None,
            installer_name: None,
            installer_size: None,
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
                installer_url: None,
                installer_name: None,
                installer_size: None,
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
            installer_url: None,
            installer_name: None,
            installer_size: None,
            error: None,
        };
    }

    if !response.status().is_success() {
        return UpdateCheckResult {
            current_version: APP_VERSION.to_string(),
            latest_version: None,
            update_available: false,
            release_url: None,
            release_notes: None,
            installer_url: None,
            installer_name: None,
            installer_size: None,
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
                installer_url: None,
                installer_name: None,
                installer_size: None,
                error: Some(format!("Failed parsing release metadata: {e}")),
            };
        }
    };

    let clean_latest = rel.tag_name.trim_start_matches(['v', 'V']);
    let update_available = match (Version::parse(clean_latest), Version::parse(APP_VERSION)) {
        (Ok(latest), Ok(current)) => latest > current,
        _ => false,
    };

    let exe_asset = rel
        .assets
        .iter()
        .find(|a| a.name.to_ascii_lowercase().ends_with("-setup.exe"))
        .or_else(|| {
            rel.assets
                .iter()
                .find(|a| a.name.to_ascii_lowercase().ends_with(".exe"))
        });

    UpdateCheckResult {
        current_version: APP_VERSION.to_string(),
        latest_version: Some(clean_latest.to_string()),
        update_available,
        release_url: Some(rel.html_url),
        release_notes: rel.body,
        installer_url: exe_asset.map(|a| a.browser_download_url.clone()),
        installer_name: exe_asset.map(|a| a.name.clone()),
        installer_size: exe_asset.map(|a| a.size),
        error: None,
    }
}

pub async fn download_installer(
    client: &reqwest::Client,
    url: &str,
    filename: &str,
) -> Result<PathBuf, String> {
    if !url.starts_with("https://") {
        return Err("Installer URL harus menggunakan HTTPS".to_string());
    }
    let safe_name: String = filename
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    if safe_name.is_empty() || !safe_name.to_ascii_lowercase().ends_with(".exe") {
        return Err("Nama file installer tidak valid".to_string());
    }

    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Gagal mengunduh update: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Unduhan update gagal (HTTP {})", resp.status()));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Gagal membaca file update: {e}"))?;
    if bytes.len() < 100_000 {
        return Err("File installer terlalu kecil atau rusak".to_string());
    }

    let dir = std::env::temp_dir().join("FormingeOverlay-update");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Gagal membuat folder temp: {e}"))?;
    let path = dir.join(safe_name);
    std::fs::write(&path, &bytes).map_err(|e| format!("Gagal menyimpan installer: {e}"))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions() {
        assert!(Version::parse("1.0.0").unwrap() > Version::parse("0.6.0").unwrap());
        assert!(Version::parse("0.1.0").unwrap() <= Version::parse("0.1.0").unwrap());
    }
}
