# Video Frame Extractor

**English** · [繁體中文](README.zh-TW.md)

A GUI video-to-stills tool built on FFmpeg. Extracts frames at the resolution of
the source — no re-scaling, no quality loss — with a batch queue, a timeline
preview and optional frame filtering.

Windows desktop app, built with Tauri 2 (Rust) and Vue 3. The user interface is
in Traditional Chinese.

![version](https://img.shields.io/badge/version-0.3.1-blue)
![platform](https://img.shields.io/badge/platform-Windows%20x64-lightgrey)
![licence](https://img.shields.io/badge/licence-GPL--3.0-green)

---

## Features

**Five extraction modes**

| Mode | Behaviour |
| --- | --- |
| `fps` | A fixed number of frames per second |
| `everynseconds` | One frame every N seconds |
| `everynframes` | One frame every N source frames |
| `keyframes` | Keyframes (I-frames) only |
| `scenechange` | On scene change, with an adjustable threshold |

**Output** — PNG, JPEG (adjustable quality) or WebP (lossless option). Original
resolution is preserved by default; auto-rotation honours the source's rotation
metadata.

**Workflow**

- Drag and drop multiple videos; each is analysed with FFprobe in parallel and
  queued. The queue can be reordered, and jobs cancelled individually.
- **Extraction range** — start/end timecodes, each settable from the current
  preview position in one click. An inverted range disables extraction and says
  why.
- **Timeline scrubber** with frame preview, seeking directly to each timestamp
  rather than decoding linearly.
- **Frame filtering** — discard black frames, blurry frames (Laplacian
  variance) and near-duplicate frames (aHash), each with its own threshold. Runs
  after extraction and reports its own progress.
- **Estimated output count** shown before you start, derived per mode, plus a
  free-disk-space check against that estimate.
- Streaming progress with elapsed and estimated remaining time; optional
  `metadata.json` per batch; optional output subfolder; optionally opens the
  output folder when done.
- All FFmpeg child processes are terminated on exit — no orphaned `ffmpeg.exe`
  left writing files.

See [`CHANGELOG.md`](CHANGELOG.md) for the release history and
[`spec/video-frame-extractor-spec-v0.1.md`](spec/video-frame-extractor-spec-v0.1.md)
for the full specification.

---

## Tech stack

- **Frontend** — Vue 3.5, TypeScript, Pinia 4, Vite 8
- **Backend** — Rust (edition 2021), Tauri 2, tokio, rayon, `image`, sysinfo
- **Media** — FFmpeg / FFprobe, bundled as Tauri resources
- **Package manager** — pnpm

---

## Requirements

- Windows x64
- [Node.js](https://nodejs.org/) and [pnpm](https://pnpm.io/) **11 or newer**
  (`pnpm-workspace.yaml` uses the `allowBuilds` key, introduced in pnpm 11)
- [Rust](https://rustup.rs/) **1.77 or newer**
- Microsoft Visual C++ Build Tools and the WebView2 runtime
  (see [Tauri's prerequisites](https://v2.tauri.app/start/prerequisites/))

---

## Getting started

**1. Install dependencies**

```powershell
pnpm install
```

**2. Fetch FFmpeg — do not skip this**

```powershell
.\scripts\download-ffmpeg.ps1
```

`ffmpeg.exe` and `ffprobe.exe` are about 138 MB each, over GitHub's 100 MB
per-file limit, so they are **not** kept in this repository. The script
downloads the [BtbN](https://github.com/BtbN/FFmpeg-Builds) `win64-gpl` build
into `src-tauri/resources/ffmpeg/` and copies its licence text alongside. It is
idempotent — it exits early if both binaries are already present.

`src-tauri/tauri.conf.json` lists those two paths under `bundle.resources`, so
**`pnpm tauri build` fails outright if this step is skipped.**

**3. Run in development**

```powershell
pnpm tauri dev
```

The Vite dev server binds port 1420 with `strictPort`, so that port must be
free.

**4. Build a release installer**

```powershell
pnpm tauri build
```

Produces an NSIS installer under `src-tauri/target/release/bundle/`. Note that a
full Rust build is large — the `target/` directory can reach well over 10 GB.

**Other scripts**

```powershell
pnpm typecheck
```

```powershell
cargo test --manifest-path src-tauri/Cargo.toml
```

---

## Project layout

```
src/                  Vue frontend
  components/         DropZone, TimelineScrubber, JobQueue, PreviewPanel,
                      ExtractionSettings, OutputSettings, ProgressPanel,
                      VideoInfoPanel, SettingsDialog
  stores/             Pinia stores (jobStore, settingsStore)
  composables/        shared helpers (formatters)
  types/              shared types, mirroring the Rust models
src-tauri/            Rust backend
  src/commands/       the IPC surface exposed to the frontend
  src/services/       ffmpeg, ffprobe, preprocess, metadata, settings,
                      disk space, logging
  src/models/         job, video info, extraction settings
  src/utils/          app dirs, fps, path sanitiser, progress parser
  src/tests.rs        unit and end-to-end tests
  resources/ffmpeg/   bundled binaries (fetched, not committed)
scripts/              download-ffmpeg.ps1
spec/                 specification, plus an earlier WinUI 3 design study
                      kept for reference
```

---

## Licence

[GNU General Public License v3.0](LICENSE). Copyright © 2026 Genius Teams.

This project is GPL because it bundles an FFmpeg GPL build. See
[`NOTICE.md`](NOTICE.md) for third-party components and their licences.
