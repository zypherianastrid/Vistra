use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};

use crate::error::{AppError, AppResult};

pub const GITHUB_REPO: &str = "zypherianastrid/Vistra";
pub const GITHUB_LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/zypherianastrid/Vistra/releases/latest";

const ALLOWED_DOWNLOAD_PREFIXES: &[&str] = &[
    "https://github.com/zypherianastrid/Vistra/releases/download/",
    "https://objects.githubusercontent.com/",
];

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubAsset {
    pub name: String,
    pub size: Option<u64>,
    pub digest: Option<String>,
    pub browser_download_url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubRelease {
    pub tag_name: String,
    pub name: Option<String>,
    pub html_url: String,
    pub body: Option<String>,
    pub published_at: Option<String>,
    #[serde(default)]
    pub assets: Vec<GitHubAsset>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_name: String,
    pub release_url: String,
    pub release_notes: String,
    pub published_at: Option<String>,
    pub asset_name: Option<String>,
    pub asset_size: Option<u64>,
    pub download_url: Option<String>,
    pub expected_sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgressEvent {
    pub stage: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: u8,
}

/// Parses a semantic version like "v0.4.2", "0.4.2", or "v1.2.3-beta.1" into (major, minor, patch).
pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next()?.trim();
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

/// Returns true strictly when `latest` is a higher major.minor.patch than `current`.
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(cur), Some(lat)) => lat > cur,
        _ => false,
    }
}

/// Extracts a normalized 64-character lowercase SHA-256 hex digest from GitHub's `sha256:<hex>`.
pub fn parse_sha256_digest(digest: Option<&str>) -> Option<String> {
    let raw = digest?.trim();
    let hex = raw
        .strip_prefix("sha256:")
        .or_else(|| raw.strip_prefix("SHA256:"))
        .unwrap_or(raw)
        .trim()
        .to_ascii_lowercase();
    if hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        Some(hex)
    } else {
        None
    }
}

/// Selects the Windows x64 NSIS setup installer asset from a GitHub Release.
pub fn select_setup_asset(assets: &[GitHubAsset]) -> Option<&GitHubAsset> {
    assets
        .iter()
        .find(|a| {
            let lower = a.name.to_ascii_lowercase();
            lower.ends_with("_x64-setup.exe") || lower.ends_with("-setup.exe")
        })
        .or_else(|| {
            assets.iter().find(|a| {
                let lower = a.name.to_ascii_lowercase();
                lower.ends_with(".exe") && lower.contains("setup")
            })
        })
        .or_else(|| {
            assets
                .iter()
                .find(|a| a.name.to_ascii_lowercase().ends_with(".exe"))
        })
}

pub fn is_allowed_download_url(url: &str, allow_localhost: bool) -> bool {
    if ALLOWED_DOWNLOAD_PREFIXES
        .iter()
        .any(|prefix| url.starts_with(prefix))
    {
        return true;
    }
    if allow_localhost
        && (url.starts_with("http://127.0.0.1:") || url.starts_with("http://localhost:"))
    {
        return true;
    }
    false
}

fn sanitize_asset_filename(name: &str) -> AppResult<String> {
    let clean = name.trim();
    if clean.is_empty()
        || clean.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        || clean.contains("..")
        || !clean.to_ascii_lowercase().ends_with(".exe")
    {
        return Err(AppError::InvalidPath(format!(
            "Invalid installer filename: {name}"
        )));
    }
    Ok(clean.to_string())
}

fn to_hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

