use crate::ffmpeg::{probe_media, resolve_output_path, run_ffmpeg_with_progress};
use crate::types::{GpuStatus, JobRequest, JobResult};
use tauri::AppHandle;

pub async fn process_video_preset(
    app: &AppHandle,
    req: &JobRequest,
    gpu: &GpuStatus,
) -> Result<JobResult, String> {
    let info = probe_media(app, &req.input_path).await?;
    let duration = info.duration_sec.max(0.5);

    match req.preset.as_str() {
        "discord_tg" => crush_to_size_limit(app, req, &info, duration, gpu).await,
        "web_h264" => crush_web_h264(app, req, &info, duration, gpu).await,
        "loop_media" => crush_loop_media(app, req, &info, duration).await,
        "extract_audio" => extract_audio(app, req, &info, duration).await,
        other => Err(format!("Unknown video preset: {other}")),
    }
}

async fn crush_to_size_limit(
    app: &AppHandle,
    req: &JobRequest,
    info: &crate::types::MediaInfo,
    duration: f64,
    gpu: &GpuStatus,
) -> Result<JobResult, String> {
    let limit_mb = req.target_mb.unwrap_or(10);
    let max_bytes = (limit_mb as u64) * 1024 * 1024;
    // 5% container/muxer safety margin
    let target_kb = (limit_mb as f64) * 1024.0 * 0.94;
    let audio_kbps: f64 = if info.has_audio {
        if duration > 120.0 { 64.0 } else { 96.0 }
    } else {
        0.0
    };

    let mut video_kbps = ((target_kb * 8.0) / duration) - audio_kbps;
    if video_kbps < 90.0 {
        video_kbps = 90.0;
    }

    let out_path = resolve_output_path(&req.input_path, "mp4", req.same_folder)?;
    let out_str = out_path.to_string_lossy().to_string();

    for attempt in 0..2 {
        let current_kbps = if attempt == 0 {
            video_kbps
        } else {
            (video_kbps * 0.78).max(70.0)
        };
        let maxrate_kbps = (current_kbps * 1.35).round() as u32;
        let bufsize_kbps = (current_kbps * 2.0).round() as u32;
        let v_kbps_int = current_kbps.round() as u32;

        let mut args = vec!["-i".to_string(), req.input_path.clone()];

        // Downscale if bitrate is very tight for HD footage
        if current_kbps < 450.0 && info.height > 720 {
            args.extend(["-vf".to_string(), "scale=-2:720:flags=lanczos".to_string()]);
        } else if current_kbps < 220.0 && info.height > 480 {
            args.extend(["-vf".to_string(), "scale=-2:480:flags=lanczos".to_string()]);
        }

        args.extend(["-c:v".to_string(), gpu.encoder.clone()]);
        if gpu.encoder == "libx264" {
            args.extend(["-preset".to_string(), "medium".to_string()]);
        } else if gpu.encoder == "h264_nvenc" {
            args.extend(["-preset".to_string(), "p5".to_string()]);
        }

        args.extend([
            "-b:v".to_string(),
            format!("{v_kbps_int}k"),
            "-maxrate".to_string(),
            format!("{maxrate_kbps}k"),
            "-bufsize".to_string(),
            format!("{bufsize_kbps}k"),
            "-pix_fmt".to_string(),
            "yuv420p".to_string(),
            "-movflags".to_string(),
            "+faststart".to_string(),
        ]);

        if info.has_audio {
            args.extend([
                "-c:a".to_string(),
                "aac".to_string(),
                "-b:a".to_string(),
                format!("{}k", audio_kbps as u32),
            ]);
        } else {
            args.push("-an".to_string());
        }

        args.push(out_str.clone());

        let label = format!("CRUSHING <{limit_mb}MB");
        run_ffmpeg_with_progress(app, &req.job_id, args, duration, &label).await?;

        let out_size = tokio::fs::metadata(&out_path)
            .await
            .map(|m| m.len())
            .unwrap_or(0);
        if out_size <= max_bytes || attempt == 1 {
            return Ok(build_result(
                req,
                info.size_bytes,
                out_str,
                out_size,
                Some(format!("LIMIT_{limit_mb}MB • {} KB", out_size / 1024)),
            ));
        }
    }

    unreachable!()
}

