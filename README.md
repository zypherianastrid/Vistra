<div align="center">
  <img src="rebrand/vistra-logo-and-text.svg" alt="Vistra Logo" width="180" />
  <h1>Vistra Media Player</h1>
  <p>
    <strong>All-in-One Photo, Video &amp; Audio Player, Side-by-Side Compare, and Non-Destructive Photo Editor for 64-bit Windows 10 &amp; 11</strong>
  </p>

  <p>
    <a href="https://github.com/zypherianastrid/Vistra/releases">
      <img src="https://img.shields.io/badge/version-0.4.2-2563eb.svg?style=for-the-badge" alt="Version 0.4.2" />
    </a>
    <a href="https://github.com/zypherianastrid/Vistra/releases">
      <img src="https://img.shields.io/badge/platform-Windows%20x64-0ea5e9.svg?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows x64" />
    </a>
    <a href="#tech-stack--architecture">
      <img src="https://img.shields.io/badge/Tauri%202-FFC131?style=for-the-badge&logo=tauri&logoColor=black" alt="Tauri 2" />
    </a>
    <a href="#tech-stack--architecture">
      <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust" />
    </a>
    <a href="#tech-stack--architecture">
      <img src="https://img.shields.io/badge/React%2019-20232A?style=for-the-badge&logo=react&logoColor=61DAFB" alt="React 19" />
    </a>
    <a href="#tech-stack--architecture">
      <img src="https://img.shields.io/badge/TypeScript-3178C6?style=for-the-badge&logo=typescript&logoColor=white" alt="TypeScript" />
    </a>
  </p>

  <p>
    <a href="https://github.com/zypherianastrid/Vistra/releases/latest">
      <strong>Download Installer: Vistra_0.4.2_x64-setup.exe (~6.0 MiB)</strong>
    </a>
    &nbsp;|&nbsp;
    <a href="https://github.com/zypherianastrid/Vistra/releases">
      <strong>All GitHub Releases</strong>
    </a>
  </p>
</div>

