export type Mode = "auto" | "video" | "image" | "audio" | "tg_pack";

export interface GpuStatus {
  available: boolean;
  encoder: string;
  label: string;
}

export interface MediaInfo {
  path: string;
  fileName: string;
  sizeBytes: number;
  durationSec: number;
  width: number;
  height: number;
  hasAudio: boolean;
  hasAlpha: boolean;
  codec: string;
  mediaType: string;
}

export interface JobRequest {
  jobId: string;
  inputPath: string;
  mode: Mode;
  preset: string;
  sameFolder: boolean;
  targetMb?: number;
  loopFormat?: "webm" | "gif";
  audioFormat?: "mp3" | "wav";
  imageResize?: "none" | "1080p" | "2k";
  tgOutline?: boolean;
  tgStickerFmt?: "webp" | "png";
  tgVideoMode?: "trim" | "speedup";
  tgEmojiType?: "static" | "video";
  discordTarget?: "emoji_128" | "sticker_320";
}

export interface JobProgressEvent {
  jobId: string;
  progress: number;
  status: string;
}

export interface JobResult {
  jobId: string;
  inputPath: string;
  outputPath: string;
  inputSize: number;
  outputSize: number;
  savedBytes: number;
  reductionPercent: number;
  validationBadge?: string | null;
}

export interface QueueItem {
  id: string;
  inputPath: string;
  fileName: string;
  inputSize: number;
  outputPath?: string;
  outputSize?: number;
  savedBytes?: number;
  reductionPercent?: number;
  validationBadge?: string | null;
  progress: number;
  status: "QUEUED" | "PROCESSING" | "DONE" | "ERROR";
  statusText: string;
  error?: string;
}

export interface UpdateInfo {
  currentVersion: string;
  latestVersion: string;
  updateAvailable: boolean;
  releaseUrl: string;
  assetUrl?: string | null;
  assetName?: string | null;
  notes: string;
}
