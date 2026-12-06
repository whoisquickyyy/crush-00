use crate::ffmpeg::{probe_media, resolve_output_path, run_ffmpeg_with_progress};
use crate::types::{JobProgressEvent, JobRequest, JobResult};
use crate::video_presets::build_result;
use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageBuffer, ImageFormat, Rgba, RgbaImage};
use std::io::Cursor;
use std::path::Path;
use tauri::{AppHandle, Emitter};

pub async fn process_tg_pack_preset(app: &AppHandle, req: &JobRequest) -> Result<JobResult, String> {
    match req.preset.as_str() {
        "tg_sticker" => make_tg_sticker(app, req).await,
        "tg_video_sticker" => make_tg_video_sticker(app, req).await,
        "tg_emoji" => make_tg_emoji(app, req).await,
        "discord_asset" => make_discord_asset(app, req).await,
        other => Err(format!("Unknown TG/Discord preset: {other}")),
    }
}

async fn make_tg_sticker(app: &AppHandle, req: &JobRequest) -> Result<JobResult, String> {
    let req_c = req.clone();
    let app_c = app.clone();

    let _ = app.emit(
        "job-progress",
        JobProgressEvent {
            job_id: req.job_id.clone(),
            progress: 20.0,
            status: "TG STICKER".to_string(),
        },
    );

    let res = tokio::task::spawn_blocking(move || {
        let input_size = std::fs::metadata(&req_c.input_path)
            .map(|m| m.len())
            .unwrap_or(0);
        let img = image::open(&req_c.input_path).map_err(|e| format!("Image open error: {e}"))?;
        let add_outline = req_c.tg_outline.unwrap_or(false);
        let fmt = req_c.tg_sticker_fmt.as_deref().unwrap_or("webp");

        let mut processed = if add_outline {
            let resized = resize_longest_side(&img, 504);
            apply_white_outline(&resized.to_rgba8(), 4)
        } else {
            resize_longest_side(&img, 512).to_rgba8()
        };

        // Ensure longest side is strictly <= 512
        if processed.width() > 512 || processed.height() > 512 {
            let dyn_img = DynamicImage::ImageRgba8(processed);
            processed = resize_longest_side(&dyn_img, 512).to_rgba8();
        }

        let (w, h) = (processed.width(), processed.height());
        let dyn_final = DynamicImage::ImageRgba8(processed);
        let (bytes, ext, tag) = compress_image_under_limit(&dyn_final, fmt, 512 * 1024)?;

        let out_path = resolve_output_path(&req_c.input_path, ext, req_c.same_folder)?;
        std::fs::write(&out_path, &bytes).map_err(|e| format!("Write error: {e}"))?;

        let out_size = bytes.len() as u64;
        let kb = (out_size as f64 / 1024.0).ceil() as u64;
        Ok::<JobResult, String>(build_result(
            &req_c,
            input_size,
            out_path.to_string_lossy().to_string(),
            out_size,
            Some(format!("TG_READY • {w}x{h} • {kb} KB • {tag}")),
        ))
    })
    .await
    .map_err(|e| format!("Worker panic: {e}"))??;

    let _ = app_c.emit(
        "job-progress",
        JobProgressEvent {
            job_id: req.job_id.clone(),
            progress: 100.0,
            status: "TG_READY".to_string(),
        },
    );

    Ok(res)
}

