use crate::ffmpeg::resolve_output_path;
use crate::types::{JobProgressEvent, JobRequest, JobResult};
use crate::video_presets::build_result;
use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageFormat};
use rayon::prelude::*;
use std::path::Path;
use tauri::{AppHandle, Emitter};

pub async fn process_image_preset(app: &AppHandle, req: &JobRequest) -> Result<JobResult, String> {
    let req_clone = req.clone();
    let app_handle = app.clone();

    let _ = app.emit(
        "job-progress",
        JobProgressEvent {
            job_id: req.job_id.clone(),
            progress: 15.0,
            status: "DECODING".to_string(),
        },
    );

    let result = tokio::task::spawn_blocking(move || match req_clone.preset.as_str() {
        "webp_82" => encode_webp_82(&app_handle, &req_clone),
        "lossless_crush" => lossless_crush(&app_handle, &req_clone),
        other => Err(format!("Unknown image preset: {other}")),
    })
    .await
    .map_err(|e| format!("Image worker panicked: {e}"))??;

    let _ = app.emit(
        "job-progress",
        JobProgressEvent {
            job_id: req.job_id.clone(),
            progress: 100.0,
            status: "DONE".to_string(),
        },
    );

    Ok(result)
}

/// Optional batch parallel processor using rayon for multi-image operations.
#[allow(dead_code)]
pub fn batch_webp_parallel(paths: &[String], same_folder: bool) -> Vec<Result<String, String>> {
    paths
        .par_iter()
        .map(|p| {
            let img = image::open(p).map_err(|e| format!("Open failed: {e}"))?;
            let out_path = resolve_output_path(p, "webp", same_folder)?;
            let encoder =
                webp::Encoder::from_image(&img).map_err(|e| format!("WebP init error: {e}"))?;
            let mem = encoder.encode(82.0);
            std::fs::write(&out_path, &*mem).map_err(|e| format!("Write failed: {e}"))?;
            Ok(out_path.to_string_lossy().to_string())
        })
        .collect()
}

fn encode_webp_82(app: &AppHandle, req: &JobRequest) -> Result<JobResult, String> {
    let input_size = std::fs::metadata(&req.input_path)
        .map(|m| m.len())
        .unwrap_or(0);
    let img = image::open(&req.input_path).map_err(|e| format!("Failed to open image: {e}"))?;

    let _ = app.emit(
        "job-progress",
        JobProgressEvent {
            job_id: req.job_id.clone(),
            progress: 55.0,
            status: "WEBP 82%".to_string(),
        },
    );

    let out_path = resolve_output_path(&req.input_path, "webp", req.same_folder)?;
    let encoder =
        webp::Encoder::from_image(&img).map_err(|e| format!("WebP encoder error: {e}"))?;
    let encoded = encoder.encode(82.0);
    std::fs::write(&out_path, &*encoded).map_err(|e| format!("Failed to write WebP: {e}"))?;

    let out_size = encoded.len() as u64;
    let (w, h) = img.dimensions();

    Ok(build_result(
        req,
        input_size,
        out_path.to_string_lossy().to_string(),
        out_size,
        Some(format!("WEBP_82 • {w}x{h}")),
    ))
}

fn lossless_crush(app: &AppHandle, req: &JobRequest) -> Result<JobResult, String> {
    let input_size = std::fs::metadata(&req.input_path)
        .map(|m| m.len())
        .unwrap_or(0);
    let mut img = image::open(&req.input_path).map_err(|e| format!("Failed to open image: {e}"))?;

    if let Some(resize_mode) = req.image_resize.as_deref() {
        img = match resize_mode {
            "1080p" => resize_fit(img, 1920, 1080),
            "2k" => resize_fit(img, 2560, 1440),
            _ => img,
        };
    }

    let _ = app.emit(
        "job-progress",
        JobProgressEvent {
            job_id: req.job_id.clone(),
            progress: 65.0,
            status: "STRIP EXIF".to_string(),
        },
    );

    let ext = Path::new(&req.input_path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("png")
        .to_lowercase();

    let (target_ext, format) = match ext.as_str() {
        "jpg" | "jpeg" => ("jpg", ImageFormat::Jpeg),
        "webp" => ("webp", ImageFormat::WebP),
        _ => ("png", ImageFormat::Png),
    };

    let out_path = resolve_output_path(&req.input_path, target_ext, req.same_folder)?;

    // Decoding via `image::open` and saving strips all EXIF/ICC/metadata chunks.
    if format == ImageFormat::WebP {
        let encoder =
            webp::Encoder::from_image(&img).map_err(|e| format!("WebP encoder error: {e}"))?;
        let mem = encoder.encode_lossless();
        std::fs::write(&out_path, &*mem).map_err(|e| format!("Write error: {e}"))?;
    } else {
        img.save_with_format(&out_path, format)
            .map_err(|e| format!("Failed to save image: {e}"))?;
    }

    let out_size = std::fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0);
    let (w, h) = img.dimensions();

    Ok(build_result(
        req,
        input_size,
        out_path.to_string_lossy().to_string(),
        out_size,
        Some(format!("NO_EXIF • {w}x{h}")),
    ))
}

fn resize_fit(img: DynamicImage, max_w: u32, max_h: u32) -> DynamicImage {
    let (w, h) = img.dimensions();
    if w <= max_w && h <= max_h {
        return img;
    }
    img.resize(max_w, max_h, FilterType::Lanczos3)
}
