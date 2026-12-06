<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { open } from "@tauri-apps/plugin-dialog";
  import { TRANSLATIONS, type Lang } from "./lib/i18n";
  import type {
    GpuStatus,
    JobProgressEvent,
    JobRequest,
    JobResult,
    MediaInfo,
    Mode,
    QueueItem,
    UpdateInfo,
  } from "./lib/types";

  // Language state (default to Russian if saved or system is ru, else ru by user request)
  let lang = $state<Lang>(
    (typeof localStorage !== "undefined" &&
      (localStorage.getItem("crush00_lang") as Lang | null)) ||
      "ru"
  );
  let t = $derived(TRANSLATIONS[lang]);

  // Window & hardware state
  let isPinned = $state(false);
  let gpuStatus = $state<GpuStatus>({
    available: false,
    encoder: "libx264",
    label: "CPU_MODE",
  });

  // Updater state
  let showUpdateModal = $state(false);
  let appVersion = $state("0.1.0");
  let updateRepo = $state(
    (typeof localStorage !== "undefined" &&
      localStorage.getItem("crush00_repo")) ||
      ""
  );
  let updateChecking = $state(false);
  let updateDownloading = $state(false);
  let updateInfo = $state<UpdateInfo | null>(null);
  let updateError = $state("");

  // Drop zone state
  let isDragOver = $state(false);

  // Mode & preset state
  let activeMode = $state<Mode>("auto");
  let autoCrushOnDrop = $state(false);
  let sameFolder = $state(true);

  // Selected presets per mode
  let videoPreset = $state<"discord_tg" | "web_h264" | "loop_media" | "extract_audio">("discord_tg");
  let targetMb = $state<10 | 25>(10);
  let loopFormat = $state<"webm" | "gif">("webm");
  let audioExtractFmt = $state<"mp3" | "wav">("mp3");

  let imagePreset = $state<"webp_82" | "lossless_crush">("webp_82");
  let imageResize = $state<"none" | "1080p" | "2k">("none");

  let audioPreset = $state<"mp3_320k" | "clean_wav">("mp3_320k");

  let tgPreset = $state<"tg_sticker" | "tg_video_sticker" | "tg_emoji" | "discord_asset">("tg_sticker");
  let tgOutline = $state(false);
  let tgStickerFmt = $state<"webp" | "png">("webp");
  let tgVideoMode = $state<"trim" | "speedup">("trim");
  let tgEmojiType = $state<"static" | "video">("static");
  let discordTarget = $state<"emoji_128" | "sticker_320">("emoji_128");

  // Queue & session telemetry
  let queue = $state<QueueItem[]>([]);
  let isProcessing = $state(false);

  let totalSavedBytes = $derived(
    queue.reduce((acc, item) => acc + Math.max(0, item.savedBytes ?? 0), 0)
  );

  let queuedCount = $derived(queue.filter((q) => q.status === "QUEUED").length);

  onMount(() => {
    let unlistenDrop: UnlistenFn | undefined;
    let unlistenProgress: UnlistenFn | undefined;

    (async () => {
      try {
        gpuStatus = await invoke<GpuStatus>("get_gpu_status");
      } catch {
        // Fallback already set
      }

      try {
        appVersion = await invoke<string>("get_app_version");
      } catch {
        // Keep default
      }

      // Auto-check GitHub updates on startup if repo is configured
      if (updateRepo.trim()) {
        checkUpdates(true);
      }

      const win = getCurrentWindow();
      unlistenDrop = await win.onDragDropEvent(async (event) => {
        if (event.payload.type === "over" || event.payload.type === "enter") {
          isDragOver = true;
        } else if (event.payload.type === "leave") {
          isDragOver = false;
        } else if (event.payload.type === "drop") {
          isDragOver = false;
          const paths = event.payload.paths ?? [];
          if (paths.length > 0) {
            await enqueueFiles(paths);
          }
        }
      });

      unlistenProgress = await listen<JobProgressEvent>("job-progress", (ev) => {
        const { jobId, progress, status } = ev.payload;
        const idx = queue.findIndex((q) => q.id === jobId);
        if (idx !== -1 && queue[idx].status === "PROCESSING") {
          queue[idx].progress = progress;
          queue[idx].statusText = status;
        }
      });
    })();

    return () => {
      unlistenDrop?.();
      unlistenProgress?.();
    };
  });

  function toggleLang() {
    lang = lang === "ru" ? "en" : "ru";
    localStorage.setItem("crush00_lang", lang);
  }

  async function togglePin() {
    isPinned = !isPinned;
    await getCurrentWindow().setAlwaysOnTop(isPinned);
  }

  async function closeApp() {
    await getCurrentWindow().close();
  }

  async function checkUpdates(silent = false) {
    const repo = updateRepo.trim();
    if (!repo) {
      if (!silent) updateError = t.updNoRepo;
      return;
    }
    localStorage.setItem("crush00_repo", repo);
    updateChecking = true;
    updateError = "";
    try {
      updateInfo = await invoke<UpdateInfo>("check_git_update", { repo });
    } catch (err) {
      if (!silent) updateError = String(err);
    } finally {
      updateChecking = false;
    }
  }

  async function downloadUpdate() {
    if (!updateInfo?.assetUrl || !updateInfo?.assetName) return;
    updateDownloading = true;
    updateError = "";
    try {
      await invoke<string>("download_git_update", {
        assetUrl: updateInfo.assetUrl,
        assetName: updateInfo.assetName,
      });
    } catch (err) {
      updateError = String(err);
    } finally {
      updateDownloading = false;
    }
  }

  async function openReleasePage() {
    if (!updateInfo?.releaseUrl) return;
    await invoke("open_external_url", { url: updateInfo.releaseUrl });
  }

  async function selectFilesViaDialog() {
    const selected = await open({
      multiple: true,
      filters: [
        {
          name: "Media",
          extensions: [
            "mp4", "mov", "mkv", "webm", "avi", "gif",
            "png", "jpg", "jpeg", "webp", "bmp", "tiff",
            "wav", "flac", "mp3", "ogg", "m4a", "aac"
          ],
        },
      ],
    });
    if (!selected) return;
    const paths = Array.isArray(selected) ? selected : [selected];
    if (paths.length > 0) {
      await enqueueFiles(paths);
    }
  }

  async function enqueueFiles(paths: string[]) {
    for (const p of paths) {
      const id = crypto.randomUUID();
      const fallbackName = p.split(/[/\\]/).pop() ?? p;
      queue.push({
        id,
        inputPath: p,
        fileName: fallbackName,
        inputSize: 0,
        progress: 0,
        status: "QUEUED",
        statusText: t.readyStatus,
      });

      invoke<MediaInfo>("probe_file", { path: p })
        .then((info) => {
          const item = queue.find((q) => q.id === id);
          if (item) {
            item.fileName = info.fileName;
            item.inputSize = info.sizeBytes;
          }
        })
        .catch(() => {});
    }

    if (autoCrushOnDrop) {
      await executeQueue();
    }
  }

  function currentPresetId(): string {
    switch (activeMode) {
      case "auto":
        return "auto";
      case "video":
        return videoPreset;
      case "image":
        return imagePreset;
      case "audio":
        return audioPreset;
      case "tg_pack":
        return tgPreset;
    }
  }

  async function executeQueue() {
    if (isProcessing) return;
    const pending = queue.filter((q) => q.status === "QUEUED");
    if (pending.length === 0) return;

    isProcessing = true;
    try {
      for (const item of pending) {
        item.status = "PROCESSING";
        item.progress = 5;
        item.statusText = t.crushingStatus;

        const req: JobRequest = {
          jobId: item.id,
          inputPath: item.inputPath,
          mode: activeMode,
          preset: currentPresetId(),
          sameFolder,
          targetMb,
          loopFormat,
          audioFormat: audioExtractFmt,
          imageResize,
          tgOutline,
          tgStickerFmt,
          tgVideoMode,
          tgEmojiType,
          discordTarget,
        };

        try {
          const res = await invoke<JobResult>("crush_file", { request: req });
          item.status = "DONE";
          item.progress = 100;
          item.outputPath = res.outputPath;
          item.inputSize = res.inputSize;
          item.outputSize = res.outputSize;
          item.savedBytes = res.savedBytes;
          item.reductionPercent = res.reductionPercent;
          item.validationBadge = res.validationBadge;
          item.statusText = t.doneStatus;
        } catch (err) {
          item.status = "ERROR";
          item.progress = 0;
          item.error = String(err);
          item.statusText = t.errStatus;
        }
      }
    } finally {
      isProcessing = false;
    }
  }

  async function revealFile(path: string | undefined) {
    if (!path) return;
    await invoke("reveal_in_folder", { path });
  }

  function removeItem(id: string) {
    queue = queue.filter((q) => q.id !== id);
  }

  function clearDone() {
    queue = queue.filter((q) => q.status === "QUEUED" || q.status === "PROCESSING");
  }

  function handleDragOut(e: DragEvent, item: QueueItem) {
    if (item.status !== "DONE" || !item.outputPath || !e.dataTransfer) return;
    const fileUrl = `file:///${item.outputPath.replace(/\\/g, "/")}`;
    const ext = item.outputPath.split(".").pop()?.toLowerCase() ?? "bin";
    const mime =
      ext === "webm"
        ? "video/webm"
        : ext === "mp4"
          ? "video/mp4"
          : ext === "webp"
            ? "image/webp"
            : ext === "png"
              ? "image/png"
              : ext === "gif"
                ? "image/gif"
                : "application/octet-stream";

    e.dataTransfer.effectAllowed = "copy";
    e.dataTransfer.setData("DownloadURL", `${mime}:${item.fileName}:${fileUrl}`);
    e.dataTransfer.setData("text/uri-list", fileUrl);
    e.dataTransfer.setData("text/plain", item.outputPath);
  }

  function formatBytes(bytes: number): string {
    if (bytes <= 0) return "0 B";
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  }
</script>