async fn make_tg_video_sticker(app: &AppHandle, req: &JobRequest) -> Result<JobResult, String> {
    let info = probe_media(app, &req.input_path).await?;
    let raw_dur = if info.duration_sec > 0.05 {
        info.duration_sec
    } else {
        3.0
    };
    let mode = req.tg_video_mode.as_deref().unwrap_or("trim");
    let effective_dur = raw_dur.min(3.0);

    let (out_w, out_h) = compute_fit_dims(info.width.max(512), info.height.max(512), 512);
    let pix_fmt = if info.has_alpha { "yuva420p" } else { "yuv420p" };

    let mut vf_parts = vec![
        "scale='if(gte(iw,ih),512,-2)':'if(gte(iw,ih),-2,512)':flags=lanczos".to_string(),
        "fps=30".to_string(),
    ];
    if mode == "speedup" && raw_dur > 3.0 {
        let factor = 3.0 / raw_dur;
        vf_parts.insert(0, format!("setpts={factor:.6}*PTS"));
    }
    let vf = vf_parts.join(",");

    let out_path = resolve_output_path(&req.input_path, "webm", req.same_folder)?;
    let out_str = out_path.to_string_lossy().to_string();

    // Target <= 256 KB (use 235 KB safety target)
    let max_bytes: u64 = 256 * 1024;
    let mut bitrate_kbps = ((235.0 * 1024.0 * 8.0) / effective_dur / 1000.0)
        .floor()
        .clamp(64.0, 620.0);

    for attempt in 0..3 {
        let mut args = vec!["-i".to_string(), req.input_path.clone()];
        if mode != "speedup" {
            args.extend(["-t".to_string(), "3.0".to_string()]);
        }
        args.extend([
            "-vf".to_string(),
            vf.clone(),
            "-c:v".to_string(),
            "libvpx-vp9".to_string(),
            "-pix_fmt".to_string(),
            pix_fmt.to_string(),
            "-b:v".to_string(),
            format!("{}k", bitrate_kbps.round() as u32),
            "-maxrate".to_string(),
            format!("{}k", (bitrate_kbps * 1.25).round() as u32),
            "-bufsize".to_string(),
            format!("{}k", (bitrate_kbps * 2.0).round() as u32),
            "-an".to_string(),
            out_str.clone(),
        ]);

        run_ffmpeg_with_progress(app, &req.job_id, args, effective_dur, "TG VP9 STICKER").await?;

        let out_size = tokio::fs::metadata(&out_path)
            .await
            .map(|m| m.len())
            .unwrap_or(0);
        if out_size <= max_bytes || attempt == 2 {
            let kb = (out_size as f64 / 1024.0).ceil() as u64;
            return Ok(build_result(
                req,
                info.size_bytes,
                out_str,
                out_size,
                Some(format!("TG_READY • {out_w}x{out_h} • {kb} KB • VP9")),
            ));
        }
        bitrate_kbps = (bitrate_kbps * 0.72).max(48.0);
    }

    unreachable!()
}

