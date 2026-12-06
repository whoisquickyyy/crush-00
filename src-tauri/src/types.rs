use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuStatus {
    pub available: bool,
    pub encoder: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    pub path: String,
    pub file_name: String,
    pub size_bytes: u64,
    pub duration_sec: f64,
    pub width: u32,
    pub height: u32,
    pub has_audio: bool,
    pub has_alpha: bool,
    pub codec: String,
    pub media_type: String, // "video" | "image" | "audio" | "unknown"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobRequest {
    pub job_id: String,
    pub input_path: String,
    pub mode: String,   // "auto" | "video" | "image" | "audio" | "tg_pack"
    pub preset: String, // preset id
    pub same_folder: bool,
    // Modifiers / Options
    pub target_mb: Option<u32>,          // 10 or 25 for discord/tg video
    pub loop_format: Option<String>,     // "webm" | "gif"
    pub audio_format: Option<String>,    // "mp3" | "wav"
    pub image_resize: Option<String>,    // "none" | "1080p" | "2k"
    pub tg_outline: Option<bool>,        // +4px white outline
    pub tg_sticker_fmt: Option<String>,  // "webp" | "png"
    pub tg_video_mode: Option<String>,   // "trim" | "speedup"
    pub tg_emoji_type: Option<String>,   // "static" | "video"
    pub discord_target: Option<String>,  // "emoji_128" | "sticker_320"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobProgressEvent {
    pub job_id: String,
    pub progress: f64, // 0.0 to 100.0
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobResult {
    pub job_id: String,
    pub input_path: String,
    pub output_path: String,
    pub input_size: u64,
    pub output_size: u64,
    pub saved_bytes: i64,
    pub reduction_percent: f64,
    pub validation_badge: Option<String>,
}
