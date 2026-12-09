# Video Frame Extractor（FFmpeg 影片轉圖片工具）

[English](README.md) · **繁體中文**

以 FFmpeg 為核心的圖形化影片畫面擷取工具。擷取時完整保留來源解析度（不縮放、
不轉檔降質），並提供批次佇列、時間軸預覽與畫面篩選。

Windows 桌面應用，以 Tauri 2（Rust）+ Vue 3 開發，操作介面為繁體中文。

![version](https://img.shields.io/badge/version-0.3.1-blue)
![platform](https://img.shields.io/badge/platform-Windows%20x64-lightgrey)
![licence](https://img.shields.io/badge/licence-GPL--3.0-green)

---

## 功能

**五種擷取模式**

| 模式 | 說明 |
| --- | --- |
| `fps` | 每秒固定張數 |
| `everynseconds` | 每隔 N 秒一張 |
| `everynframes` | 每隔 N 個來源影格一張 |
| `keyframes` | 只取關鍵幀（I-frame） |
| `scenechange` | 場景變化時擷取，門檻可調 |

**輸出格式** — PNG、JPEG（品質可調）、WebP（可選無損）。預設保留原始解析度；
自動旋轉會依來源的旋轉中介資料校正方向。

**操作流程**

- 可一次拖入多部影片，各自並行以 FFprobe 分析後排入佇列；佇列可重新排序，
  個別工作可單獨取消。
- **擷取範圍** — 開始／結束時間碼，皆可一鍵設為目前預覽時間點。範圍反向時會
  停用「開始擷取」並說明原因。
- **時間軸 scrubber** 搭配畫面預覽，對每個時間點直接 seek 取幀，而非線性解碼
  整部影片。
- **畫面篩選** — 排除黑畫面、模糊畫面（Laplacian 變異數）與重複畫面（aHash），
  三者門檻獨立可調。於擷取完成後執行，並回報自己的進度。
- **執行前預估輸出張數**，依各模式分別推算，並據此檢查磁碟可用空間。
- 串流式進度顯示，含已耗時與預估剩餘時間；可選每批產生 `metadata.json`、
  可選建立輸出子資料夾、可選完成後自動開啟輸出資料夾。
- 離開程式時會終止所有 FFmpeg 子行程，不留下繼續寫檔的孤兒 `ffmpeg.exe`。

版本沿革見 [`CHANGELOG.md`](CHANGELOG.md)，完整規格見
[`spec/video-frame-extractor-spec-v0.1.md`](spec/video-frame-extractor-spec-v0.1.md)。

---

## 技術架構

- **前端** — Vue 3.5、TypeScript、Pinia 4、Vite 8
- **後端** — Rust（edition 2021）、Tauri 2、tokio、rayon、`image`、sysinfo
- **媒體處理** — FFmpeg / FFprobe，以 Tauri resources 形式打包
- **套件管理** — pnpm

---

## 環境需求

- Windows x64
- [Node.js](https://nodejs.org/) 與 [pnpm](https://pnpm.io/) **11 或更新版本**
  （`pnpm-workspace.yaml` 使用 pnpm 11 才有的 `allowBuilds` 鍵）
- [Rust](https://rustup.rs/) **1.77 或更新版本**
- Microsoft Visual C++ Build Tools 與 WebView2 執行環境
  （參見 [Tauri 的前置需求](https://v2.tauri.app/start/prerequisites/)）

---

## 開始使用

**1. 安裝相依套件**

```powershell
pnpm install
```

**2. 下載 FFmpeg — 這一步不可略過**

```powershell
.\scripts\download-ffmpeg.ps1
```

`ffmpeg.exe` 與 `ffprobe.exe` 各約 138 MB，超過 GitHub 單檔 100 MB 上限，因此
**未**納入本倉庫。此腳本會下載
[BtbN](https://github.com/BtbN/FFmpeg-Builds) 的 `win64-gpl` build 至
`src-tauri/resources/ffmpeg/`，並一併複製其授權文字。腳本具冪等性 —— 兩支執行檔
都已存在時會直接略過。

`src-tauri/tauri.conf.json` 的 `bundle.resources` 明確列出這兩個路徑，因此
**略過此步驟會導致 `pnpm tauri build` 直接失敗。**

**3. 開發模式執行**

```powershell
pnpm tauri dev
```

Vite 開發伺服器以 `strictPort` 綁定 1420 連接埠，該埠必須未被占用。

**4. 打包安裝檔**

```powershell
pnpm tauri build
```

產物為 NSIS 安裝檔，位於 `src-tauri/target/release/bundle/`。請注意完整 Rust
建置體積龐大 —— `target/` 目錄可達 10 GB 以上。

**其他指令**

```powershell
pnpm typecheck
```

```powershell
cargo test --manifest-path src-tauri/Cargo.toml
```

---

## 專案結構

```
src/                  Vue 前端
  components/         DropZone、TimelineScrubber、JobQueue、PreviewPanel、
                      ExtractionSettings、OutputSettings、ProgressPanel、
                      VideoInfoPanel、SettingsDialog
  stores/             Pinia store（jobStore、settingsStore）
  composables/        共用邏輯（formatters）
  types/              與 Rust models 對應的共用型別
src-tauri/            Rust 後端
  src/commands/       對前端開放的 IPC 介面
  src/services/       ffmpeg、ffprobe、前處理、metadata、設定、
                      磁碟空間、日誌
  src/models/         job、影片資訊、擷取設定
  src/utils/          app dirs、fps、路徑消毒、進度解析
  src/tests.rs        單元測試與端到端測試
  resources/ffmpeg/   打包用執行檔（需下載，未進版控）
scripts/              download-ffmpeg.ps1
spec/                 規格書，以及早期 WinUI 3 設計稿（保留作為參考）
```

---

## 授權

[GNU General Public License v3.0](LICENSE)。Copyright © 2026 Genius Teams。

本專案採用 GPL 是因為打包了 FFmpeg 的 GPL build。第三方元件與其授權詳見
[`NOTICE.md`](NOTICE.md)。
