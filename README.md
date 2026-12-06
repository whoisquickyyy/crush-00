<div align="center">

<img src="src-tauri/icons/logo.svg" width="72" height="72" alt="CRUSH // 00" />

# CRUSH // 00

**Компактный кроссплатформенный десктопный пресс для экстремального сжатия, конвертации медиа и генерации стикеров Telegram / Discord.**

`Tauri v2` • `Rust` • `Svelte 5` • `Tailwind CSS` • `FFmpeg Sidecar`

</div>

---

## Скриншоты

<div align="center">
  <table>
    <tr>
      <td align="center"><b>Главное окно / Режим АВТО</b></td>
      <td align="center"><b>Генератор стикеров и эмодзи (TG ПАК)</b></td>
    </tr>
    <tr>
      <td><img src="docs/screenshots/main-auto.png" width="320" alt="CRUSH 00 Auto Mode" /></td>
      <td><img src="docs/screenshots/tg-pack.png" width="320" alt="CRUSH 00 TG Pack Mode" /></td>
    </tr>
  </table>
</div>

---

## Возможности

- **Интерфейс Dark Precision / Industrial Brutalism (`440×610 px`)**: безрамочное окно, режим поверх всех окон (`[ PIN ]`), переключатель языка (`RU / EN`), нативный Drag-and-Drop пачек файлов и перетаскивание готовых результатов мышкой прямо в мессенджеры.
- **Автодетект GPU (`GPU READY` / `CPU_MODE`)**: поддержка `h264_nvenc`, `h264_videotoolbox` с автоматическим фоллбэком на `libx264` и потоковым прогрессом через `-progress pipe:1`.
- **Видео (`[ ВИДЕО ]`)**:
  - `DISCORD / TG (≤ 10 MB / ≤ 25 MB)` — расчёт целевого битрейта под лимит размера с контролем результата.
  - `WEB H.264` (`CRF 23`, `-movflags +faststart`).
  - `ЦИКЛ WEBM / GIF` (`libvpx-vp9` или `palettegen` + `paletteuse`).
  - `ИЗВЛЕЧЬ АУДИО` (`MP3 320K` / `WAV`).
- **Изображения (`[ ФОТО ]`, нативный Rust + `rayon`)**:
  - `WEBP 82%` — быстрая многопоточная конвертация.
  - `БЕЗ ПОТЕРЬ (NO EXIF)` — очистка метаданных и опциональный ресайз (`1080P` / `2K`).
- **Аудио (`[ АУДИО ]`)**: `MP3 320K` и `ЧИСТЫЙ WAV` (`16-bit / 44.1 kHz`).
- **Стикеры и эмодзи (`[ TG ПАК ]`)**:
  - `TG СТИКЕР (512PX)` — ресайз длинной стороны до `512px`, сжатие `≤ 512 KB`, опция `+ 4PX БЕЛАЯ ОБВОДКА`.
  - `TG ВИДЕО (.WEBM)` — `libvpx-vp9`, строго без звука (`-an`), `≤ 30 FPS`, `≤ 3.0 сек` (обрезка или ускорение `setpts`), сохранение альфа-канала (`yuva420p`), подбор битрейта `≤ 256 KB`.
  - `TG ЭМОДЗИ (100x100)` — центрирование на прозрачном холсте `100×100` (статика `≤ 256 KB` или VP9 `≤ 64 KB`).
  - `DISCORD ЭМОДЗИ / СТИКЕР` — `128×128` / `320×320` строго `≤ 256 KB` (включая подбор FPS и палитры для GIF).
- **Обновления с Git / GitHub Releases**: проверка новых релизов по `owner/repo` и загрузка установщика прямо из приложения (`ОБН` / `UPD`).

---

## Быстрый старт (разработка)

### 1. Требования
- Node.js 20+ и npm
- Rust toolchain (`cargo`, `rustc`)
- Бинарники `ffmpeg` и `ffprobe` в `src-tauri/binaries/` (см. [src-tauri/binaries/README.md](src-tauri/binaries/README.md))

### 2. Установка и запуск
```bash
npm install
npm run tauri dev
```

### 3. Сборка релизного пакета (локально)
```bash
npm run tauri build
```
