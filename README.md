# Wallpaperio

[![Windows 10/11 x64](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D4?logo=windows&logoColor=white)](https://github.com/ralyx/wallpaperio/releases)
[![Release](https://img.shields.io/github/v/release/ralyx/wallpaperio?include_prereleases&label=release)](https://github.com/ralyx/wallpaperio/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**Wallpaperio** is a native, single-binary live wallpaper engine for Windows 10 and 11 powered by a **Hybrid Direct3D 11 + Windows Media Foundation engine** with lazy **WebView2** fallback (**not** Electron).

It ships as a **fully standalone static executable** (zero VC++ Redistributable required on clean Windows 10/11 PCs) with an **Opal "Calm Tech"** glassmorphic control panel, a custom **Horizon Frame** icon, and direct desktop rendering behind your icons on both **Windows 11 24H2/25H2+ Raised Desktop** (`WS_EX_LAYERED` child under `Progman`) and **Classic Windows 10 / 11 ≤23H2** (`WorkerW`).

## Desktop builds

- Windows x64 is the full application. Choose the portable executable or the optional per-user MSI. Both use the same configuration.
- [Linux and macOS previews](platforms/README.md) are separate local-media players. Linux uses Rust with mpv on X11 or mpvpaper on wlroots. macOS uses Swift, AppKit and AVFoundation. See the platform guide for build commands and limitations.

## Native Windows controls

Run `.\wallpaperio.exe --compact` or select **Compact player** from the tray menu to use the native Rust/Win32 player. Select a display, choose a library item, import a file, pause all playback or skip to the next item. Closing the compact player leaves the wallpaper running. Choose **Full control panel** for all settings and playlist editing. Opening the compact player on its own does not launch WebView2. Web wallpapers and codec fallback still use it.

## Playlists and transitions on Windows

Select a display in **Library**, choose a wallpaper in **Playlist**, and select **Add to playlist**. Add a second item, set the interval and enable **Auto-rotate**. Use the arrows to reorder and **Next** to skip. Each display keeps its own list. Duplicate and Span have separate shared lists. Assigning an item outside the active list disables auto-rotation for that target.

The Rust timer runs while the panel is closed and stops counting while the target is paused or hibernated. For Duplicate it waits while all displays are paused. Missing local files are skipped. Queue settings persist, elapsed time and the exact playhead do not. Right-click the tray icon to change wallpaper, advance a playlist or toggle rotation without opening WebView2.

When switching videos within the same renderer, the outgoing frame fades over the incoming video for 450 ms. Native playback uses a short-lived GPU texture. If capture fails, switching still works without the fade. Switching between rendering backends is a cut.

## Key Features

- **Hybrid Native Direct3D 11 + Media Foundation Engine (`v0.2.0`)**
  - **Built-in shaders, static images, and H.264/AAC MP4 videos** render natively in **Direct3D 11** with **0 background WebView2 processes** (~15–25 MB RAM in one process).
  - **Automatic WebView2 fallback** spins up seamlessly only when needed (HTML, Web URLs, animated GIF/WebP, or unsupported video codecs), and unloads WebView2 completely when closed to tray.
  - **Standalone static CRT (`+crt-static`)** — runs right out of the box on fresh Windows 10/11 installations with no `VCRUNTIME140.dll` / VC++ Redistributable install needed.
- **4 Built-in GPU HLSL Shaders (Instant & Offline)**
  - *Aurora Borealis*, *Liquid Plasma*, *Cyber Horizon*, and *Constellation Drift*—compiled natively as Direct3D HLSL pixel shaders for smooth, low-CPU rendering.
- **Flexible Wallpaper Formats**
  - **Local Videos**: `.mp4`, `.webm`, `.mkv`, `.mov`, `.m4v`, `.ogv`, `.avi`, `.wmv` (native Media Foundation + DXGI hardware decode, with automatic WebView2 HTTP `206 Partial Content` fallback for exotic codecs).
  - **Animated Images**: `.gif`, `.webp`, `.apng` (freezes to a static canvas when paused to cut CPU/GPU usage to near zero).
  - **Static Images**: `.png`, `.jpg`, `.jpeg`, `.bmp`, `.avif` (native WIC + Direct3D 11 texture with optional smooth **GPU Ken Burns** motion and 0% idle CPU when Ken Burns is off).
  - **Interactive HTML & Web URLs**: local `.html`/`.htm` folders (with sibling CSS/JS/asset support) or live `http(s)://` pages.
  - Automatic `320×180` JPEG preview thumbnails and accent colors cached locally.
- **YouTube HD Downloader (`yt-dlp` + `ffmpeg`)**
  - Resolution-first picker (`Auto (Match Display)`, `720p`, `1080p`, `1440p`, `4K`) plus **Include Audio** toggle (prefers WebView2 hardware-friendly H.264/AAC).
  - Auto-detects `yt-dlp` and `ffmpeg` with **1-click install** (`winget`) and **`Update yt-dlp`** inside **Library → Import from YouTube**.
  - **Experimental Trimmer**: import YouTube Clips or custom `Start`/`End` ranges with quick presets (`First 15s`, `First 30s`, `Middle 20s`).
  - **Seamless Loop Crossfade**: optional `ffmpeg` post-processing to blend the end of a clip smoothly into its start.
  - **HTTP 403 Auto-Fallback**, streaming progress bar with cancellation, downloads disk usage readout, and automatic file cleanup when removing imported items.
- **Multi-Monitor Control**
  - Independent **per-display pause/resume** alongside **All Displays** controls.
  - **Per-display FPS, Resolution Scale, and Video GPU Mode overrides** (or inherit global **All Displays** defaults).
  - **Span** across the entire virtual desktop, **Duplicate** across monitors, or assign independent wallpapers per screen.
  - Interactive scaled monitor map with live status badges (`Playing`, `Paused`, `Hibernated`, `Muted`, `Low FPS`), `PerMonitorV2` DPI awareness, and negative virtual desktop coordinate support.
- **Performance & Memory Telemetry**
  - **Optimized WebView2 Private RAM** readout (core + WebView2 process tree) with a one-click **Optimize RAM** button.
  - Live **Active GPU Decode Mode** and **Per-Monitor FPS** stats (automatically paused while minimized to tray).
  - One-click presets (**Low**, **Balanced**, **High**, **Ultra**), **Video GPU Mode** (**Direct Hardware Overlay** or **Throttled Canvas**), **FPS Cap**, **Resolution Scale**, **Hardware Acceleration** toggle, **Process Priority**, and automatic pause on **Battery**, **Power Saver**, or **Session Lock / RDP**.
- **Game Mode**
  - Detects both **exclusive fullscreen** and **borderless windowed fullscreen** windows per monitor using `DWMWA_EXTENDED_FRAME_BOUNDS` (plus optional maximized windows).
  - Policies: **Per-Monitor (Recommended)**, **Pause All**, or **Always Run**.
  - Actions: **Pause**, **Hibernate** (`WebView2::TrySuspend`), **Mute**, or **Reduce FPS**, with per-app rules and a live running process picker.
- **Audio Mixer & Test Sound**
  - Per-display and master volume/mute controls integrated with Windows Volume Mixer, auto-unmute safeguards, a **Test Sound** chime button, and warnings when a video has no decodable audio track.
- **Diagnostics, Updates & Feedback**
  - **Automatic Crash Logs**: unexpected panics and fatal errors are written as readable reports to `%LOCALAPPDATA%\Wallpaperio\crash_logs` (automatically pruned to the latest 20 logs).
  - **In-App Updates** checks GitHub Releases on panel open, caching the result for 24 hours within the process. Review or dismiss the banner. Installation requires an explicit click. Only the official portable asset with its matching SHA-256 sidecar can self-update. The checksum detects corruption and is served from the same release as the executable.
  - **Feedback** sends reports through Formspree. Reply email and system diagnostics are optional. GitHub Issues opens a public draft for review. Use Copy Report to keep a local copy.
- **Always-Run Mode & System Tray**
  - **Start with Windows**, **Start minimized to tray**, and **Minimize to tray on close**.

## Planned (Beta)

- **Live Windows Color Sync** — dynamic wallpaper color sampling to sync Windows DWM titlebars, taskbar, and accent colors (with automatic backup and restore) is planned to return in a future **Beta** release.

## Download & Run

For full and compact Start menu shortcuts and a Windows uninstall entry, use `Wallpaperio-x64.msi` when available. Double-click the MSI, follow the setup wizard, and leave **Launch Wallpaperio** checked when you select **Finish**. The wizard and the full Start menu shortcut open the panel even if automatic startup is minimized. Quiet installations leave the app closed. It installs to `%LOCALAPPDATA%\\WallpaperioApp` for the current account. Disable Start with Windows and quit the tray app before uninstalling. User data stays in `%LOCALAPPDATA%\\Wallpaperio`.

For portable use:

1. Go to the [GitHub Releases](https://github.com/ralyx/wallpaperio/releases) page.
2. Download `wallpaperio.exe` (and optionally `wallpaperio.exe.sha256` to verify integrity).
3. Run `wallpaperio.exe` — standalone with no VC++ Redistributable or installer required (WebView2 Evergreen Runtime is only used for the Control Panel UI and HTML/Web URL/GIF wallpapers, and is preinstalled on Windows 11).

Optional PowerShell checksum verification:

```powershell
Get-FileHash .\wallpaperio.exe -Algorithm SHA256
Get-Content .\wallpaperio.exe.sha256
```

## Build from Source

Requires:
- Windows 10/11 (x64)
- WebView2 Evergreen Runtime (preinstalled on Windows 11)
- Rust (`x86_64-pc-windows-msvc`) + Visual Studio Build Tools (C++ workload)

```powershell
# Build release binary (via helper script that locates vcvars64.bat)
.\build.ps1

# Run unit tests
.\build.ps1 -Test

# Run non-interactive diagnostics smoke test
.\run.ps1 -SmokeTest

# Launch Wallpaperio Control Panel
.\run.ps1

# Launch minimized directly to tray
.\run.ps1 -Minimized
```

Or build directly with Cargo from a Visual Studio Developer PowerShell:

```powershell
cargo test --locked
cargo build --release --locked
```

Run `node scripts/check-ui.mjs` for DOM IDs, renderer syntax and English/Turkish key checks. Run `./installer/build.ps1` after a release build to create the optional MSI. The script fetches a checksum-pinned portable WiX compiler into `target`. Version tags publish Windows and Linux builds. The macOS preview is on hold and can only be built for testing by selecting the macOS option in a manual workflow run.

The UI interaction tests use a development-only DOM simulator. To run them without adding any runtime dependencies, use

~~~powershell
npm install --prefix target/ui-test --ignore-scripts --no-fund --no-audit jsdom@26.1.0
node scripts/test-panel.cjs
~~~

For the optional GPU transition test, set the environment variables WALLPAPERIO_TEST_VIDEO_1 and WALLPAPERIO_TEST_VIDEO_2 to distinct absolute H.264 clip paths and run the following in a Developer PowerShell.

~~~powershell
cargo test --locked video_handoff_releases_texture -- --ignored
~~~

## Feedback configuration

The default build uses the project’s public Formspree submission URL. For forks, set the build environment variable `FEEDBACK_FORM_ENDPOINT` to your own HTTPS form URL or an empty string for GitHub only. The URL is embedded in the binary. Never set it to a private key or a personal email. To set up your own destination, follow [Formspree’s form setup](https://help.formspree.io/articles/building-your-form/building-an-html-form).

The form receives the message, category, app version and any optional reply email and diagnostics. Only enable `FEEDBACK_UPLOADS=1` at build time for a provider that supports [file uploads](https://help.formspree.io/articles/building-your-form/file-uploads/). Files and crash logs require explicit selection. The app requires both an HTTP success and a positive JSON acknowledgement.

## Data & Storage

All user configuration, caches, and logs live in `%LOCALAPPDATA%\Wallpaperio\`:

- `config.json` — saved settings, monitor overrides, and wallpaper library
- `downloads\` — managed YouTube videos downloaded by Wallpaperio
- `tools\` — optional local `yt-dlp` / `ffmpeg` directory
- `thumbnails\` — cached JPEG preview thumbnails
- `crash_logs\` — automatic crash & panic diagnostic reports (latest 20 kept)
- `WebView2Data\` — WebView2 user data profile

## License

Licensed under the [MIT License](LICENSE) — Copyright (c) 2026 ralyx.
