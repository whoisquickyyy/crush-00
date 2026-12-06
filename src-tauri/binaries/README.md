# Sidecar Binaries

Place platform-specific `ffmpeg` and `ffprobe` binaries here before building with Tauri:

- Windows (`x86_64-pc-windows-msvc`):
  - `ffmpeg-x86_64-pc-windows-msvc.exe`
  - `ffprobe-x86_64-pc-windows-msvc.exe`
- macOS (`aarch64-apple-darwin` / `x86_64-apple-darwin`):
  - `ffmpeg-<target-triple>`
  - `ffprobe-<target-triple>`
- Linux (`x86_64-unknown-linux-gnu`):
  - `ffmpeg-x86_64-unknown-linux-gnu`
  - `ffprobe-x86_64-unknown-linux-gnu`