pub fn check_for_update_from_url(
    api_url: &str,
    current_version: &str,
) -> AppResult<UpdateCheckResult> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(15))
        .build();

    let resp = agent
        .get(api_url)
        .set("User-Agent", &format!("Vistra/{current_version}"))
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| AppError::Internal(format!("Gagal memeriksa pembaruan GitHub: {e}")))?;

    let release: GitHubRelease = resp
        .into_json()
        .map_err(|e| AppError::Internal(format!("Format respons GitHub tidak valid: {e}")))?;

    let latest_version = release.tag_name.trim().trim_start_matches(['v', 'V']).to_string();
    let update_available = is_newer_version(current_version, &latest_version);
    let asset = select_setup_asset(&release.assets);

    Ok(UpdateCheckResult {
        current_version: current_version.to_string(),
        latest_version: latest_version.clone(),
        update_available,
        release_name: release
            .name
            .unwrap_or_else(|| format!("Vistra v{latest_version}")),
        release_url: release.html_url,
        release_notes: release.body.unwrap_or_default(),
        published_at: release.published_at,
        asset_name: asset.map(|a| a.name.clone()),
        asset_size: asset.and_then(|a| a.size),
        download_url: asset.map(|a| a.browser_download_url.clone()),
        expected_sha256: asset.and_then(|a| parse_sha256_digest(a.digest.as_deref())),
    })
}

pub fn download_and_verify_update_to<F>(
    download_url: &str,
    expected_size: Option<u64>,
    expected_sha256: Option<&str>,
    dest_path: &Path,
    allow_localhost: bool,
    mut on_progress: F,
) -> AppResult<PathBuf>
where
    F: FnMut(u64, u64),
{
    if !is_allowed_download_url(download_url, allow_localhost) {
        return Err(AppError::InvalidPath(format!(
            "URL unduhan pembaruan tidak diizinkan: {download_url}"
        )));
    }
    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let tmp_path = dest_path.with_extension("exe.part");
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(60))
        .redirects(5)
        .build();

    let resp = agent
        .get(download_url)
        .set("User-Agent", &format!("Vistra/{}", env!("CARGO_PKG_VERSION")))
        .call()
        .map_err(|e| AppError::Internal(format!("Gagal mengunduh pembaruan: {e}")))?;

    let final_url = resp.get_url().to_string();
    if !is_allowed_download_url(&final_url, allow_localhost) {
        return Err(AppError::InvalidPath(format!(
            "URL redirect pembaruan tidak diizinkan: {final_url}"
        )));
    }

    let total_bytes = resp
        .header("content-length")
        .and_then(|v| v.parse::<u64>().ok())
        .or(expected_size)
        .unwrap_or(0);

    let mut reader = resp.into_reader();
    let mut file = File::create(&tmp_path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut downloaded: u64 = 0;

    let read_result = (|| -> AppResult<()> {
        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            file.write_all(&buf[..n])?;
            hasher.update(&buf[..n]);
            downloaded += n as u64;
            on_progress(downloaded, total_bytes);
        }
        file.flush()?;
        Ok(())
    })();

    drop(file);
    if let Err(err) = read_result {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    let actual_sha256 = to_hex_lower(&hasher.finalize());
    if let Some(expected) = parse_sha256_digest(expected_sha256) {
        if actual_sha256 != expected {
            let _ = fs::remove_file(&tmp_path);
            return Err(AppError::Internal(format!(
                "Verifikasi SHA-256 gagal (diharapkan {expected}, didapat {actual_sha256})"
            )));
        }
    }

    if dest_path.exists() {
        let _ = fs::remove_file(dest_path);
    }
    fs::rename(&tmp_path, dest_path)?;
    Ok(dest_path.to_path_buf())
}

#[tauri::command]
pub async fn check_for_update() -> AppResult<UpdateCheckResult> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    tokio::task::spawn_blocking(move || {
        check_for_update_from_url(GITHUB_LATEST_RELEASE_URL, &current)
    })
    .await
    .map_err(|e| AppError::Internal(format!("Task join error: {e}")))?
}

