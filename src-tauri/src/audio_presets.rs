use crate::ffmpeg::{probe_media, resolve_output_path, run_ffmpeg_with_progress};
use crate::types::{JobRequest, JobResult};
use crate::video_presets::build_result;
use tauri::AppHandle;

pub async fn process_audio_preset(app: &AppHandle, req: &JobRequest) -> Result<JobResult, String> {
    let info = probe_media(app, &req.input_path).await?;
    let duration = info.duration_sec.max(0.5);

    let (ext, args, badge) = match req.preset.as_str() {
        "mp3_320k" => {
            let out_path = resolve_output_path(&req.input_path, "mp3", req.same_folder)?;
            let out_str = out_path.to_string_lossy().to_string();
            let args = vec![
                "-i".to_string(),
                req.input_path.clone(),
                "-vn".to_string(),
                "-c:a".to_string(),
                "libmp3lame".to_string(),
                "-b:a".to_string(),
                "320k".to_string(),
                out_str.clone(),
            ];
            (out_path, args, "MP3_320K")
        }
        "clean_wav" => {
            let out_path = resolve_output_path(&req.input_path, "wav", req.same_folder)?;
            let out_str = out_path.to_string_lossy().to_string();
            let args = vec![
                "-i".to_string(),
                req.input_path.clone(),
                "-vn".to_string(),
                "-c:a".to_string(),
                "pcm_s16le".to_string(),
                "-ar".to_string(),
                "44100".to_string(),
                "-ac".to_string(),
                "2".to_string(),
                out_str.clone(),
            ];
            (out_path, args, "WAV_16B_44.1K")
        }
        other => return Err(format!("Unknown audio preset: {other}")),
    };

    run_ffmpeg_with_progress(app, &req.job_id, args, duration, badge).await?;

    let out_size = tokio::fs::metadata(&ext)
        .await
        .map(|m| m.len())
        .unwrap_or(0);

    Ok(build_result(
        req,
        info.size_bytes,
        ext.to_string_lossy().to_string(),
        out_size,
        Some(badge.to_string()),
    ))
}
