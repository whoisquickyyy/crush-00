<div align="center">

<img src="src-tauri/icons/logo.svg" width="84" height="84" alt="CRUSH // 00" />

<h1>CRUSH // 00</h1>

<p>
  <strong>Компактный индустриальный пресс для экстремального сжатия медиа, конвертации и генерации стикеров Telegram / Discord.</strong>
</p>

<p>
  <a href="https://github.com/whoisquickyyy/crush-00/releases/latest">
    <img src="https://img.shields.io/github/v/release/whoisquickyyy/crush-00?style=flat-square&label=Download&color=5E8B7E" alt="Download Latest Release" />
  </a>
  <img src="https://img.shields.io/badge/Tauri-v2-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri v2" />
  <img src="https://img.shields.io/badge/Rust-1.80+-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Svelte-5-FF3E00?style=flat-square&logo=svelte&logoColor=white" alt="Svelte 5" />
  <img src="https://img.shields.io/badge/FFmpeg-Sidecar-007808?style=flat-square&logo=ffmpeg&logoColor=white" alt="FFmpeg" />
  <img src="https://img.shields.io/badge/UI-RU%20%2F%20EN-5E8B7E?style=flat-square" alt="RU / EN" />
</p>

<p>
  <a href="#скриншоты">Скриншоты</a> •
  <a href="#возможности">Возможности</a> •
  <a href="#пресеты">Пресеты</a> •
  <a href="#установка-и-сборка">Установка и сборка</a>
</p>

</div>

---

## О проекте

**CRUSH // 00** — это быстрая утилита в стиле **Dark Precision / Industrial Brutalism** (`440×610 px`), созданная для тех, кому нужно мгновенно ужать видео под лимиты Discord/Telegram, почистить фото от EXIF или собрать валидный стикерпак без громоздких комбайнов.

- **Безрамочный компактный интерфейс** с режимом поверх всех окон (`[ PIN ]`)
- **Нативный Drag & Drop** пачек файлов + перетаскивание готовых файлов мышкой прямо в мессенджеры
- **Автодетект GPU** (`h264_nvenc`, `h264_videotoolbox`) с автоматическим фоллбэком на `libx264`
- **Потоковый прогресс** в реальном времени и телеметрия сэкономленного места за сессию
- **Двуязычный интерфейс (`RU / EN`)** и встроенная проверка обновлений из **GitHub Releases**

---

## Скриншоты

<div align="center">
  <table>
    <tr>
      <td align="center"><sub><b>[ АВТО ] — Главный экран пресса</b></sub></td>
      <td align="center"><sub><b>[ TG ПАК ] — Стикеры и эмодзи</b></sub></td>
    </tr>
    <tr>
      <td><img src="docs/screenshots/main-auto.png" width="330" alt="CRUSH 00 Auto Mode" /></td>
      <td><img src="docs/screenshots/tg-pack.png" width="330" alt="CRUSH 00 TG Pack Mode" /></td>
    </tr>
  </table>
</div>

---

## Пресеты

| Режим | Пресет | Что делает |
| :--- | :--- | :--- |
| **`[ АВТО ]`** | Авто-маршрутизация | Видео → `Discord/TG ≤ 10 MB`, Фото → `WebP 82%`, Аудио → `MP3 320K` |
| **`[ ВИДЕО ]`** | `DISCORD / TG` | Расчёт видеобитрейта под лимит **≤ 10 MB** или **≤ 25 MB** с авто-дожатием |
| **`[ ВИДЕО ]`** | `WEB H.264` | Кодирование с `CRF 23` и `-movflags +faststart` для мгновенного стриминга |
| **`[ ВИДЕО ]`** | `ЦИКЛ WEBM / GIF` | Зацикленный `VP9 .webm` или оптимизированный `.gif` (`palettegen`/`paletteuse`) |
| **`[ ВИДЕО ]`** | `ИЗВЛЕЧЬ АУДИО` | Извлечение дорожки в `MP3 320K` или `WAV (16-bit, 44.1 kHz)` |
| **`[ ФОТО ]`** | `WEBP 82%` | Многопоточная конвертация PNG/JPG в WebP на Rust + `rayon` |
| **`[ ФОТО ]`** | `БЕЗ ПОТЕРЬ` | Пересохранение без EXIF-метаданных + опциональный ресайз (`1080P` / `2K`) |
| **`[ АУДИО ]`** | `MP3 320K` / `WAV` | Конвертация в `320 kbps MP3` или чистый `PCM 16-bit / 44.1 kHz` |
| **`[ TG ПАК ]`** | `TG СТИКЕР (512PX)` | Ресайз до `512px`, сжатие **≤ 512 KB**, опция `+ 4PX БЕЛАЯ ОБВОДКА` |
| **`[ TG ПАК ]`** | `TG ВИДЕО (.WEBM)` | `libvpx-vp9`, без звука, `≤ 30 FPS`, `≤ 3.0 сек` (trim/speedup), `yuva420p`, **≤ 256 KB** |
| **`[ TG ПАК ]`** | `TG ЭМОДЗИ (100x100)` | Холст `100×100` (статика **≤ 256 KB** или VP9 **≤ 64 KB**) |
| **`[ TG ПАК ]`** | `DISCORD ASSET` | Эмодзи `128×128` или стикер `320×320` строго **≤ 256 KB** (включая GIF) |

---

## Установка и сборка

### Зависимости
- **Node.js** 20+ и `npm`
- **Rust** (`cargo`, `rustc`)
- Бинарники `ffmpeg` и `ffprobe` в `src-tauri/binaries/` (подробнее: [src-tauri/binaries/README.md](src-tauri/binaries/README.md))

### Запуск в режиме разработки
```bash
npm install
npm run tauri dev
```

### Сборка релизного бинарника / установщика
```bash
npm run tauri build
```
Готовый `.exe` и установщики (NSIS / MSI) появятся в `src-tauri/target/release/bundle/`.

---

<div align="center">
  <sub>Built with Tauri v2, Rust & Svelte 5 — CRUSH // 00</sub>
</div>