> **Download Installer:** Grab [`Vistra_0.4.2_x64-setup.exe`](https://github.com/zypherianastrid/Vistra/releases/latest) (NSIS 64-bit Setup with transparent Vistra icon & automatic Windows **85-format** associations) or `Vistra_0.4.2_x64_en-US.msi` (~8.6 MiB) from **[GitHub Releases](https://github.com/zypherianastrid/Vistra/releases)**.

---

## Why Vistra? Key Advantages

Most Windows users juggle three or four separate programs: an image viewer, a video player, a music player, and a quick photo editor. **Vistra unifies all four inside one ~6 MiB native Windows installer powered by Rust + SQLite + WebView2:**

1. **Unified Photo + Video + Audio + Non-Destructive Editor + Compare:** Manage your entire library (**85 native extensions**: `18` image, `15` video, `52` audio) in one virtualized date-grouped timeline, play lossless/lossy music with an **Audio Studio Stage**, watch MKV/MP4 videos with full Web Audio DSP & embedded subtitles, inspect EXIF/GPS/RGB histograms, compare two images pixel-for-pixel, or apply non-destructive edits & batch exports.
2. **Ultra-Compact (~6 MiB) & Rust-Accelerated:** Instead of shipping a ~150+ MiB Electron runtime, Vistra pairs a compiled Rust backend (`rayon` parallel WebP thumbnailing, `walkdir` indexing, bundled SQLite index, `notify` NTFS watcher) with the lightweight system WebView2 runtime.
3. **Full Audio Suite + Real-Time Web Audio FFT Spectrum & `.lrc` Lyrics:** Indexes **52 audio formats** (`MP3`, `FLAC`, `WAV`, `AAC`, `M4A`, `M4B`, `OGG`, `OPUS`, `WMA`, `AIFF`, `ALAC`, `APE`, `DSF`, `DFF`, `MIDI`, trackers, etc.) with pure-Rust duration probing (`WAV`, `FLAC`, `MP4/M4A`, `MKA/WebA`, `Ogg/Opus`, `MP3`), a calm dark **Audio Stage** with real-time Web Audio `AnalyserNode` visualizer, `.lrc` synchronized lyrics, and automatic external-player fallback for exotic codecs.
4. **VLC-Grade Audio & Video DSP Engine:** Includes **18 authentic VLC 10-band equalizer presets** (`60 Hz–16 kHz`), Preamp, **Dynamic Range Compressor**, **Spatializer**, **Stereo Channel Routing** (`Stereo`, `Left`, `Right`, `Reverse`, `Mono`), `0%–200%` Audio Boost, `±10.0s` delay sync, live Video Effects (`Hue`, `Gamma`, `Sharpen`, `Posterize`, `Rotate`, `Crop`), **A–B Loop**, Frame Stepping, Bookmarks, Chapters, Mouse Gestures, and selectable **VLC / Vistra shortcut profiles**.
5. **Pure-Rust Embedded `.mkv`/`.webm` Subtitles & Live Subtitle Studio:** Extracts embedded `S_TEXT/ASS` and `S_TEXT/UTF8` tracks directly in Rust, auto-discovers `.srt`/`.vtt`/`.ass`/`.ssa`/`.lrc` sidecars, and lets you customize font, edge outline/shadow/raised style, corner radius, opacity, and vertical alignment live in the **Subtitle Studio (`C`)**.
6. **True Frameless Always-On-Top PiP Mini-Window:** Spawns a dedicated borderless `alwaysOnTop` Tauri mini-window (`vistra://pip`) with Vistra's taskbar icon, automatic video aspect-ratio lock (zero black bars or forced cropping), synchronized subtitles, and two-way playback/seek sync back to the main viewer.
7. **Non-Destructive Photo Editing with Metadata Privacy:** Adjustments, RGB Tone Curves, HSL shifts, crops, retouching (`Spot Heal`, `Red-Eye`, `Clone`), and markup save cleanly to `.vistra.json` sidecars without touching originals, and exports let you keep EXIF or strip camera/GPS metadata in one click.
8. **Live Windows 11 Integration & Zero Bloat:** Syncs with Windows DWM wallpaper accent color changes in real time, supports Windows 11 `UserChoiceLatest` across **85 formats**, has **zero ads, zero cloud lock-in, and zero telemetry**, and seamlessly migrates existing databases & sidecars (`MediaPeak` / `PhotoPeak` → `Vistra`).

---

## Vistra vs. Competitors

| Capability | **Vistra v0.4.2** | **Windows Photos + Media Player** | **VLC Media Player** | **PotPlayer** | **ImageGlass / IrfanView** |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **Unified Photo + Video + Audio + Editor** | ✅ **All-in-One (85 formats)** | ⚠️ Split across 2 apps | ⚠️ Video/Audio only | ⚠️ Video/Audio focus | ❌ Image focus |
| **Installer Footprint (Windows x64)** | ✅ **~6.0 MiB (NSIS)** | Bundled in OS (heavy RAM) | ~42 MiB | ~35 MiB | ~5–35 MiB |
| **Virtualized Date-Grouped Grid + Parallel SQLite Cache** | ✅ (`rayon` + `rusqlite`) | ⚠️ Sluggish on huge folders | ❌ Basic folder list | ❌ Playlist list only | ❌ Browserless / limited |
| **Dedicated Audio Stage + FFT Spectrum + `.lrc` Lyrics** | ✅ (`52` formats + `.lrc`) | ⚠️ Basic player | ⚠️ Visualization only | ✅ Audio + lyrics | ❌ N/A |
| **10-Band Audio Equalizer (18 VLC Curves) + Compressor + Spatializer** | ✅ **18 Presets + DSP** | ❌ Basic EQ only | ✅ 10-Band EQ & DSP | ✅ Audio DSP | ❌ N/A |
| **Pure-Rust Embedded MKV Subtitles + Live Styling Studio** | ✅ (`S_TEXT/ASS` & `UTF8`) | ⚠️ Basic caption render | ⚠️ Settings dialog only | ✅ Rich styling | ❌ N/A |
| **Native Frameless Always-On-Top PiP (Zero Letterbox)** | ✅ **Dedicated Tauri Window** | ❌ Fixed aspect / missing | ⚠️ Minimal view | ✅ Floating mini mode | ❌ N/A |
| **Non-Destructive Photo Editor + Retouch + Batch Export** | ✅ **6 Tabs + `.vistra.json`** | ⚠️ Basic edits, destructive | ❌ Snapshot only | ❌ N/A | ⚠️ Destructive edits |
| **Side-by-Side Zoomed Image Comparison + EXIF/GPS/Histogram** | ✅ (`CompareView` + `Info`) | ❌ Separate windows | ❌ N/A | ❌ N/A | ⚠️ Basic / plugin |
| **100% Floating Zero-Chrome UI + Live Windows DWM Accent** | ✅ **Light / Dark / DWM** | ⚠️ Partial Fluent chrome | ❌ Classic Win32 UI | ⚠️ Skinnable Win32 UI | ⚠️ Classic toolbar UI |
| **Dual Shortcut Profiles (Native + VLC Keys) & `U`/`Esc` Hide UI** | ✅ (`Vistra` + `VLC`) | ❌ Fixed | ✅ Configurable | ✅ Configurable | ⚠️ Configurable |
| **Ad-Free, Zero Account & Zero Telemetry** | ✅ **100% Local** | ❌ Telemetry / OneDrive prompts | ✅ Open & offline | ⚠️ Sponsored installer option | ✅ Clean |

### Where Vistra Wins Out of the Box
- **Versus Windows Photos & Windows Media Player:** Vistra replaces both default apps with faster SQLite-backed folder/PC scanning, **52 audio formats**, a far more capable non-destructive editor (RGB Tone Curves, Spot Heal, Clone, Markup, Lanczos3 Resize, EXIF stripping), side-by-side zoomed compare, and real audio/video DSP (18 EQ presets, Audio Boost up to 200%, A–B Loop, Frame Stepping).
- **Versus VLC Media Player & PotPlayer:** Vistra brings VLC's beloved keyboard shortcuts, mouse gestures, 10-band EQ curves, bookmarks, chapters, A–B loop, synchronized lyrics/subtitles, and audio delay sync into a cohesive Light/Dark/DWM-accented desktop app that also manages, compares, and edits your entire photo collection.
- **Versus IrfanView / ImageGlass:** Alongside fast multi-format image viewing (including transparent PNG/SVG/WebP and EXIF/GPS inspection), Vistra delivers native HTTP `206` range video & lossless audio streaming, a live Audio Stage, embedded MKV subtitle extraction, dedicated Always-On-Top PiP, and full non-destructive JSON sidecars.

---

## What's New in v0.4.2

- **GitHub Auto-Update with SHA-256 Verification (`updater.rs` + Pengaturan → Tentang):**
  - Checks `https://api.github.com/repos/zypherianastrid/Vistra/releases/latest` directly from Rust (`ureq` + `rustls`), compares semantic versions, validates download URLs against an official GitHub allowlist, streams progress events, verifies the GitHub release **SHA-256** digest before installing, and launches the NSIS setup cleanly.
  - Adds an **auto-check on startup** toggle (enabled by default, quiet background check) and release notes preview in **Pengaturan → Tentang**.
- **Instant File Open (`file_assoc.rs`, `file_ops.rs`, `viewerStore.ts`, `App.tsx`):**
  - Skips rewriting 340+ HKCU registry keys and broadcasting `SHChangeNotify(SHCNE_ASSOCCHANGED)` on startup when the current executable already has all 85 formats registered.
  - External opens no longer block on synchronous thumbnail generation or full library refreshes; `ViewerView` renders on the first frame using the returned `PhotoItem` while thumbnail generation & sibling indexing run in the background.
- **Smooth First-Scroll in Collection (`GalleryView.tsx`, `thumbnail.rs`, `protocol.rs`):**
  - Removed per-frame Zustand `scrollOffsets` subscription/updates and stabilized `VirtualizedDateGrid` callbacks so `React.memo` keeps tiles calm while scrolling.
  - Added persistent `.fail` cache markers for unthumbnailable videos so Windows Shell COM (`0x8004B200`) is never retried on every launch or scroll.
- **Previously in v0.4.1:** Instant seek & `4 MiB` HTTP `206` range streaming, seek coalescing, `pendingSeekTargetRef` accumulation, and direct audio scrubbing.
- **Previously in v0.4.0:** Universal **52-format audio support** (`85` native formats total), **Audio Studio Stage** with real-time Web Audio FFT spectrum, pure-Rust `.lrc` synced lyrics & audio duration probing.

---

## Visual Showcase

### Audio Player Studio Stage (`v0.4.0`) & Mode Video Lanjutan

Dedicated studio listening console (`Audio Stage`) with live Web Audio `AnalyserNode` spectrum bars, `52` audio formats, `.lrc` synced lyrics, and full **Mode Video Lanjutan** (`V`) controls featuring 10-Band EQ (18 VLC presets), Compressor, Spatializer, Audio Boost (`200%`), and Video Effects.

| Audio Studio Stage (`FLAC` + Info Panel) | Mode Video Lanjutan (`EQ & DSP` + Speed OSD) | Subtitle Studio (`Kustomisasi` + Top Subtitle) |
| :---: | :---: | :---: |
| ![Vistra Audio Stage](docs/screenshots/14-audio-player-stage.png) | ![Vistra Video Player & Mode Video Lanjutan](docs/screenshots/10-video-player-advanced.png) | ![Vistra Subtitle Studio](docs/screenshots/12-subtitle-studio.png) |

### Image Viewer, Info/EXIF Panel & Side-by-Side Compare

Minimalist fullscreen canvas with 3 floating capsule cards, standalone **Edit** pill button, borderless transparent rendering for PNG/SVG/WebP assets, responsive bottom filmstrip, rich **Info & EXIF/GPS/RGB Histogram** drawer (`I`), and synchronized zoomed **Side-by-Side Compare View**.

| Light Mode (Default) | Dark Mode |
| :---: | :---: |
| ![Vistra Viewer Light Mode](docs/screenshots/03-viewer-light.png) | ![Vistra Viewer Dark Mode](docs/screenshots/04-viewer-dark.png) |

| Photo Info, EXIF, GPS & RGB Histogram (`I`) | Side-by-Side Zoomed Compare |
| :---: | :---: |
| ![Vistra Viewer Info Panel](docs/screenshots/05-viewer-info-panel.png) | ![Vistra Side-by-Side Compare](docs/screenshots/13-compare-view.png) |

### Collection & Multi-Extension Filter (`Semua / Foto / Video / Audio`)

High-speed row-virtualized date-grouped media grid (`Otomatis / Bulan / Hari / Tanpa grup`) with timeline year/month scrubber, paginated batching, `Semua / Foto / Video / Audio` quick filter, duration & favorite badges, single-click open, long-press / `Ctrl+Click` multi-selection, and bulk toolbar (`Album`, `Compare`, `Batch Edit`, `Batch Rename`, `Copy`, `Move`, `Export`, `Delete`).

| Collection (Light Mode) | Collection Dark + Extension & Rating Filter |
| :---: | :---: |
| ![Vistra Collection Light Mode](docs/screenshots/01-collection-light.png) | ![Vistra Collection Dark Filter](docs/screenshots/02-collection-dark-filter.png) |

### Non-Destructive Photo Editor

Interactive side-by-side **Sebelum / Sesudah** split comparison, 1-click Auto Enhance & Auto White Balance, RGB Tone Curve, HSL shifts, Clarity/Sharpen/NR/Vignette, **18 color presets**, Crop & Straighten with auto-zoom, vector/text Markup (Rust glyph rendering), Spot Heal / Red-Eye / Clone Retouch, post-crop multi-algorithm Resize (`Lanczos3`, `Catmull-Rom`, `Bilinear`, `Nearest`), and EXIF-aware export.

| Adjustments & Split Compare | Filter Presets (18 Built-In Styles) |
| :---: | :---: |
| ![Vistra Editor Adjust](docs/screenshots/06-editor-adjust.png) | ![Vistra Editor Filters](docs/screenshots/07-editor-filters.png) |

### Folder Management, Appearance & About Vistra

Scan the entire PC or manage individual watched folders with real-time NTFS syncing, switch Light / Dark / System themes synced to Windows DWM wallpaper accent color, customize grouped shortcuts (`Vistra` / `VLC` profiles), and inspect build info in **Pengaturan → Tentang**.

| Folders & Whole-PC Scan | Appearance & DWM Accent | About Vistra (`v0.4.2`) |
| :---: | :---: | :---: |
| ![Vistra Folders](docs/screenshots/08-folders.png) | ![Vistra Settings](docs/screenshots/09-settings.png) | ![Vistra About](docs/screenshots/11-settings-about.png) |

---

## Supported Formats (85 Native Formats)

- **18 Image Formats:** `.jpg`, `.jpeg`, `.jpe`, `.jfif`, `.png`, `.apng`, `.gif`, `.webp`, `.avif`, `.aviv`, `.bmp`, `.dib`, `.tif`, `.tiff`, `.ico`, `.svg`, `.tga`, `.qoi`
- **15 Video Formats:** `.mp4`, `.m4v`, `.webm`, `.mkv`, `.mov`, `.avi`, `.wmv`, `.flv`, `.ogv`, `.3gp`, `.ts`, `.mts`, `.m2ts`, `.mpg`, `.mpeg`
- **52 Audio Formats:**
  - *Common & Lossless:* `.mp3`, `.wav`, `.flac`, `.aac`, `.m4a`, `.m4b`, `.m4p`, `.m4r`, `.ogg`, `.oga`, `.opus`, `.wma`, `.weba`, `.mka`, `.aiff`, `.aif`, `.aifc`, `.alac`, `.ape`, `.wv`, `.wvc`, `.mpc`, `.tta`, `.tak`
  - *Hi-Res DSD / Surround / Studio / Telephony:* `.dsf`, `.dff`, `.ac3`, `.eac3`, `.dts`, `.dtshd`, `.spx`, `.ra`, `.ram`, `.amr`, `.awb`, `.caf`, `.au`, `.snd`, `.voc`, `.gsm`, `.3ga`, `.mp1`, `.mp2`, `.mpa`
  - *MIDI & Tracker:* `.mid`, `.midi`, `.rmi`, `.mod`, `.xm`, `.it`, `.s3m`, `.kar`
- **5 Subtitle & Synchronized Lyric Formats (+ Embedded MKV/WebM):** Embedded `S_TEXT/ASS` & `S_TEXT/UTF8` + sidecar/external `.srt`, `.vtt`, `.ass`, `.ssa`, `.lrc`

---

## Tech Stack & Architecture

<div align="center">
  <img src="https://skillicons.dev/icons?i=tauri,rust,react,ts,vite,sqlite,css,py" alt="Tech Stack Icons" />
</div>

<br />

| Layer | Technology | Role in Vistra |
| :--- | :--- | :--- |
| **Desktop Shell & IPC** | **Tauri 2** | Lightweight WebView2 shell, custom `vistra://` protocol with HTTP `206` Range streaming (`4 MB` chunks + path cache), Win32 DWM accent sync, Native Always-On-Top PiP window & NSIS 85-format file associations |
| **Native Backend & Imaging** | **Rust** | Multi-threaded folder & whole-PC indexing (`walkdir`, `notify`), parallel WebP thumbnailing (`rayon`), EXIF/GPS parsing, audio header/duration probing (`WAV`/`FLAC`/`MP4`/`MKA`/`OGG`/`MP3`), EBML `.mkv` subtitle & `.lrc` lyrics parsing, non-destructive imaging pipeline (`image`, `fast_image_resize`), and path-traversal security guards |
| **Frontend UI** | **React 19** | Custom zero-native-control UI design system, virtualized date-grouped gallery (`Semua`/`Foto`/`Video`/`Audio`), floating photo viewer, compare view, video player + **Audio Studio Stage** with Web Audio DSP & FFT visualizer, and 6-tab photo editor |
| **Type Safety & State** | **TypeScript + Zustand** | Strict typing (`strict`, `exactOptionalPropertyTypes`), reactive stores, undo/redo editor history, and persisted user settings (`vistra.*.v1` with legacy migration) |
| **Database & Verification** | **SQLite + Python/Playwright** | Bundled `rusqlite` media index + automated Cargo (`51` Rust tests) and Playwright E2E test suites (`28` suites across audio, video, VLC behaviors, contrast, PiP, editor, and audit security) |

---

## Keyboard Shortcuts

All shortcuts can be customized in **Pengaturan → Pintasan**, with one-click switching between the **Vistra** and **VLC** preset profiles.

| Context | Shortcut (Vistra Default) | Action |
| :--- | :--- | :--- |
| Viewer | `←` / `→` | Previous / Next media |
| Viewer | `+` / `-` | Zoom In (auto-hide UI) / Zoom Out (reveal UI) |
| Viewer | `0` / `1` | Fit to screen / 100% actual size |
| Viewer | `R` / `Shift+R` | Rotate 90° CW / Counter-clockwise |
| Viewer | `I` | Toggle Info, EXIF, GPS & RGB Histogram panel |
| Viewer | `E` | Enter Non-Destructive Photo Editor |
| Viewer | `Space` / `F` | Slideshow / Fullscreen |
| Video & Audio Player | `Space` / `M` / `B` | Play / Pause (`Space`), Mute (`M`), Audio Boost toggle (`B`) |
| Video & Audio Player | `←` / `→` (`Shift` + arrows) | Seek -5s / +5s (or -10s / +10s) — works even when UI is hidden |
| Video & Audio Player | `[` / `]` / `=` / `-` / `Backspace` | Coarse/fine playback speed (`0.25×`–`4×`) & reset `1×` |
| Video & Audio Player | `,` / `.` | Step backward / forward 1 frame (video) |
| Video & Audio Player | `Shift+L` / `Ctrl+G` / `Ctrl+B` | A–B Loop point / Go to Time / Add Time Bookmark |
| Video & Audio Player | `PageUp` / `PageDown` | Previous / Next MKV Chapter |
| Video & Audio Player | `G` / `H` / `J` / `K` | Adjust Subtitle/Lyric (`±50ms`) / Audio (`±50ms`) delay |
| Video & Audio Player | `U` / `Esc` | Lock Hide Player UI (`U`) / immediately reveal hidden UI (`Esc`) |
| Video & Audio Player | `C` / `V` | Open Subtitle/Lyrics Studio (`C`) / Toggle EQ & Effects |
| Video Player | `A` / `Shift+C` / `R` / `Shift+S` | Cycle Aspect Ratio / Crop / Rotate 90° / Capture PNG frame |
| Editor | `Ctrl+Z` / `Ctrl+Y` / `Ctrl+S` | Undo / Redo / Save edits |
| Editor | `Esc` | Exit back to Viewer (prompts if unsaved) |

---

## Development & Building

### Prerequisites

- **Node.js 20+** and **npm**
- **Rust (stable MSVC toolchain)** on Windows
- **Python 3.10+** + `playwright` (for E2E verification)

### Install & Run in Dev Mode

```powershell
npm install
npm run tauri dev
```

### Typecheck, Lint, Format & Test

```powershell
npm run format:check
npm run typecheck
npm run lint
npm run build
cargo test --manifest-path src-tauri\Cargo.toml --jobs 2
```

Run the Playwright E2E suites sequentially:

```powershell
python tests/test_vistra_audio.py
python tests/test_vistra_video.py
python tests/test_vlc_features.py
python tests/test_audit_fixes.py
python tests/test_contrast_subtitle_studio.py
python tests/test_pip_window.py
python tests/test_editor_production.py
```

### Build Windows x64 Installer

```powershell
# Using the helper batch script (non-interactive flag available via --no-pause):
.\build-installer.bat

# Or directly via npm:
npm run tauri build
```

Outputs are generated under:
- `src-tauri/target/release/bundle/nsis/Vistra_0.4.2_x64-setup.exe` (NSIS Setup 64-bit)
- `src-tauri/target/release/bundle/msi/Vistra_0.4.2_x64_en-US.msi` (MSI 64-bit)
