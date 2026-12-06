mod audio_presets;
mod ffmpeg;
mod image_presets;
mod tg_pack;
mod types;
mod updater;
mod video_presets;

use crate::types::{GpuStatus, JobRequest, JobResult, MediaInfo};
use std::sync::Arc;
use tauri::{AppHandle, State};
use tokio::sync::OnceCell;

struct AppState {
    gpu_status: Arc<OnceCell<GpuStatus>>,
}

#[tauri::command]
async fn get_gpu_status(app: AppHandle, state: State<'_, AppState>) -> Result<GpuStatus, String> {
    let status = state
        .gpu_status
        .get_or_init(|| async { ffmpeg::detect_gpu_encoder(&app).await })
        .await;
    Ok(status.clone())
}

#[tauri::command]
async fn probe_file(app: AppHandle, path: String) -> Result<MediaInfo, String> {
    ffmpeg::probe_media(&app, &path).await
}

#[tauri::command]
async fn crush_file(
    app: AppHandle,
    state: State<'_, AppState>,
    request: JobRequest,
) -> Result<JobResult, String> {
    let gpu = state
        .gpu_status
        .get_or_init(|| async { ffmpeg::detect_gpu_encoder(&app).await })
        .await;

    let effective_mode = if request.mode == "auto" {
        let info = ffmpeg::probe_media(&app, &request.input_path).await?;
        info.media_type
    } else {
        request.mode.clone()
    };

    match effective_mode.as_str() {
        "video" => {
            let mut req = request.clone();
            if req.mode == "auto" {
                req.preset = "discord_tg".to_string();
            }
            video_presets::process_video_preset(&app, &req, gpu).await
        }
        "image" => {
            let mut req = request.clone();
            if req.mode == "auto" {
                req.preset = "webp_82".to_string();
            }
            image_presets::process_image_preset(&app, &req).await
        }
        "audio" => {
            let mut req = request.clone();
            if req.mode == "auto" {
                req.preset = "mp3_320k".to_string();
            }
            audio_presets::process_audio_preset(&app, &req).await
        }
        "tg_pack" => tg_pack::process_tg_pack_preset(&app, &request).await,
        other => Err(format!("Unsupported media mode: {other}")),
    }
}

#[tauri::command]
async fn reveal_in_folder(path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .args(["/select,", &path])
            .spawn()
            .map_err(|e| format!("Failed to open Explorer: {e}"))?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .args(["-R", &path])
            .spawn()
            .map_err(|e| format!("Failed to open Finder: {e}"))?;
    }
    #[cfg(target_os = "linux")]
    {
        let parent = std::path::Path::new(&path)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or(path);
        std::process::Command::new("xdg-open")
            .arg(&parent)
            .spawn()
            .map_err(|e| format!("Failed to open file manager: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
async fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
async fn check_git_update(repo: String) -> Result<updater::UpdateInfo, String> {
    updater::check_github_release(&repo).await
}

#[tauri::command]
async fn download_git_update(asset_url: String, asset_name: String) -> Result<String, String> {
    updater::download_and_launch(&asset_url, &asset_name).await
}

#[tauri::command]
async fn open_external_url(url: String) -> Result<(), String> {
    updater::open_url(&url)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .manage(AppState {
            gpu_status: Arc::new(OnceCell::new()),
        })
        .invoke_handler(tauri::generate_handler![
            get_gpu_status,
            probe_file,
            crush_file,
            reveal_in_folder,
            get_app_version,
            check_git_update,
            download_git_update,
            open_external_url
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
