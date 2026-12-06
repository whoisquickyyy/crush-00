use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_url: String,
    pub asset_url: Option<String>,
    pub asset_name: Option<String>,
    pub notes: String,
}

pub fn normalize_repo(input: &str) -> Result<String, String> {
    let trimmed = input.trim().trim_end_matches('/');
    let trimmed = trimmed.strip_suffix(".git").unwrap_or(trimmed);

    let repo_part = if let Some(rest) = trimmed.strip_prefix("https://github.com/") {
        rest
    } else if let Some(rest) = trimmed.strip_prefix("http://github.com/") {
        rest
    } else if let Some(rest) = trimmed.strip_prefix("git@github.com:") {
        rest
    } else {
        trimmed
    };

    let parts: Vec<&str> = repo_part.split('/').filter(|s| !s.is_empty()).collect();
    if parts.len() < 2 {
        return Err("Invalid GitHub repository format. Expected owner/repo".to_string());
    }
    Ok(format!("{}/{}", parts[0], parts[1]))
}

fn parse_semver(v: &str) -> (u64, u64, u64) {
    let clean = v.trim().trim_start_matches('v').split('-').next().unwrap_or("0.0.0");
    let mut nums = clean.split('.').map(|s| s.parse::<u64>().unwrap_or(0));
    (
        nums.next().unwrap_or(0),
        nums.next().unwrap_or(0),
        nums.next().unwrap_or(0),
    )
}

pub async fn check_github_release(repo_input: &str) -> Result<UpdateInfo, String> {
    let repo = normalize_repo(repo_input)?;
    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let current_version = env!("CARGO_PKG_VERSION").to_string();

    let client = reqwest::Client::builder()
        .user_agent(format!("CRUSH-00/{current_version}"))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let resp = client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        return Err(format!("GitHub API returned {status} for {repo}"));
    }

    let json: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Invalid GitHub JSON: {e}"))?;

    let tag_name = json["tag_name"].as_str().unwrap_or("0.0.0");
    let latest_version = tag_name.trim_start_matches('v').to_string();
    let release_url = json["html_url"]
        .as_str()
        .unwrap_or("")
        .to_string();
    let notes = json["body"].as_str().unwrap_or("").to_string();

    let update_available = parse_semver(&latest_version) > parse_semver(&current_version);

    let (asset_url, asset_name) = pick_platform_asset(json["assets"].as_array());

    Ok(UpdateInfo {
        current_version,
        latest_version,
        update_available,
        release_url,
        asset_url,
        asset_name,
        notes,
    })
}

fn pick_platform_asset(assets: Option<&Vec<serde_json::Value>>) -> (Option<String>, Option<String>) {
    let Some(list) = assets else {
        return (None, None);
    };

    let preferred_exts: &[&str] = if cfg!(target_os = "windows") {
        &[".exe", ".msi", ".zip"]
    } else if cfg!(target_os = "macos") {
        &[".dmg", ".app.tar.gz", ".zip"]
    } else {
        &[".AppImage", ".deb", ".tar.gz"]
    };

    for ext in preferred_exts {
        for item in list {
            let name = item["name"].as_str().unwrap_or("");
            if name.to_lowercase().ends_with(&ext.to_lowercase()) {
                if let Some(dl) = item["browser_download_url"].as_str() {
                    return (Some(dl.to_string()), Some(name.to_string()));
                }
            }
        }
    }

    (None, None)
}

pub async fn download_and_launch(asset_url: &str, asset_name: &str) -> Result<String, String> {
    let current_version = env!("CARGO_PKG_VERSION");
    let client = reqwest::Client::builder()
        .user_agent(format!("CRUSH-00/{current_version}"))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let resp = client
        .get(asset_url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Download failed with status {}", resp.status()));
    }

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Failed reading update bytes: {e}"))?;

    let base_dir = dirs::download_dir()
        .or_else(dirs::desktop_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    let update_dir = base_dir.join("CRUSH_00_updates");
    tokio::fs::create_dir_all(&update_dir)
        .await
        .map_err(|e| format!("Failed creating update dir: {e}"))?;

    let safe_name = std::path::Path::new(asset_name)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("crush_update.bin");
    let dest = update_dir.join(safe_name);

    tokio::fs::write(&dest, &bytes)
        .await
        .map_err(|e| format!("Failed writing update file: {e}"))?;

    let dest_str = dest.to_string_lossy().to_string();

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &dest_str])
            .spawn()
            .map_err(|e| format!("Failed launching installer: {e}"))?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&dest_str)
            .spawn()
            .map_err(|e| format!("Failed opening update: {e}"))?;
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&dest_str)
            .spawn()
            .map_err(|e| format!("Failed opening update: {e}"))?;
    }

    Ok(dest_str)
}

pub fn open_url(url: &str) -> Result<(), String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("Invalid URL scheme".to_string());
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn()
            .map_err(|e| format!("Failed opening URL: {e}"))?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(url)
            .spawn()
            .map_err(|e| format!("Failed opening URL: {e}"))?;
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map_err(|e| format!("Failed opening URL: {e}"))?;
    }
    Ok(())
}