async fn crush_web_h264(
    app: &AppHandle,
    req: &JobRequest,
    info: &crate::types::MediaInfo,
    duration: f64,
    gpu: &GpuStatus,
) -> Result<JobResult, String> {
    let out_path = resolve_output_path(&req.input_path, "mp4", req.same_folder)?;
    let out_str = out_path.to_string_lossy().to_string();

    let mut args = vec![
        "-i".to_string(),
        req.input_path.clone(),
        "-c:v".to_string(),
        gpu.encoder.clone(),
    ];

    match gpu.encoder.as_str() {
        "h264_nvenc" => {
            args.extend([
                "-rc".to_string(),
                "vbr".to_string(),
                "-cq".to_string(),
                "23".to_string(),
                "-preset".to_string(),
                "p5".to_string(),
            ]);
        }
        "h264_videotoolbox" => {
            args.extend(["-q:v".to_string(), "65".to_string()]);
        }
        _ => {
            args.extend([
                "-crf".to_string(),
                "23".to_string(),
                "-preset".to_string(),
                "medium".to_string(),
            ]);
        }
    }

    args.extend([
        "-pix_fmt".to_string(),
        "yuv420p".to_string(),
        "-movflags".to_string(),
        "+faststart".to_string(),
    ]);

    if info.has_audio {
        args.extend([
            "-c:a".to_string(),
            "aac".to_string(),
            "-b:a".to_string(),
            "128k".to_string(),
        ]);
    } else {
        args.push("-an".to_string());
    }

    args.push(out_str.clone());

    run_ffmpeg_with_progress(app, &req.job_id, args, duration, "WEB H.264").await?;
    let out_size = tokio::fs::metadata(&out_path)
        .await
        .map(|m| m.len())
        .unwrap_or(0);

    Ok(build_result(
        req,
        info.size_bytes,
        out_str,
        out_size,
        Some("WEB_FASTSTART".to_string()),
    ))
}

async fn crush_loop_media(
    app: &AppHandle,
    req: &JobRequest,
    info: &crate::types::MediaInfo,
    duration: f64,
) -> Result<JobResult, String> {
    let fmt = req.loop_format.as_deref().unwrap_or("webm");
    let out_path = resolve_output_path(&req.input_path, fmt, req.same_folder)?;
    let out_str = out_path.to_string_lossy().to_string();

    let args = if fmt == "gif" {
        vec![
            "-i".to_string(),
            req.input_path.clone(),
            "-filter_complex".to_string(),
            "fps=15,scale='min(480,iw)':-1:flags=lanczos,split[s0][s1];[s0]palettegen=stats_mode=diff[p];[s1][p]paletteuse=dither=bayer:bayer_scale=5".to_string(),
            "-loop".to_string(),
            "0".to_string(),
            out_str.clone(),
        ]
    } else {
        vec![
            "-i".to_string(),
            req.input_path.clone(),
            "-c:v".to_string(),
            "libvpx-vp9".to_string(),
            "-b:v".to_string(),
            "0".to_string(),
            "-crf".to_string(),
            "32".to_string(),
            "-an".to_string(),
            out_str.clone(),
        ]
    };

    let label = if fmt == "gif" { "LOOP GIF" } else { "LOOP WEBM" };
    run_ffmpeg_with_progress(app, &req.job_id, args, duration, label).await?;
    let out_size = tokio::fs::metadata(&out_path)
        .await
        .map(|m| m.len())
        .unwrap_or(0);

    Ok(build_result(
        req,
        info.size_bytes,
        out_str,
        out_size,
        Some(format!("LOOP_{}", fmt.to_uppercase())),
    ))
}

async fn extract_audio(
    app: &AppHandle,
    req: &JobRequest,
    info: &crate::types::MediaInfo,
    duration: f64,
) -> Result<JobResult, String> {
    let fmt = req.audio_format.as_deref().unwrap_or("mp3");
    let out_path = resolve_output_path(&req.input_path, fmt, req.same_folder)?;
    let out_str = out_path.to_string_lossy().to_string();

    let args = if fmt == "wav" {
        vec![
            "-i".to_string(),
            req.input_path.clone(),
            "-vn".to_string(),
            "-c:a".to_string(),
            "pcm_s16le".to_string(),
            "-ar".to_string(),
            "44100".to_string(),
            out_str.clone(),
        ]
    } else {
        vec![
            "-i".to_string(),
            req.input_path.clone(),
            "-vn".to_string(),
            "-c:a".to_string(),
            "libmp3lame".to_string(),
            "-b:a".to_string(),
            "320k".to_string(),
            out_str.clone(),
        ]
    };

    run_ffmpeg_with_progress(app, &req.job_id, args, duration, "EXTRACT AUDIO").await?;
    let out_size = tokio::fs::metadata(&out_path)
        .await
        .map(|m| m.len())
        .unwrap_or(0);

    Ok(build_result(
        req,
        info.size_bytes,
        out_str,
        out_size,
        Some(format!("AUDIO_{}", fmt.to_uppercase())),
    ))
}

pub fn build_result(
    req: &JobRequest,
    input_size: u64,
    output_path: String,
    output_size: u64,
    validation_badge: Option<String>,
) -> JobResult {
    let saved_bytes = input_size as i64 - output_size as i64;
    let reduction_percent = if input_size > 0 {
        (saved_bytes as f64 / input_size as f64) * 100.0
    } else {
        0.0
    };
    JobResult {
        job_id: req.job_id.clone(),
        input_path: req.input_path.clone(),
        output_path,
        input_size,
        output_size,
        saved_bytes,
        reduction_percent,
        validation_badge,
    }
}