async fn make_tg_emoji(app: &AppHandle, req: &JobRequest) -> Result<JobResult, String> {
    let ext = Path::new(&req.input_path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let is_video_input = matches!(ext.as_str(), "mp4" | "mov" | "mkv" | "webm" | "avi" | "gif");
    let emoji_type = req.tg_emoji_type.as_deref().unwrap_or(if is_video_input { "video" } else { "static" });

    if emoji_type == "video" || is_video_input {
        let info = probe_media(app, &req.input_path).await?;
        let raw_dur = if info.duration_sec > 0.05 {
            info.duration_sec
        } else {
            3.0
        };
        let effective_dur = raw_dur.min(3.0);
        let pix_fmt = if info.has_alpha { "yuva420p" } else { "yuv420p" };

        let out_path = resolve_output_path(&req.input_path, "webm", req.same_folder)?;
        let out_str = out_path.to_string_lossy().to_string();

        // Target <= 64 KB (safety 56 KB)
        let max_bytes: u64 = 64 * 1024;
        let mut bitrate_kbps = ((56.0 * 1024.0 * 8.0) / effective_dur / 1000.0)
            .floor()
            .clamp(32.0, 180.0);

        let vf = "scale=100:100:force_original_aspect_ratio=decrease:flags=lanczos,pad=100:100:(ow-iw)/2:(oh-ih)/2:color=0x00000000,fps=30";

        for attempt in 0..3 {
            let args = vec![
                "-i".to_string(),
                req.input_path.clone(),
                "-t".to_string(),
                "3.0".to_string(),
                "-vf".to_string(),
                vf.to_string(),
                "-c:v".to_string(),
                "libvpx-vp9".to_string(),
                "-pix_fmt".to_string(),
                pix_fmt.to_string(),
                "-b:v".to_string(),
                format!("{}k", bitrate_kbps.round() as u32),
                "-an".to_string(),
                out_str.clone(),
            ];
            run_ffmpeg_with_progress(app, &req.job_id, args, effective_dur, "TG EMOJI VP9").await?;
            let out_size = tokio::fs::metadata(&out_path)
                .await
                .map(|m| m.len())
                .unwrap_or(0);
            if out_size <= max_bytes || attempt == 2 {
                let kb = (out_size as f64 / 1024.0).ceil() as u64;
                return Ok(build_result(
                    req,
                    info.size_bytes,
                    out_str,
                    out_size,
                    Some(format!("TG_READY • 100x100 • {kb} KB • VP9")),
                ));
            }
            bitrate_kbps = (bitrate_kbps * 0.70).max(24.0);
        }
        unreachable!()
    } else {
        let req_c = req.clone();
        let res = tokio::task::spawn_blocking(move || {
            let input_size = std::fs::metadata(&req_c.input_path)
                .map(|m| m.len())
                .unwrap_or(0);
            let img = image::open(&req_c.input_path).map_err(|e| format!("Image open error: {e}"))?;
            let centered = fit_centered_rgba(&img, 100, 100);
            let dyn_img = DynamicImage::ImageRgba8(centered);
            let fmt = req_c.tg_sticker_fmt.as_deref().unwrap_or("webp");
            let (bytes, ext, tag) = compress_image_under_limit(&dyn_img, fmt, 256 * 1024)?;

            let out_path = resolve_output_path(&req_c.input_path, ext, req_c.same_folder)?;
            std::fs::write(&out_path, &bytes).map_err(|e| format!("Write error: {e}"))?;
            let out_size = bytes.len() as u64;
            let kb = (out_size as f64 / 1024.0).ceil() as u64;
            Ok::<JobResult, String>(build_result(
                &req_c,
                input_size,
                out_path.to_string_lossy().to_string(),
                out_size,
                Some(format!("TG_READY • 100x100 • {kb} KB • {tag}")),
            ))
        })
        .await
        .map_err(|e| format!("Worker panic: {e}"))??;

        let _ = app.emit(
            "job-progress",
            JobProgressEvent {
                job_id: req.job_id.clone(),
                progress: 100.0,
                status: "TG_READY".to_string(),
            },
        );
        Ok(res)
    }
}

async fn make_discord_asset(app: &AppHandle, req: &JobRequest) -> Result<JobResult, String> {
    let target = req.discord_target.as_deref().unwrap_or("emoji_128");
    let dim: u32 = if target == "sticker_320" { 320 } else { 128 };
    let ext = Path::new(&req.input_path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    if ext == "gif" || ext == "mp4" || ext == "mov" || ext == "webm" {
        let info = probe_media(app, &req.input_path).await?;
        let dur = info.duration_sec.max(0.5);
        let out_path = resolve_output_path(&req.input_path, "gif", req.same_folder)?;
        let out_str = out_path.to_string_lossy().to_string();
        let max_bytes: u64 = 256 * 1024;

        let attempts = [(20, 256), (15, 128), (12, 64), (8, 32)];
        for (idx, (fps, colors)) in attempts.iter().enumerate() {
            let fc = format!(
                "fps={fps},scale={dim}:{dim}:force_original_aspect_ratio=decrease:flags=lanczos,split[s0][s1];[s0]palettegen=max_colors={colors}:stats_mode=diff[p];[s1][p]paletteuse=dither=bayer:bayer_scale=5"
            );
            let args = vec![
                "-i".to_string(),
                req.input_path.clone(),
                "-filter_complex".to_string(),
                fc,
                "-loop".to_string(),
                "0".to_string(),
                out_str.clone(),
            ];
            run_ffmpeg_with_progress(app, &req.job_id, args, dur, "DISCORD GIF").await?;
            let out_size = tokio::fs::metadata(&out_path)
                .await
                .map(|m| m.len())
                .unwrap_or(0);
            if out_size <= max_bytes || idx == attempts.len() - 1 {
                let kb = (out_size as f64 / 1024.0).ceil() as u64;
                return Ok(build_result(
                    req,
                    info.size_bytes,
                    out_str,
                    out_size,
                    Some(format!("DC_READY • {dim}x{dim} • {kb} KB • GIF")),
                ));
            }
        }
        unreachable!()
    } else {
        let req_c = req.clone();
        let res = tokio::task::spawn_blocking(move || {
            let input_size = std::fs::metadata(&req_c.input_path)
                .map(|m| m.len())
                .unwrap_or(0);
            let img = image::open(&req_c.input_path).map_err(|e| format!("Image open error: {e}"))?;
            let resized = resize_longest_side(&img, dim);
            let (w, h) = resized.dimensions();
            let fmt = req_c.tg_sticker_fmt.as_deref().unwrap_or("png");
            let (bytes, out_ext, tag) = compress_image_under_limit(&resized, fmt, 256 * 1024)?;

            let out_path = resolve_output_path(&req_c.input_path, out_ext, req_c.same_folder)?;
            std::fs::write(&out_path, &bytes).map_err(|e| format!("Write error: {e}"))?;
            let out_size = bytes.len() as u64;
            let kb = (out_size as f64 / 1024.0).ceil() as u64;
            Ok::<JobResult, String>(build_result(
                &req_c,
                input_size,
                out_path.to_string_lossy().to_string(),
                out_size,
                Some(format!("DC_READY • {w}x{h} • {kb} KB • {tag}")),
            ))
        })
        .await
        .map_err(|e| format!("Worker panic: {e}"))??;

        let _ = app.emit(
            "job-progress",
            JobProgressEvent {
                job_id: req.job_id.clone(),
                progress: 100.0,
                status: "DC_READY".to_string(),
            },
        );
        Ok(res)
    }
}

fn resize_longest_side(img: &DynamicImage, target: u32) -> DynamicImage {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return img.clone();
    }
    let (new_w, new_h) = compute_fit_dims(w, h, target);
    img.resize_exact(new_w, new_h, FilterType::Lanczos3)
}

fn compute_fit_dims(w: u32, h: u32, target: u32) -> (u32, u32) {
    if w >= h {
        let new_h = ((h as f64 / w as f64) * target as f64).round().max(1.0) as u32;
        (target, new_h)
    } else {
        let new_w = ((w as f64 / h as f64) * target as f64).round().max(1.0) as u32;
        (new_w, target)
    }
}

fn fit_centered_rgba(img: &DynamicImage, canvas_w: u32, canvas_h: u32) -> RgbaImage {
    let resized = img.resize(canvas_w, canvas_h, FilterType::Lanczos3).to_rgba8();
    let mut canvas = ImageBuffer::from_pixel(canvas_w, canvas_h, Rgba([0, 0, 0, 0]));
    let offset_x = (canvas_w.saturating_sub(resized.width())) / 2;
    let offset_y = (canvas_h.saturating_sub(resized.height())) / 2;
    image::imageops::overlay(&mut canvas, &resized, offset_x as i64, offset_y as i64);
    canvas
}

/// Generate a white outline of `radius` pixels around non-transparent pixels.
fn apply_white_outline(src: &RgbaImage, radius: i32) -> RgbaImage {
    let w = src.width() + (radius as u32) * 2;
    let h = src.height() + (radius as u32) * 2;
    let mut padded = ImageBuffer::from_pixel(w, h, Rgba([0, 0, 0, 0]));
    image::imageops::overlay(&mut padded, src, radius as i64, radius as i64);

    let mut out = ImageBuffer::from_pixel(w, h, Rgba([0, 0, 0, 0]));
    let r2 = (radius * radius) as f32;

    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let orig = padded.get_pixel(x as u32, y as u32);
            if orig[3] > 220 {
                out.put_pixel(x as u32, y as u32, *orig);
                continue;
            }

            let mut max_alpha = 0u8;
            for dy in -radius..=radius {
                let ny = y + dy;
                if ny < 0 || ny >= h as i32 {
                    continue;
                }
                for dx in -radius..=radius {
                    let nx = x + dx;
                    if nx < 0 || nx >= w as i32 {
                        continue;
                    }
                    if (dx * dx + dy * dy) as f32 <= r2 + 0.5 {
                        let a = padded.get_pixel(nx as u32, ny as u32)[3];
                        if a > max_alpha {
                            max_alpha = a;
                        }
                    }
                }
            }

            if orig[3] > 0 {
                // Blend original foreground over white outline
                let fg_a = orig[3] as f32 / 255.0;
                let bg_a = max_alpha as f32 / 255.0;
                let out_a = fg_a + bg_a * (1.0 - fg_a);
                if out_a > 0.0 {
                    let r = ((orig[0] as f32 * fg_a + 255.0 * bg_a * (1.0 - fg_a)) / out_a) as u8;
                    let g = ((orig[1] as f32 * fg_a + 255.0 * bg_a * (1.0 - fg_a)) / out_a) as u8;
                    let b = ((orig[2] as f32 * fg_a + 255.0 * bg_a * (1.0 - fg_a)) / out_a) as u8;
                    out.put_pixel(x as u32, y as u32, Rgba([r, g, b, (out_a * 255.0) as u8]));
                }
            } else if max_alpha > 0 {
                out.put_pixel(x as u32, y as u32, Rgba([255, 255, 255, max_alpha]));
            }
        }
    }

    out
}

fn compress_image_under_limit(
    img: &DynamicImage,
    preferred_fmt: &str,
    limit_bytes: usize,
) -> Result<(Vec<u8>, &'static str, &'static str), String> {
    if preferred_fmt == "png" {
        let mut buf = Vec::new();
        img.write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)
            .map_err(|e| format!("PNG encode error: {e}"))?;
        if buf.len() <= limit_bytes {
            return Ok((buf, "png", "PNG"));
        }
        // Fallback to WebP iterative if PNG exceeds limit
    }

    let encoder = webp::Encoder::from_image(img).map_err(|e| format!("WebP init error: {e}"))?;
    for quality in [92.0_f32, 82.0, 72.0, 62.0, 50.0, 38.0, 25.0] {
        let mem = encoder.encode(quality);
        if mem.len() <= limit_bytes || quality <= 25.0 {
            return Ok((mem.to_vec(), "webp", "WEBP"));
        }
    }

    unreachable!()
}
