<div align="center">

<img src="src-tauri/icons/icon.png" width="110" alt="crush // 00" />

# crush // 00

компактный пресс для сжатия медиа, конвертации и генерации стикеров telegram и discord

[![версия](https://img.shields.io/badge/версия-0.1.0-5E8B7E?style=flat-square)](https://github.com/whoisquickyyy/crush-00/releases)
[![статус](https://img.shields.io/badge/статус-бета-orange?style=flat-square)](https://github.com/whoisquickyyy/crush-00/releases)
[![платформы](https://img.shields.io/badge/платформы-windows-lightgrey?style=flat-square)](#сборка)

[![tauri](https://img.shields.io/badge/tauri-2-24C8DB?style=flat-square&logo=tauri&logoColor=white)](https://tauri.app)
[![svelte](https://img.shields.io/badge/svelte-5-FF3E00?style=flat-square&logo=svelte&logoColor=white)](https://svelte.dev)
[![typescript](https://img.shields.io/badge/typescript-5-3178C6?style=flat-square&logo=typescript&logoColor=white)](https://www.typescriptlang.org)
[![rust](https://img.shields.io/badge/rust-stable-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)

[![последний коммит](https://img.shields.io/github/last-commit/whoisquickyyy/crush-00?style=flat-square&label=последний%20коммит)](https://github.com/whoisquickyyy/crush-00/commits)
[![релиз](https://img.shields.io/github/v/release/whoisquickyyy/crush-00?style=flat-square&label=релиз)](https://github.com/whoisquickyyy/crush-00/releases)

</div>

<div align="center">

<table>
<tr>
<td width="50%"><img src="docs/screenshots/main-auto.png" alt="главный экран" /></td>
<td width="50%"><img src="docs/screenshots/tg-pack.png" alt="генератор стикеров" /></td>
</tr>
</table>

</div>

вся обработка идёт локально на стороне rust-ядра: интерфейс вызывает tauri-команды, видео и аудио проходят через встроенные sidecar-бинарники `ffmpeg` и `ffprobe` с потоковым прогрессом, а изображения сжимаются нативно через `image`, `webp` и `rayon`.

## что внутри

### видео

- **discord / tg (≤ 10 mb / ≤ 25 mb)** — узнаёт длительность через `ffprobe`, считает целевой видеобитрейт по формуле `((target_kb * 8) / duration_sec) - audio_kbps` и при необходимости пережимает, чтобы файл гарантированно влез в лимит
- **web h.264** — кодирование с `crf 23` и `-movflags +faststart`
- **цикл webm / gif** — зацикленный `libvpx-vp9` `.webm` или `.gif` с генерацией палитры (`palettegen` / `paletteuse`)
- **извлечь аудио** — выгрузка звуковой дорожки в `mp3 320k` или `wav`
- автодетект аппаратных энкодеров при старте (`h264_nvenc`, `h264_videotoolbox`) с фоллбэком на `libx264`

### изображения

- **webp 82%** — быстрая многопоточная конвертация png и jpg в webp через `rayon`
- **без потерь (no exif)** — пересохранение со снятием всех exif-метаданных и опциональным ресайзом (`ориг` / `1080p` / `2k`)

### стикеры и эмодзи

- **tg стикер (512px)** — пропорциональный ресайз длинной стороны до `512px`, итеративное сжатие в `.webp` / `.png` до `≤ 512 kb` и опциональная белая обводка `+ 4px` по альфа-каналу
- **tg видео (.webm)** — `libvpx-vp9`, строго без звука (`-an`), `≤ 30 fps`, сохранение прозрачности (`yuva420p`), длительность `≤ 3.0 сек` (обрезка или ускорение `setpts`) и автоподбор битрейта под `≤ 256 kb`
- **tg эмодзи (100x100)** — центрирование на прозрачный холст `100x100` (статика `≤ 256 kb` или видео vp9 `≤ 64 kb`)
- **discord эмодзи / стикер** — ресайз `128x128` или `320x320` со сжатием строго `≤ 256 kb` (для gif — подбор fps и палитры)
- после обработки в карточке выводится бейдж валидации (`TG_READY • 512x480 • 192 KB • VP9`)

### аудио

- **mp3 320k** — кодирование через `libmp3lame`
- **чистый wav** — `pcm_s16le`, `44.1 khz`, стерео

### интерфейс и обновления

- компактное безрамочное окно `440x610` в стиле dark precision с режимом поверх всех окон (`[ PIN ]`)
- нативный drag & drop пачки файлов, выбор через диалог и перетаскивание готового файла мышкой из очереди прямо в telegram или discord
- переключатель языка `ru / en` в шапке и встроенная проверка релизов с github (`обн` / `upd`) с загрузкой установщика

## сборка

### windows

нужны node 20+, rust stable; webview2 в windows 10/11 есть из коробки. перед сборкой положите `ffmpeg-x86_64-pc-windows-msvc.exe` и `ffprobe-x86_64-pc-windows-msvc.exe` в `src-tauri/binaries/` (подробнее в [src-tauri/binaries/README.md](src-tauri/binaries/README.md)).

```bash
npm install
npm run tauri dev      # разработка
npm run tauri build    # релиз + установщики (.exe / .msi)
```

готовые установщики лежат в [releases](https://github.com/whoisquickyyy/crush-00/releases/latest).

## что стоит учитывать

- бинарники `ffmpeg` и `ffprobe` не лежат в git-репозитории из-за ограничения github в 100 mb, но автоматически подтягиваются при сборке через github actions
- аппаратное кодирование (`GPU READY`) включается только если тестовый прогон `h264_nvenc` / `h264_videotoolbox` прошёл успешно, иначе используется `CPU_MODE` (`libx264`)
