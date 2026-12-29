use crate::state::{AppContext, APP_VERSION};
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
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
    pub installer_sha256: Option<String>,
    pub edition: String,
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

#[derive(Debug, Deserialize)]
struct LatestManifest {
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    installer: Option<String>,
    #[serde(default)]
    sha256: Option<String>,
    #[serde(default)]
    size: Option<u64>,
    #[serde(default)]
    url: Option<String>,
}

fn empty_error(edition: &str, msg: String) -> UpdateCheckResult {
    UpdateCheckResult {
        current_version: APP_VERSION.to_string(),
        latest_version: None,
        update_available: false,
        release_url: None,
        release_notes: None,
        installer_url: None,
        installer_name: None,
        installer_size: None,
        installer_sha256: None,
        edition: edition.to_string(),
        error: Some(msg),
    }
}

pub async fn check_github_release(ctx: &AppContext) -> UpdateCheckResult {
    check_github_release_for(ctx, "slint").await
}

pub async fn check_github_release_for(ctx: &AppContext, edition: &str) -> UpdateCheckResult {
    let norm_edition = if edition.trim().eq_ignore_ascii_case("webview") {
        "webview"
    } else {
        "slint"
    };

    let repo = {
        let cfg = ctx.config.read().await;
        cfg.updater.github_repo.trim().to_string()
    };

    if repo.is_empty() || !repo.contains('/') {
        return empty_error(norm_edition, "Invalid GitHub repository setting".to_string());
    }

    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let response = match ctx
        .http_client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => return empty_error(norm_edition, format!("Network error checking updates: {e}")),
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
            installer_sha256: None,
            edition: norm_edition.to_string(),
            error: None,
        };
    }

    if !response.status().is_success() {
        return empty_error(
            norm_edition,
            format!("GitHub API returned HTTP {}", response.status()),
        );
    }

    let rel = match response.json::<GithubRelease>().await {
        Ok(r) => r,
        Err(e) => return empty_error(norm_edition, format!("Failed parsing release metadata: {e}")),
    };

    let manifest_name = if norm_edition == "webview" {
        "latest-webview.json"
    } else {
        "latest.json"
    };

    let mut manifest_sha256 = None;
    let mut manifest_url = None;
    let mut manifest_name_override = None;
    let mut manifest_size = None;
    let mut manifest_ver = None;

    if let Some(m_asset) = rel.assets.iter().find(|a| a.name.eq_ignore_ascii_case(manifest_name)) {
        if let Ok(resp) = ctx.http_client.get(&m_asset.browser_download_url).send().await {
            if resp.status().is_success() {
                if let Ok(m) = resp.json::<LatestManifest>().await {
                    manifest_sha256 = m.sha256.filter(|s| s.trim().len() == 64);
                    manifest_url = m.url;
                    manifest_name_override = m.installer;
                    manifest_size = m.size;
                    manifest_ver = m.version;
                }
            }
        }
    }

    let clean_latest = manifest_ver
        .as_deref()
        .unwrap_or(&rel.tag_name)
        .trim_start_matches(['v', 'V'])
        .to_string();
    let update_available = match (Version::parse(&clean_latest), Version::parse(APP_VERSION)) {
        (Ok(latest), Ok(current)) => latest > current,
        _ => false,
    };

    let exe_asset = if norm_edition == "webview" {
        rel.assets
            .iter()
            .find(|a| {
                let low = a.name.to_ascii_lowercase();
                low.contains("webview") && low.ends_with(".exe")
            })
            .or_else(|| {
                rel.assets
                    .iter()
                    .find(|a| a.name.to_ascii_lowercase().ends_with("-setup.exe"))
            })
    } else {
        rel.assets
            .iter()
            .find(|a| {
                let low = a.name.to_ascii_lowercase();
                !low.contains("webview") && low.ends_with("-setup.exe")
            })
            .or_else(|| {
                rel.assets
                    .iter()
                    .find(|a| a.name.to_ascii_lowercase().ends_with(".exe"))
            })
    };

    UpdateCheckResult {
        current_version: APP_VERSION.to_string(),
        latest_version: Some(clean_latest),
        update_available,
        release_url: Some(rel.html_url),
        release_notes: rel.body,
        installer_url: manifest_url.or_else(|| exe_asset.map(|a| a.browser_download_url.clone())),
        installer_name: manifest_name_override.or_else(|| exe_asset.map(|a| a.name.clone())),
        installer_size: manifest_size.or_else(|| exe_asset.map(|a| a.size)),
        installer_sha256: manifest_sha256,
        edition: norm_edition.to_string(),
        error: None,
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

pub async fn download_installer(
    client: &reqwest::Client,
    url: &str,
    filename: &str,
) -> Result<PathBuf, String> {
    download_installer_verified(client, url, filename, None).await
}

/// Downloads installer into the user's `Downloads` folder (less likely to trigger temp-dir ML
/// heuristics in Defender than `%TEMP%`) and optionally verifies its SHA-256 checksum.
pub async fn download_installer_verified(
    client: &reqwest::Client,
    url: &str,
    filename: &str,
    expected_sha256: Option<&str>,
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

    if let Some(expected) = expected_sha256.map(|s| s.trim().to_ascii_lowercase()) {
        if expected.len() == 64 {
            let actual = sha256_hex(&bytes);
            if actual != expected {
                return Err(format!(
                    "Checksum SHA-256 tidak cocok! Unduhan dibatalkan (diharapkan {}, diterima {}).",
                    &expected[..12],
                    &actual[..12]
                ));
            }
        }
    }

    let dir = dirs::download_dir()
        .unwrap_or_else(|| std::env::temp_dir().join("FormingeOverlay-update"));
    std::fs::create_dir_all(&dir).map_err(|e| format!("Gagal membuat folder unduhan: {e}"))?;
    let path = dir.join(safe_name);
    std::fs::write(&path, &bytes).map_err(|e| format!("Gagal menyimpan installer: {e}"))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions() {
        assert!(Version::parse("1.4.0").unwrap() > Version::parse("1.3.0").unwrap());
        assert!(Version::parse("0.1.0").unwrap() <= Version::parse("0.1.0").unwrap());
    }

    #[test]
    fn verifies_sha256_hex_digest() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
