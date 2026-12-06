use crate::types::{GpuStatus, JobProgressEvent, MediaInfo};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};
use tauri_plugin_shell::process::CommandEvent;
use tauri_plugin_shell::ShellExt;

/// Detect available hardware H.264 encoder by running a tiny null encode test.
pub async fn detect_gpu_encoder(app: &AppHandle) -> GpuStatus {
    let candidates = [
        ("h264_nvenc", "GPU READY"),
        ("h264_videotoolbox", "GPU READY"),
    ];

    for (encoder, label) in candidates {
        let cmd = match app.shell().sidecar("ffmpeg") {
            Ok(c) => c,
            Err(_) => continue,
        };
        let output = cmd
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "nullsrc=s=128x128:d=0.1",
                "-c:v",
                encoder,
                "-f",
                "null",
                "-",
            ])
            .output()
            .await;

        if let Ok(out) = output {
            if out.status.success() {
                return GpuStatus {
                    available: true,
                    encoder: encoder.to_string(),
                    label: label.to_string(),
                };
            }
        }
    }

    GpuStatus {
        available: false,
        encoder: "libx264".to_string(),
        label: "CPU_MODE".to_string(),
    }
}

/// Probe media metadata via ffprobe sidecar.
pub async fn probe_media(app: &AppHandle, path: &str) -> Result<MediaInfo, String> {
    let p = Path::new(path);
    let file_name = p
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();
    let size_bytes = tokio::fs::metadata(p)
        .await
        .map(|m| m.len())
        .unwrap_or(0);

    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let cmd = app
        .shell()
        .sidecar("ffprobe")
        .map_err(|e| format!("ffprobe sidecar error: {e}"))?;

    let out = cmd
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
            path,
        ])
        .output()
        .await
        .map_err(|e| format!("Failed to execute ffprobe: {e}"))?;

    if !out.status.success() {
        let media_type = classify_by_ext(&ext);
        return Ok(MediaInfo {
            path: path.to_string(),
            file_name,
            size_bytes,
            duration_sec: 0.0,
            width: 0,
            height: 0,
            has_audio: media_type == "audio",
            has_alpha: ext == "png" || ext == "webp" || ext == "gif",
            codec: ext,
            media_type,
        });
    }

    let json: serde_json::Value =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("Invalid ffprobe JSON: {e}"))?;

    let duration_sec = json["format"]["duration"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);

    let streams = json["streams"].as_array();
    let mut width = 0u32;
    let mut height = 0u32;
    let mut has_audio = false;
    let mut has_video = false;
    let mut has_alpha = false;
    let mut codec = String::new();

    if let Some(streams) = streams {
        for s in streams {
            let codec_type = s["codec_type"].as_str().unwrap_or("");
            if codec_type == "video" && !has_video {
                has_video = true;
                width = s["width"].as_u64().unwrap_or(0) as u32;
                height = s["height"].as_u64().unwrap_or(0) as u32;
                codec = s["codec_name"].as_str().unwrap_or("").to_string();
                let pix_fmt = s["pix_fmt"].as_str().unwrap_or("");
                has_alpha = pix_fmt.contains("rgba")
                    || pix_fmt.contains("yuva")
                    || pix_fmt.contains("bgra")
                    || pix_fmt.contains("argb")
                    || pix_fmt.contains("abgr")
                    || pix_fmt.contains("pal8");
            } else if codec_type == "audio" {
                has_audio = true;
                if codec.is_empty() {
                    codec = s["codec_name"].as_str().unwrap_or("").to_string();
                }
            }
        }
    }

    let media_type = if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "bmp" | "tiff") {
        "image".to_string()
    } else if matches!(ext.as_str(), "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac") {
        "audio".to_string()
    } else if has_video || matches!(ext.as_str(), "mp4" | "mov" | "mkv" | "webm" | "avi" | "gif") {
        "video".to_string()
    } else if has_audio {
        "audio".to_string()
    } else {
        classify_by_ext(&ext)
    };

    Ok(MediaInfo {
        path: path.to_string(),
        file_name,
        size_bytes,
        duration_sec,
        width,
        height,
        has_audio,
        has_alpha,
        codec,
        media_type,
    })
}