#[tauri::command]
pub async fn download_and_install_update(
    download_url: String,
    asset_name: String,
    expected_size: Option<u64>,
    expected_sha256: Option<String>,
    app: AppHandle,
) -> AppResult<String> {
    let safe_name = sanitize_asset_filename(&asset_name)?;
    let update_dir = std::env::temp_dir().join("Vistra-Update");
    let dest_path = update_dir.join(&safe_name);
    let app_for_progress = app.clone();

    let downloaded_path = tokio::task::spawn_blocking(move || {
        let mut last_pct: Option<u8> = None;
        download_and_verify_update_to(
            &download_url,
            expected_size,
            expected_sha256.as_deref(),
            &dest_path,
            false,
            |downloaded, total| {
                let percent = if total > 0 {
                    ((downloaded.saturating_mul(100)) / total).min(100) as u8
                } else {
                    0
                };
                if last_pct != Some(percent) || downloaded == total {
                    last_pct = Some(percent);
                    let _ = app_for_progress.emit(
                        "vistra://update-progress",
                        UpdateProgressEvent {
                            stage: "downloading".to_string(),
                            downloaded_bytes: downloaded,
                            total_bytes: total,
                            percent,
                        },
                    );
                }
            },
        )
    })
    .await
    .map_err(|e| AppError::Internal(format!("Task join error: {e}")))??;

    let _ = app.emit(
        "vistra://update-progress",
        UpdateProgressEvent {
            stage: "installing".to_string(),
            downloaded_bytes: expected_size.unwrap_or(0),
            total_bytes: expected_size.unwrap_or(0),
            percent: 100,
        },
    );

    let path_str = downloaded_path.to_string_lossy().to_string();

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new(&downloaded_path)
            .creation_flags(0x0000_0008) // DETACHED_PROCESS
            .spawn()
            .map_err(|e| AppError::Internal(format!("Gagal menjalankan installer: {e}")))?;

        let app_exit = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(350)).await;
            app_exit.exit(0);
        });
    }

    Ok(path_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;

    #[test]
    fn semver_parsing_and_comparison_work() {
        assert_eq!(parse_semver("0.4.2"), Some((0, 4, 2)));
        assert_eq!(parse_semver("v1.2.3"), Some((1, 2, 3)));
        assert_eq!(parse_semver("V2.0.1-beta.1"), Some((2, 0, 1)));
        assert_eq!(parse_semver("invalid"), None);
        assert!(is_newer_version("0.4.1", "0.4.2"));
        assert!(is_newer_version("0.4.2", "v0.5.0"));
        assert!(!is_newer_version("0.4.2", "v0.4.2"));
        assert!(!is_newer_version("0.4.2", "v0.4.1"));
    }

    #[test]
    fn download_url_allowlist_and_asset_selection_enforce_security() {
        assert!(is_allowed_download_url(
            "https://github.com/zypherianastrid/Vistra/releases/download/v0.4.1/Vistra_0.4.1_x64-setup.exe",
            false
        ));
        assert!(is_allowed_download_url(
            "https://objects.githubusercontent.com/github-production-release-asset-123/abc",
            false
        ));
        assert!(!is_allowed_download_url(
            "https://evil.example.com/Vistra_9.9.9_x64-setup.exe",
            false
        ));
        assert!(!is_allowed_download_url(
            "http://127.0.0.1:8080/setup.exe",
            false
        ));
        assert!(is_allowed_download_url(
            "http://127.0.0.1:8080/setup.exe",
            true
        ));

        let assets = vec![
            GitHubAsset {
                name: "Vistra_0.4.1_x64_en-US.msi".to_string(),
                size: Some(8978432),
                digest: None,
                browser_download_url: "https://github.com/zypherianastrid/Vistra/releases/download/v0.4.1/Vistra_0.4.1_x64_en-US.msi".to_string(),
            },
            GitHubAsset {
                name: "Vistra_0.4.1_x64-setup.exe".to_string(),
                size: Some(6253200),
                digest: Some("sha256:941d2b2c17a9589c925945368e4723343e09bc1e64f5fc63e15015cc43defce8".to_string()),
                browser_download_url: "https://github.com/zypherianastrid/Vistra/releases/download/v0.4.1/Vistra_0.4.1_x64-setup.exe".to_string(),
            },
        ];
        let picked = select_setup_asset(&assets).expect("should select nsis setup exe");
        assert_eq!(picked.name, "Vistra_0.4.1_x64-setup.exe");
        assert_eq!(
            parse_sha256_digest(picked.digest.as_deref()),
            Some("941d2b2c17a9589c925945368e4723343e09bc1e64f5fc63e15015cc43defce8".to_string())
        );
    }

    #[test]
    fn mock_http_update_server_downloads_and_verifies_sha256() {
        let payload = b"fake-vistra-installer-payload-bytes-for-test".to_vec();
        let expected_hex = to_hex_lower(&Sha256::digest(&payload));

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
        let port = listener.local_addr().expect("local_addr").port();
        let base = format!("http://127.0.0.1:{port}");
        let json_body = serde_json::json!({
            "tag_name": "v9.9.9",
            "name": "Vistra v9.9.9",
            "html_url": "https://github.com/zypherianastrid/Vistra/releases/tag/v9.9.9",
            "body": "Test release notes",
            "published_at": "2026-12-21T12:00:00Z",
            "assets": [{
                "name": "Vistra_9.9.9_x64-setup.exe",
                "size": payload.len(),
                "digest": format!("sha256:{expected_hex}"),
                "browser_download_url": format!("{base}/Vistra_9.9.9_x64-setup.exe")
            }]
        })
        .to_string();

        let payload_clone = payload.clone();
        let server_handle = std::thread::spawn(move || {
            for _ in 0..3 {
                let (mut stream, _) = listener.accept().expect("accept");
                let mut reader = BufReader::new(stream.try_clone().expect("clone"));
                let mut req_line = String::new();
                let _ = reader.read_line(&mut req_line);
                // Drain headers
                let mut line = String::new();
                loop {
                    line.clear();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                        break;
                    }
                }
                if req_line.contains("/releases/latest") {
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        json_body.len(),
                        json_body
                    );
                    let _ = stream.write_all(resp.as_bytes());
                } else {
                    let header = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        payload_clone.len()
                    );
                    let _ = stream.write_all(header.as_bytes());
                    let _ = stream.write_all(&payload_clone);
                }
            }
        });

        let check = check_for_update_from_url(&format!("{base}/releases/latest"), "0.4.2")
            .expect("check should succeed");
        assert!(check.update_available);
        assert_eq!(check.latest_version, "9.9.9");
        assert_eq!(check.expected_sha256.as_deref(), Some(expected_hex.as_str()));

        let dir = tempfile::tempdir().expect("tempdir");
        let dest = dir.path().join("Vistra_9.9.9_x64-setup.exe");
        let mut saw_progress = false;
        let saved = download_and_verify_update_to(
            check.download_url.as_deref().expect("download_url"),
            check.asset_size,
            check.expected_sha256.as_deref(),
            &dest,
            true,
            |d, t| {
                if d > 0 && t == payload.len() as u64 {
                    saw_progress = true;
                }
            },
        )
        .expect("verified download should succeed");
        assert!(saw_progress);
        assert_eq!(fs::read(saved).expect("read saved"), payload);

        // Tampered SHA-256 must fail verification and not overwrite dest
        let bad_dest = dir.path().join("tampered.exe");
        let err = download_and_verify_update_to(
            check.download_url.as_deref().expect("download_url"),
            check.asset_size,
            Some("0000000000000000000000000000000000000000000000000000000000000000"),
            &bad_dest,
            true,
            |_, _| {},
        );
        assert!(err.is_err());
        assert!(!bad_dest.exists());

        server_handle.join().expect("server thread");
    }

    #[test]
    fn live_github_releases_latest_api_check() {
        let res = check_for_update_from_url(GITHUB_LATEST_RELEASE_URL, "0.4.2")
            .expect("Live GitHub Releases API check should return 200 OK");
        assert!(!res.latest_version.is_empty());
        assert!(res.release_url.starts_with("https://github.com/zypherianastrid/Vistra/releases/"));
        assert!(res.asset_name.as_deref().is_some_and(|n| n.ends_with(".exe")));
        assert!(res.download_url.as_deref().is_some_and(|u| u.starts_with("https://github.com/zypherianastrid/Vistra/releases/download/")));
    }
}