<div class="relative w-[440px] h-[610px] bg-[#09090B] text-[#EDEDEF] border border-[#222226] flex flex-col overflow-hidden">
  <!-- 1. CUSTOM TITLEBAR (32px) -->
  <header
    data-tauri-drag-region
    class="h-[32px] shrink-0 px-2.5 border-b border-[#222226] bg-[#09090B] flex items-center justify-between"
  >
    <div data-tauri-drag-region class="flex items-center gap-1.5">
      <svg
        data-tauri-drag-region
        width="15"
        height="15"
        viewBox="0 0 16 16"
        fill="none"
        class="shrink-0"
      >
        <rect x="0.5" y="0.5" width="15" height="15" stroke="#222226" fill="#111114" />
        <rect x="3" y="3" width="10" height="3" fill="#FFFFFF" />
        <rect x="4" y="7" width="8" height="2" fill="#5E8B7E" />
        <rect x="3" y="10" width="10" height="3" fill="#FFFFFF" />
      </svg>
      <span data-tauri-drag-region class="text-[11px] font-bold tracking-[0.12em] text-[#EDEDEF]">
        CRUSH // 00
      </span>
    </div>

    <div class="flex items-center gap-1">
      <span
        class="font-mono-tech text-[9px] tracking-wider px-1.5 py-0.5 border border-[#222226] {gpuStatus.available
          ? 'text-[#5E8B7E] bg-[#111114]'
          : 'text-[#6E6E77] bg-[#111114]'}"
        title={gpuStatus.encoder}
      >
        {gpuStatus.label}
      </span>

      <button
        type="button"
        onclick={toggleLang}
        class="font-mono-tech text-[9px] px-1.5 py-0.5 border border-[#222226] bg-[#09090B] text-[#EDEDEF] hover:border-[#6E6E77] transition-colors cursor-pointer"
        title="RU / EN"
      >
        {lang.toUpperCase()}
      </button>

      <button
        type="button"
        onclick={() => (showUpdateModal = !showUpdateModal)}
        class="font-mono-tech text-[9px] px-1.5 py-0.5 border transition-colors cursor-pointer {updateInfo?.updateAvailable
          ? 'border-[#5E8B7E] bg-[#5E8B7E] text-[#09090B] font-bold'
          : 'border-[#222226] bg-[#09090B] text-[#6E6E77] hover:text-[#EDEDEF]'}"
        title={t.updTitle}
      >
        {updateInfo?.updateAvailable ? `v${updateInfo.latestVersion}` : t.updBtn}
      </button>

      <button
        type="button"
        onclick={togglePin}
        class="font-mono-tech text-[9px] px-1.5 py-0.5 border transition-colors cursor-pointer {isPinned
          ? 'bg-[#FFFFFF] text-[#09090B] border-[#FFFFFF] font-bold'
          : 'bg-[#09090B] text-[#6E6E77] border-[#222226] hover:text-[#EDEDEF]'}"
      >
        [ PIN ]
      </button>

      <button
        type="button"
        onclick={closeApp}
        class="font-mono-tech text-[11px] w-5 h-5 flex items-center justify-center text-[#6E6E77] hover:text-[#FFFFFF] hover:bg-[#222226] transition-colors cursor-pointer"
        aria-label="Close"
      >
        ✕
      </button>
    </div>
  </header>

  <!-- 2. DROP ZONE / PRESS (130px) -->
  <section class="px-3 pt-2.5 shrink-0">
    <button
      type="button"
      onclick={selectFilesViaDialog}
      class="w-full h-[130px] flex flex-col items-center justify-center gap-1.5 transition-colors cursor-pointer {isDragOver
        ? 'border border-solid border-[#FFFFFF] bg-[#111114]'
        : 'border border-dashed border-[#2E2E34] bg-[#09090B] hover:bg-[#111114] hover:border-[#6E6E77]'}"
    >
      <span class="font-mono-tech text-[11px] tracking-[0.1em] font-semibold text-[#EDEDEF]">
        {t.dropTitle}
      </span>
      <span class="font-mono-tech text-[10px] tracking-wider text-[#6E6E77]">
        {t.dropSub}
      </span>
    </button>
  </section>

  <!-- 3. MODES & PRESETS PANEL -->
  <section class="px-3 pt-2.5 shrink-0 flex flex-col gap-2">
    <!-- Mode Tabs -->
    <div class="grid grid-cols-5 border border-[#222226] bg-[#09090B]">
      {#each [
        { id: "auto", label: t.tabAuto },
        { id: "video", label: t.tabVideo },
        { id: "image", label: t.tabImage },
        { id: "audio", label: t.tabAudio },
        { id: "tg_pack", label: t.tabTgPack },
      ] as tab}
        <button
          type="button"
          onclick={() => (activeMode = tab.id as Mode)}
          class="font-mono-tech text-[9.5px] py-1.5 border-r last:border-r-0 border-[#222226] transition-colors cursor-pointer truncate px-0.5 {activeMode === tab.id
            ? 'bg-[#FFFFFF] text-[#09090B] font-bold'
            : 'bg-[#111114] text-[#6E6E77] hover:text-[#EDEDEF]'}"
        >
          {tab.label}
        </button>
      {/each}
    </div>

    <!-- Preset Tiles + Options -->
    <div class="border border-[#222226] bg-[#111114] p-2 flex flex-col gap-2">
      {#if activeMode === "auto"}
        <div class="font-mono-tech text-[10px] text-[#6E6E77] leading-relaxed">
          {t.autoRoutePrefix} <span class="text-[#EDEDEF]">{t.autoRouteVideo}</span> • <span class="text-[#EDEDEF]">{t.autoRouteImage}</span> • <span class="text-[#EDEDEF]">{t.autoRouteAudio}</span>
        </div>
      {:else if activeMode === "video"}
        <div class="grid grid-cols-2 gap-1.5">
          <button
            type="button"
            onclick={() => (videoPreset = "discord_tg")}
            class="text-left px-2 py-1.5 border font-mono-tech text-[10px] cursor-pointer {videoPreset === 'discord_tg'
              ? 'border-[#FFFFFF] bg-[#09090B] text-[#FFFFFF]'
              : 'border-[#222226] text-[#6E6E77] hover:text-[#EDEDEF]'}"
          >
            {t.presetDiscordTg} (≤ {targetMb} MB)
          </button>
          <button
            type="button"
            onclick={() => (videoPreset = "web_h264")}
            class="text-left px-2 py-1.5 border font-mono-tech text-[10px] cursor-pointer {videoPreset === 'web_h264'
              ? 'border-[#FFFFFF] bg-[#09090B] text-[#FFFFFF]'
              : 'border-[#222226] text-[#6E6E77] hover:text-[#EDEDEF]'}"
          >
            {t.presetWebH264}
          </button>
          <button
            type="button"
            onclick={() => (videoPreset = "loop_media")}
            class="text-left px-2 py-1.5 border font-mono-tech text-[10px] cursor-pointer {videoPreset === 'loop_media'
              ? 'border-[#FFFFFF] bg-[#09090B] text-[#FFFFFF]'
              : 'border-[#222226] text-[#6E6E77] hover:text-[#EDEDEF]'}"
          >
            {t.presetLoop} {loopFormat.toUpperCase()}
          </button>
          <button
            type="button"
            onclick={() => (videoPreset = "extract_audio")}
            class="text-left px-2 py-1.5 border font-mono-tech text-[10px] cursor-pointer {videoPreset === 'extract_audio'
              ? 'border-[#FFFFFF] bg-[#09090B] text-[#FFFFFF]'
              : 'border-[#222226] text-[#6E6E77] hover:text-[#EDEDEF]'}"
          >
            {t.presetExtract} {audioExtractFmt.toUpperCase()}
          </button>
        </div>

        {#if videoPreset === "discord_tg"}
          <div class="flex items-center gap-1.5 font-mono-tech text-[10px]">
            <span class="text-[#6E6E77]">{t.limitLabel}</span>
            <button
              type="button"
              onclick={() => (targetMb = 10)}
              class="px-2 py-0.5 border cursor-pointer {targetMb === 10
                ? 'border-[#FFFFFF] bg-[#FFFFFF] text-[#09090B] font-bold'
                : 'border-[#222226] text-[#6E6E77]'}"
            >
              ≤ 10 MB
            </button>
            <button
              type="button"
              onclick={() => (targetMb = 25)}
              class="px-2 py-0.5 border cursor-pointer {targetMb === 25
                ? 'border-[#FFFFFF] bg-[#FFFFFF] text-[#09090B] font-bold'
                : 'border-[#222226] text-[#6E6E77]'}"
            >
              ≤ 25 MB
            </button>
          </div>
        {:else if videoPreset === "loop_media"}
          <div class="flex items-center gap-1.5 font-mono-tech text-[10px]">
            <span class="text-[#6E6E77]">{t.formatLabel}</span>
            <button
              type="button"
              onclick={() => (loopFormat = "webm")}
              class="px-2 py-0.5 border cursor-pointer {loopFormat === 'webm'
                ? 'border-[#FFFFFF] bg-[#FFFFFF] text-[#09090B] font-bold'
                : 'border-[#222226] text-[#6E6E77]'}"
            >
              VP9 .WEBM
            </button>
            <button
              type="button"
              onclick={() => (loopFormat = "gif")}
              class="px-2 py-0.5 border cursor-pointer {loopFormat === 'gif'
                ? 'border-[#FFFFFF] bg-[#FFFFFF] text-[#09090B] font-bold'
                : 'border-[#222226] text-[#6E6E77]'}"
            >
              PALETTE .GIF
            </button>
          </div>
        {:else if videoPreset === "extract_audio"}
          <div class="flex items-center gap-1.5 font-mono-tech text-[10px]">
            <span class="text-[#6E6E77]">{t.codecLabel}</span>
            <button
              type="button"
              onclick={() => (audioExtractFmt = "mp3")}
              class="px-2 py-0.5 border cursor-pointer {audioExtractFmt === 'mp3'
                ? 'border-[#FFFFFF] bg-[#FFFFFF] text-[#09090B] font-bold'
                : 'border-[#222226] text-[#6E6E77]'}"
            >
              MP3 320K
            </button>
            <button
              type="button"
              onclick={() => (audioExtractFmt = "wav")}
              class="px-2 py-0.5 border cursor-pointer {audioExtractFmt === 'wav'
                ? 'border-[#FFFFFF] bg-[#FFFFFF] text-[#09090B] font-bold'
                : 'border-[#222226] text-[#6E6E77]'}"
            >
              WAV
            </button>
          </div>
        {/if}
      {:else if activeMode === "image"}
        <div class="grid grid-cols-2 gap-1.5">
          <button
            type="button"
            onclick={() => (imagePreset = "webp_82")}
            class="text-left px-2 py-1.5 border font-mono-tech text-[10px] cursor-pointer {imagePreset === 'webp_82'
              ? 'border-[#FFFFFF] bg-[#09090B] text-[#FFFFFF]'
              : 'border-[#222226] text-[#6E6E77] hover:text-[#EDEDEF]'}"
          >
            {t.presetWebp82}
          </button>
          <button
            type="button"
            onclick={() => (imagePreset = "lossless_crush")}
            class="text-left px-2 py-1.5 border font-mono-tech text-[10px] cursor-pointer {imagePreset === 'lossless_crush'
              ? 'border-[#FFFFFF] bg-[#09090B] text-[#FFFFFF]'
              : 'border-[#222226] text-[#6E6E77] hover:text-[#EDEDEF]'}"
          >
            {t.presetLossless}
          </button>
        </div>
        {#if imagePreset === "lossless_crush"}
          <div class="flex items-center gap-1.5 font-mono-tech text-[10px]">
            <span class="text-[#6E6E77]">{t.resizeLabel}</span>
            {#each [
              { id: "none", label: t.resizeOrig },
              { id: "1080p", label: "1080P" },
              { id: "2k", label: "2K" },
            ] as r}
              <button
                type="button"
                onclick={() => (imageResize = r.id as "none" | "1080p" | "2k")}
                class="px-2 py-0.5 border cursor-pointer {imageResize === r.id
                  ? 'border-[#FFFFFF] bg-[#FFFFFF] text-[#09090B] font-bold'
                  : 'border-[#222226] text-[#6E6E77]'}"
              >
                {r.label}
              </button>
            {/each}
          </div>
        {/if}
      {:else if activeMode === "audio"}
        <div class="grid grid-cols-2 gap-1.5">
          <button
            type="button"
            onclick={() => (audioPreset = "mp3_320k")}
            class="text-left px-2 py-1.5 border font-mono-tech text-[10px] cursor-pointer {audioPreset === 'mp3_320k'
              ? 'border-[#FFFFFF] bg-[#09090B] text-[#FFFFFF]'
              : 'border-[#222226] text-[#6E6E77] hover:text-[#EDEDEF]'}"
          >
            {t.presetMp3}
          </button>
          <button
            type="button"
            onclick={() => (audioPreset = "clean_wav")}
            class="text-left px-2 py-1.5 border font-mono-tech text-[10px] cursor-pointer {audioPreset === 'clean_wav'
              ? 'border-[#FFFFFF] bg-[#09090B] text-[#FFFFFF]'
              : 'border-[#222226] text-[#6E6E77] hover:text-[#EDEDEF]'}"
          >
            {t.presetWav}
          </button>
        </div>
      {:else if activeMode === "tg_pack"}
        <div class="grid grid-cols-2 gap-1.5">
          <button
            type="button"
            onclick={() => (tgPreset = "tg_sticker")}
            class="text-left px-2 py-1.5 border font-mono-tech text-[10px] cursor-pointer {tgPreset === 'tg_sticker'
              ? 'border-[#FFFFFF] bg-[#09090B] text-[#FFFFFF]'
              : 'border-[#222226] text-[#6E6E77] hover:text-[#EDEDEF]'}"
          >
            {t.presetTgSticker}
          </button>
          <button
            type="button"
            onclick={() => (tgPreset = "tg_video_sticker")}
            class="text-left px-2 py-1.5 border font-mono-tech text-[10px] cursor-pointer {tgPreset === 'tg_video_sticker'
              ? 'border-[#FFFFFF] bg-[#09090B] text-[#FFFFFF]'
              : 'border-[#222226] text-[#6E6E77] hover:text-[#EDEDEF]'}"
          >
            {t.presetTgVideo}
          </button>
          <button
            type="button"
            onclick={() => (tgPreset = "tg_emoji")}
            class="text-left px-2 py-1.5 border font-mono-tech text-[10px] cursor-pointer {tgPreset === 'tg_emoji'
              ? 'border-[#FFFFFF] bg-[#09090B] text-[#FFFFFF]'
              : 'border-[#222226] text-[#6E6E77] hover:text-[#EDEDEF]'}"
          >
            {t.presetTgEmoji}
          </button>
          <button
            type="button"
            onclick={() => (tgPreset = "discord_asset")}
            class="text-left px-2 py-1.5 border font-mono-tech text-[10px] cursor-pointer {tgPreset === 'discord_asset'
              ? 'border-[#FFFFFF] bg-[#09090B] text-[#FFFFFF]'
              : 'border-[#222226] text-[#6E6E77] hover:text-[#EDEDEF]'}"
          >
            {t.presetDiscordAsset}
          </button>
        </div>

        {#if tgPreset === "tg_sticker"}
          <div class="flex items-center justify-between gap-2 font-mono-tech text-[10px]">
            <button
              type="button"
              onclick={() => (tgOutline = !tgOutline)}
              class="px-2 py-0.5 border cursor-pointer {tgOutline
                ? 'border-[#FFFFFF] bg-[#FFFFFF] text-[#09090B] font-bold'
                : 'border-[#222226] text-[#6E6E77]'}"
            >
              {t.outline4px}
            </button>
            <div class="flex gap-1">
              <button
                type="button"
                onclick={() => (tgStickerFmt = "webp")}
                class="px-1.5 py-0.5 border cursor-pointer {tgStickerFmt === 'webp'
                  ? 'border-[#FFFFFF] text-[#FFFFFF]'
                  : 'border-[#222226] text-[#6E6E77]'}"
              >
                WEBP
              </button>
              <button
                type="button"
                onclick={() => (tgStickerFmt = "png")}
                class="px-1.5 py-0.5 border cursor-pointer {tgStickerFmt === 'png'
                  ? 'border-[#FFFFFF] text-[#FFFFFF]'
                  : 'border-[#222226] text-[#6E6E77]'}"
              >
                PNG
              </button>
            </div>
          </div>
        {:else if tgPreset === "tg_video_sticker"}
          <div class="flex items-center gap-1.5 font-mono-tech text-[10px]">
            <span class="text-[#6E6E77]">≤3.0S:</span>
            <button
              type="button"
              onclick={() => (tgVideoMode = "trim")}
              class="px-2 py-0.5 border cursor-pointer {tgVideoMode === 'trim'
                ? 'border-[#FFFFFF] bg-[#FFFFFF] text-[#09090B] font-bold'
                : 'border-[#222226] text-[#6E6E77]'}"
            >
              {t.trim3s}
            </button>
            <button
              type="button"
              onclick={() => (tgVideoMode = "speedup")}
              class="px-2 py-0.5 border cursor-pointer {tgVideoMode === 'speedup'
                ? 'border-[#FFFFFF] bg-[#FFFFFF] text-[#09090B] font-bold'
                : 'border-[#222226] text-[#6E6E77]'}"
            >
              {t.speedupFit}
            </button>
          </div>
        {:else if tgPreset === "tg_emoji"}
          <div class="flex items-center gap-1.5 font-mono-tech text-[10px]">
            <span class="text-[#6E6E77]">{t.typeLabel}</span>
            <button
              type="button"
              onclick={() => (tgEmojiType = "static")}
              class="px-2 py-0.5 border cursor-pointer {tgEmojiType === 'static'
                ? 'border-[#FFFFFF] bg-[#FFFFFF] text-[#09090B] font-bold'
                : 'border-[#222226] text-[#6E6E77]'}"
            >
              {t.staticLimit}
            </button>
            <button
              type="button"
              onclick={() => (tgEmojiType = "video")}
              class="px-2 py-0.5 border cursor-pointer {tgEmojiType === 'video'
                ? 'border-[#FFFFFF] bg-[#FFFFFF] text-[#09090B] font-bold'
                : 'border-[#222226] text-[#6E6E77]'}"
            >
              {t.vp9Limit}
            </button>
          </div>
        {:else if tgPreset === "discord_asset"}
          <div class="flex items-center gap-1.5 font-mono-tech text-[10px]">
            <span class="text-[#6E6E77]">{t.targetLabel}</span>
            <button
              type="button"
              onclick={() => (discordTarget = "emoji_128")}
              class="px-2 py-0.5 border cursor-pointer {discordTarget === 'emoji_128'
                ? 'border-[#FFFFFF] bg-[#FFFFFF] text-[#09090B] font-bold'
                : 'border-[#222226] text-[#6E6E77]'}"
            >
              {t.emoji128}
            </button>
            <button
              type="button"
              onclick={() => (discordTarget = "sticker_320")}
              class="px-2 py-0.5 border cursor-pointer {discordTarget === 'sticker_320'
                ? 'border-[#FFFFFF] bg-[#FFFFFF] text-[#09090B] font-bold'
                : 'border-[#222226] text-[#6E6E77]'}"
            >
              {t.sticker320}
            </button>
          </div>
        {/if}
      {/if}

      <!-- Global Modifiers -->
      <div class="pt-1.5 border-t border-[#222226] flex items-center justify-between font-mono-tech text-[9.5px]">
        <button
          type="button"
          onclick={() => (autoCrushOnDrop = !autoCrushOnDrop)}
          class="flex items-center gap-1.5 cursor-pointer {autoCrushOnDrop ? 'text-[#EDEDEF]' : 'text-[#6E6E77]'}"
        >
          <span class="w-2.5 h-2.5 border border-[#222226] flex items-center justify-center {autoCrushOnDrop ? 'bg-[#FFFFFF] text-[#09090B]' : 'bg-[#09090B]'}">
            {autoCrushOnDrop ? "✓" : ""}
          </span>
          {t.autoCrushOnDrop}
        </button>

        <button
          type="button"
          onclick={() => (sameFolder = !sameFolder)}
          class="flex items-center gap-1.5 cursor-pointer {sameFolder ? 'text-[#EDEDEF]' : 'text-[#6E6E77]'}"
        >
          <span class="w-2.5 h-2.5 border border-[#222226] flex items-center justify-center {sameFolder ? 'bg-[#FFFFFF] text-[#09090B]' : 'bg-[#09090B]'}">
            {sameFolder ? "✓" : ""}
          </span>
          {sameFolder ? t.sameFolder : t.downloadsFolder}
        </button>
      </div>
    </div>
  </section>

  <!-- 4. QUEUE (Очередь пресса) -->
  <section class="flex-1 min-h-0 px-3 py-2 flex flex-col gap-1.5 overflow-hidden">
    <div class="flex items-center justify-between shrink-0">
      <span class="font-mono-tech text-[10px] tracking-wider text-[#6E6E77]">
        {t.pressQueue} ({queue.length})
      </span>
      {#if queue.some((q) => q.status === "DONE" || q.status === "ERROR")}
        <button
          type="button"
          onclick={clearDone}
          class="font-mono-tech text-[10px] text-[#6E6E77] hover:text-[#EDEDEF] cursor-pointer"
        >
          {t.clearDone}
        </button>
      {/if}
    </div>

    <div class="flex-1 min-h-0 overflow-y-auto flex flex-col gap-1.5 pr-0.5">
      {#if queue.length === 0}
        <div class="h-full border border-[#222226] bg-[#111114]/40 flex items-center justify-center">
          <span class="font-mono-tech text-[10px] text-[#6E6E77]">{t.noTargets}</span>
        </div>
      {:else}
        {#each queue as item (item.id)}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div
            draggable={item.status === "DONE"}
            ondragstart={(e) => handleDragOut(e, item)}
            class="relative border border-[#222226] bg-[#111114] px-2.5 py-2 flex flex-col gap-1 shrink-0 {item.status === 'DONE'
              ? 'cursor-grab active:cursor-grabbing'
              : ''}"
          >
            <div class="flex items-center justify-between gap-2">
              <span class="text-[11px] font-medium text-[#EDEDEF] truncate">
                {item.fileName}
              </span>

              <div class="flex items-center gap-1.5 shrink-0">
                {#if item.status === "DONE" && item.outputPath}
                  <button
                    type="button"
                    onclick={() => revealFile(item.outputPath)}
                    class="font-mono-tech text-[9px] px-1.5 py-0.5 border border-[#222226] text-[#6E6E77] hover:text-[#FFFFFF] hover:border-[#6E6E77] cursor-pointer"
                  >
                    {t.dirBtn}
                  </button>
                {/if}
                <button
                  type="button"
                  onclick={() => removeItem(item.id)}
                  class="font-mono-tech text-[10px] text-[#6E6E77] hover:text-[#9E4756] cursor-pointer"
                  aria-label="Remove"
                >
                  ✕
                </button>
              </div>
            </div>

            <div class="flex items-center justify-between gap-2 font-mono-tech text-[10px]">
              {#if item.status === "DONE" && item.outputSize !== undefined}
                <span class="text-[#5E8B7E]">
                  {formatBytes(item.inputSize)} → {formatBytes(item.outputSize)}
                  {#if (item.reductionPercent ?? 0) > 0}
                    {" "}−{Math.round(item.reductionPercent ?? 0)}%
                  {/if}
                </span>
              {:else if item.status === "ERROR"}
                <span class="text-[#9E4756] truncate" title={item.error}>
                  {t.errStatus}: {item.error}
                </span>
              {:else}
                <span class="text-[#6E6E77]">
                  {item.inputSize > 0 ? formatBytes(item.inputSize) : t.probing}
                </span>
              {/if}

              <span
                class="{item.status === 'DONE'
                  ? 'text-[#5E8B7E]'
                  : item.status === 'ERROR'
                    ? 'text-[#9E4756]'
                    : 'text-[#6E6E77]'}"
              >
                {item.validationBadge ?? item.statusText}
              </span>
            </div>

            <!-- Thin 2px progress bar at bottom -->
            <div class="absolute bottom-0 left-0 right-0 h-[2px] bg-[#222226]">
              <div
                class="h-full transition-all duration-150 {item.status === 'ERROR'
                  ? 'bg-[#9E4756]'
                  : item.status === 'DONE'
                    ? 'bg-[#5E8B7E]'
                    : 'bg-[#FFFFFF]'}"
                style="width: {item.progress}%"
              ></div>
            </div>
          </div>
        {/each}
      {/if}
    </div>
  </section>

  <!-- 5. FOOTER (38px) -->
  <footer class="h-[38px] shrink-0 px-3 border-t border-[#222226] bg-[#09090B] flex items-center justify-between">
    <div class="font-mono-tech text-[10px] tracking-wider text-[#6E6E77]">
      {t.crushedTelemetry} <span class="text-[#5E8B7E] font-semibold">{formatBytes(totalSavedBytes)} {t.savedWord}</span>
    </div>

    <button
      type="button"
      onclick={executeQueue}
      disabled={isProcessing || queuedCount === 0}
      class="font-mono-tech text-[10.5px] font-bold tracking-[0.06em] px-3 py-1.5 transition-colors cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed {isProcessing
        ? 'bg-[#222226] text-[#EDEDEF]'
        : 'bg-[#FFFFFF] text-[#09090B] hover:bg-[#EDEDEF]'}"
    >
      {isProcessing ? t.crushingBtn : t.executeCrush}
    </button>
  </footer>

  <!-- GIT / GITHUB UPDATE MODAL -->
  {#if showUpdateModal}
    <div class="absolute inset-0 bg-[#09090B]/90 flex items-center justify-center p-4 z-50">
      <div class="w-full border border-[#222226] bg-[#111114] p-3 flex flex-col gap-2.5">
        <div class="flex items-center justify-between border-b border-[#222226] pb-2">
          <span class="font-mono-tech text-[11px] font-bold tracking-wider text-[#EDEDEF]">
            {t.updTitle}
          </span>
          <button
            type="button"
            onclick={() => (showUpdateModal = false)}
            class="font-mono-tech text-[11px] text-[#6E6E77] hover:text-[#FFFFFF] cursor-pointer"
          >
            ✕
          </button>
        </div>

        <div class="font-mono-tech text-[10px] text-[#6E6E77]">
          {t.updCurrent} <span class="text-[#EDEDEF]">v{appVersion}</span>
        </div>

        <div class="flex flex-col gap-1">
          <label for="gh-repo" class="font-mono-tech text-[9.5px] text-[#6E6E77]">
            {t.updRepoLabel}
          </label>
          <div class="flex gap-1.5">
            <input
              id="gh-repo"
              type="text"
              bind:value={updateRepo}
              placeholder={t.updRepoPlaceholder}
              class="flex-1 bg-[#09090B] border border-[#222226] px-2 py-1 font-mono-tech text-[10px] text-[#EDEDEF] focus:outline-none focus:border-[#FFFFFF]"
            />
            <button
              type="button"
              onclick={() => checkUpdates(false)}
              disabled={updateChecking}
              class="px-2.5 py-1 bg-[#FFFFFF] text-[#09090B] font-mono-tech text-[10px] font-bold cursor-pointer disabled:opacity-50"
            >
              {updateChecking ? t.updChecking : t.updCheckBtn}
            </button>
          </div>
        </div>

        {#if updateError}
          <div class="font-mono-tech text-[10px] text-[#9E4756] border border-[#9E4756]/40 bg-[#09090B] p-1.5">
            {updateError}
          </div>
        {/if}

        {#if updateInfo}
          <div class="border border-[#222226] bg-[#09090B] p-2 flex flex-col gap-1.5">
            {#if updateInfo.updateAvailable}
              <div class="font-mono-tech text-[10px] text-[#5E8B7E] font-bold">
                {t.updAvailable} v{updateInfo.latestVersion}
              </div>
              {#if updateInfo.notes}
                <div class="font-mono-tech text-[9.5px] text-[#6E6E77] max-h-24 overflow-y-auto whitespace-pre-wrap">
                  {updateInfo.notes}
                </div>
              {/if}
              <div class="flex gap-1.5 pt-1">
                {#if updateInfo.assetUrl && updateInfo.assetName}
                  <button
                    type="button"
                    onclick={downloadUpdate}
                    disabled={updateDownloading}
                    class="flex-1 py-1 bg-[#5E8B7E] text-[#09090B] font-mono-tech text-[10px] font-bold cursor-pointer disabled:opacity-50"
                  >
                    {updateDownloading ? t.updDownloading : t.updDownloadBtn}
                  </button>
                {/if}
                <button
                  type="button"
                  onclick={openReleasePage}
                  class="px-2.5 py-1 border border-[#222226] text-[#EDEDEF] font-mono-tech text-[10px] hover:border-[#FFFFFF] cursor-pointer"
                >
                  {t.updOpenRelease}
                </button>
              </div>
            {:else}
              <div class="font-mono-tech text-[10px] text-[#5E8B7E]">
                {t.updUpToDate} (v{updateInfo.latestVersion})
              </div>
            {/if}
          </div>
        {/if}
      </div>
    </div>
  {/if}
</div>
