# NOTICE

Video Frame Extractor
Copyright (C) 2026 Genius Teams

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU General Public License as published by the Free Software
Foundation, either version 3 of the License, or (at your option) any later
version. See [`LICENSE`](LICENSE) for the full text.

---

## Third-party components

### FFmpeg / FFprobe

This application bundles and invokes `ffmpeg.exe` and `ffprobe.exe` from the
[BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds) **`win64-gpl`**
build, which is licensed under the **GNU General Public License v3 or later**.
That GPL build is the reason this project as a whole is distributed under the
GPL-3.0.

- Upstream project: <https://ffmpeg.org/>
- Binary build used: `ffmpeg-master-latest-win64-gpl.zip`
- FFmpeg source code: <https://github.com/FFmpeg/FFmpeg>
- Licence text as shipped: `src-tauri/resources/ffmpeg/LICENSE.txt`
  (copied from the build's `gpl.txt` by the download script)

**The executables themselves are not kept in this repository.** Each is roughly
138 MB, well over GitHub's 100 MB per-file hard limit, so they are excluded by
[`.gitignore`](.gitignore) and fetched on demand:

```powershell
.\scripts\download-ffmpeg.ps1
```

See [`scripts/download-ffmpeg.ps1`](scripts/download-ffmpeg.ps1) for the exact
download URL and extraction steps. The accompanying `LICENSE.txt` *is* tracked
in this repository, as the GPL requires the licence to travel with the work.

### Runtime frameworks and libraries

The application's own dependencies are declared in
[`package.json`](package.json) (npm) and
[`src-tauri/Cargo.toml`](src-tauri/Cargo.toml) (crates.io), with exact resolved
versions pinned in `pnpm-lock.yaml` and `src-tauri/Cargo.lock`. All of them are
permissive (MIT and/or Apache-2.0); the authoritative licence text for each is
distributed inside the package itself, and is reproduced by
`pnpm licenses list` and `cargo license` / `cargo about` respectively.

Principal components:

- **Frontend** — Vue 3, Pinia, Vite, TypeScript, `@vitejs/plugin-vue`,
  `vue-tsc`, esbuild
- **Shell / IPC** — Tauri 2 (`tauri`, `tauri-build`, `@tauri-apps/api`,
  `@tauri-apps/cli`) with the `dialog`, `opener` and `fs` plugins
- **Rust runtime** — tokio, rayon, image, sysinfo, serde, serde_json, uuid,
  chrono, anyhow, thiserror, log, env_logger, urlencoding

None of these is distributed under a copyleft licence; the GPL obligation on
this project comes solely from the bundled FFmpeg GPL build described above.