fn classify_by_ext(ext: &str) -> String {
    match ext {
        "mp4" | "mov" | "mkv" | "webm" | "avi" | "gif" => "video".to_string(),
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "tiff" => "image".to_string(),
        "wav" | "flac" | "mp3" | "ogg" | "m4a" | "aac" => "audio".to_string(),
        _ => "unknown".to_string(),
    }
}

/// Run ffmpeg sidecar with `-progress pipe:1` and emit `job-progress` events.
pub async fn run_ffmpeg_with_progress(
    app: &AppHandle,
    job_id: &str,
    args: Vec<String>,
    duration_sec: f64,
    status_label: &str,
) -> Result<(), String> {
    let mut full_args = vec![
        "-y".to_string(),
        "-hide_banner".to_string(),
        "-loglevel".to_string(),
        "error".to_string(),
        "-progress".to_string(),
        "pipe:1".to_string(),
        "-nostats".to_string(),
    ];
    full_args.extend(args);

    let cmd = app
        .shell()
        .sidecar("ffmpeg")
        .map_err(|e| format!("ffmpeg sidecar error: {e}"))?;

    let (mut rx, _child) = cmd
        .args(full_args)
        .spawn()
        .map_err(|e| format!("Failed to spawn ffmpeg: {e}"))?;

    let mut stderr_buf = String::new();
    let mut exit_code: Option<i32> = None;

    while let Some(event) = rx.recv().await {
        match event {
            CommandEvent::Stdout(line_bytes) => {
                let text = String::from_utf8_lossy(&line_bytes);
                for line in text.lines() {
                    if let Some(val) = line.strip_prefix("out_time_us=") {
                        if let Ok(us) = val.trim().parse::<f64>() {
                            if duration_sec > 0.01 {
                                let pct = ((us / 1_000_000.0) / duration_sec * 100.0).clamp(0.0, 98.0);
                                let _ = app.emit(
                                    "job-progress",
                                    JobProgressEvent {
                                        job_id: job_id.to_string(),
                                        progress: pct,
                                        status: status_label.to_string(),
                                    },
                                );
                            }
                        }
                    } else if let Some(val) = line.strip_prefix("progress=") {
                        if val.trim() == "end" {
                            let _ = app.emit(
                                "job-progress",
                                JobProgressEvent {
                                    job_id: job_id.to_string(),
                                    progress: 99.0,
                                    status: status_label.to_string(),
                                },
                            );
                        }
                    }
                }
            }
            CommandEvent::Stderr(err_bytes) => {
                stderr_buf.push_str(&String::from_utf8_lossy(&err_bytes));
            }
            CommandEvent::Terminated(payload) => {
                exit_code = payload.code;
            }
            CommandEvent::Error(e) => {
                return Err(format!("ffmpeg process error: {e}"));
            }
            _ => {}
        }
    }

    if exit_code != Some(0) {
        let msg = stderr_buf.trim();
        return Err(if msg.is_empty() {
            format!("ffmpeg exited with code {:?}", exit_code)
        } else {
            format!("ffmpeg error: {msg}")
        });
    }

    Ok(())
}

/// Resolve output path either in the same folder (`<stem>_crushed.<ext>`) or in Downloads/CRUSH_00.
pub fn resolve_output_path(input_path: &str, ext: &str, same_folder: bool) -> Result<PathBuf, String> {
    let input = Path::new(input_path);
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");

    let target_dir = if same_folder {
        input
            .parent()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
    } else {
        let base = dirs::download_dir()
            .or_else(dirs::desktop_dir)
            .unwrap_or_else(|| PathBuf::from("."));
        let crush_dir = base.join("CRUSH_00");
        std::fs::create_dir_all(&crush_dir)
            .map_err(|e| format!("Failed to create output directory: {e}"))?;
        crush_dir
    };

    let clean_ext = ext.trim_start_matches('.');
    Ok(target_dir.join(format!("{stem}_crushed.{clean_ext}")))
}
