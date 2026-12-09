# FFmpeg Video Frame Extractor GUI

## 軟體功能規格書

* 文件名稱：`video-frame-extractor-spec-v0.1.md`
* 軟體暫定名稱：**Frame Extractor GUI**
* 版本：v0.1
* 文件日期：2026-08-01
* 主要平台：Windows 10／11 64-bit
* 核心引擎：FFmpeg
* 軟體型態：離線桌面 GUI 應用程式

---

# 1. 專案概述

## 1.1 開發目的

建立一套以 FFmpeg 為核心的圖形化影片畫面擷取工具。

使用者可透過 GUI：

1. 上傳或拖曳影片。
2. 設定每秒需要擷取幾張影像。
3. 保留影片原始畫面的最高解析度，不進行縮小。
4. 將擷取出的圖片自動儲存至軟體目錄下的 `output` 資料夾。
5. 查看執行進度、預估輸出數量與處理結果。

本軟體主要用於：

* AI 訓練資料建立
* 電腦視覺資料前處理
* 影片內容分析
* 產品與實驗影像擷取
* 監視影片畫面抽取
* 影片逐格檢查
* 教學與研究用途

---

# 2. 產品定位

## 2.1 核心定位

本軟體不是影片剪輯器，而是一套專注於「從影片批次擷取高解析度靜態畫面」的工具。

主要設計原則：

* 操作簡單
* 離線運作
* 不壓縮原始影片
* 不改變原始影片
* 保留來源畫面解析度
* 清楚顯示處理進度
* 可重複執行
* 輸出檔案命名一致
* FFmpeg 指令與錯誤可追蹤

## 2.2 第一版範圍

第一版主要支援：

* 單一影片處理
* 多影片佇列處理
* 每秒固定擷取張數
* PNG、JPEG 圖片輸出
* 原始解析度輸出
* 指定時間範圍
* 處理進度與錯誤紀錄
* Windows EXE 安裝或免安裝版本

---

# 3. 技術架構建議

## 3.1 建議技術選型

推薦使用以下架構：

| 模組         | 建議技術                |
| ---------- | ------------------- |
| 桌面框架       | Tauri 2.x           |
| 後端邏輯       | Rust                |
| 前端介面       | HTML、CSS、TypeScript |
| 前端框架       | Vue 3 或 React       |
| 影片處理       | FFmpeg              |
| 影片資訊讀取     | FFprobe             |
| 設定檔        | JSON                |
| 日誌格式       | TXT 或 JSON Lines    |
| Windows 封裝 | MSI 或 NSIS          |
| 可攜版        | Portable EXE        |

選擇 Rust 與 Tauri 的理由：

* 安裝檔案較小
* 記憶體使用量低
* 適合執行 FFmpeg sidecar process
* 容易取得 FFmpeg 即時輸出
* 可安全管理檔案系統
* 適合建立 Windows 原生應用程式
* 後續可擴充 macOS 與 Linux

替代方案可使用：

* Python + PySide6
* C# + WPF
* Electron + Node.js

若以 Windows 為主要平台且希望快速開發，C# WPF 亦為可行選項；若希望跨平台並控制安裝容量，優先採用 Tauri。

---

# 4. 系統架構

```mermaid
flowchart LR
    A[使用者選擇影片] --> B[GUI 前端]
    B --> C[後端檔案驗證]
    C --> D[FFprobe 讀取影片資訊]
    D --> E[顯示解析度與影片長度]
    E --> F[使用者設定每秒擷取張數]
    F --> G[建立輸出資料夾]
    G --> H[產生 FFmpeg 指令]
    H --> I[執行 FFmpeg]
    I --> J[解析 FFmpeg 處理進度]
    J --> K[更新 GUI 進度條]
    I --> L[輸出 PNG 或 JPEG]
    L --> M[產生處理摘要與 Log]
```

---

# 5. 主要使用流程

## 5.1 標準流程

1. 使用者啟動軟體。
2. 軟體確認 FFmpeg 與 FFprobe 是否可用。
3. 使用者點選「選擇影片」或將影片拖曳至視窗。
4. 軟體使用 FFprobe 讀取：

   * 檔案名稱
   * 影片格式
   * 影片長度
   * 影片解析度
   * 原始幀率
   * 編碼格式
   * 檔案大小
5. 使用者設定每秒擷取張數。
6. 使用者選擇輸出格式。
7. 軟體計算預估輸出張數。
8. 使用者按下「開始擷取」。
9. 軟體建立對應輸出資料夾。
10. 後端執行 FFmpeg 指令。
11. GUI 即時顯示：

    * 已處理時間
    * 目前進度
    * 已輸出張數
    * 預估剩餘張數
12. 處理完成後顯示結果。
13. 使用者可點選「開啟輸出資料夾」。

---

# 6. GUI 介面規格

## 6.1 主畫面配置

建議使用單頁式介面。

```text
┌──────────────────────────────────────────────────────────┐
│ Frame Extractor GUI                              [設定]  │
├──────────────────────────────────────────────────────────┤
│                                                          │
│        拖曳影片至此處                                    │
│        或                                                │
│        [ 選擇影片 ]                                      │
│                                                          │
├──────────────────────────────────────────────────────────┤
│ 影片資訊                                                 │
│ 檔案名稱：sample.mp4                                     │
│ 解析度：3840 × 2160                                      │
│ 影片長度：00:05:32                                       │
│ 原始幀率：29.97 fps                                      │
│ 編碼格式：H.264                                          │
│ 檔案大小：1.25 GB                                        │
├──────────────────────────────────────────────────────────┤
│ 擷取設定                                                 │
│ 每秒擷取：[ 1.00 ] 張                                    │
│ 輸出格式：[ PNG ▼ ]                                      │
│ 時間範圍：[全部影片 ▼]                                   │
│ 開始時間：[00:00:00.000]                                 │
│ 結束時間：[00:05:32.000]                                 │
│                                                          │
│ ☑ 保留原始解析度                                         │
│ ☑ 自動依影片名稱建立資料夾                               │
│ ☑ 完成後開啟輸出資料夾                                   │
├──────────────────────────────────────────────────────────┤
│ 預估輸出：332 張                                         │
│ 預估磁碟空間：約 1.8 GB                                  │
│                                                          │
│ [ 開始擷取 ]  [ 暫停 ]  [ 取消 ]                         │
├──────────────────────────────────────────────────────────┤
│ 進度：██████████████░░░░░░ 68%                           │
│ 已輸出：226 / 332 張                                     │
│ 狀態：正在處理 00:03:46 / 00:05:32                       │
├──────────────────────────────────────────────────────────┤
│ [ 開啟輸出資料夾 ] [ 查看 Log ]                          │
└──────────────────────────────────────────────────────────┘
```

---

# 7. 功能需求

## 7.1 影片匯入

### FR-001 選擇影片

使用者可透過系統檔案選擇器選擇影片。

支援副檔名至少包括：

* `.mp4`
* `.mov`
* `.avi`
* `.mkv`
* `.wmv`
* `.m4v`
* `.webm`
* `.mpeg`
* `.mpg`
* `.ts`
* `.mts`
* `.m2ts`

實際可處理格式以 FFmpeg 支援範圍為準。

### FR-002 拖曳匯入

使用者可將影片檔案拖曳至 GUI 指定區域。

拖曳後應：

1. 驗證檔案是否存在。
2. 驗證是否為 FFmpeg 可讀取的影片。
3. 呼叫 FFprobe 讀取影片資訊。
4. 顯示影片摘要。

### FR-003 多影片佇列

第一版應支援一次加入多個影片。

每個影片應具有獨立狀態：

* 等待中
* 分析中
* 處理中
* 已完成
* 已取消
* 發生錯誤

預設採逐一處理，避免多個 FFmpeg process 同時執行造成磁碟與 CPU 過度負載。

---

## 7.2 影片資訊分析

### FR-004 FFprobe 分析

軟體應使用 FFprobe 取得：

* 檔案完整路徑
* 檔案名稱
* 容器格式
* 影片編碼器
* 影片長度
* 寬度
* 高度
* 顯示比例
* 平均幀率
* 原始幀率
* 位元率
* 檔案大小
* 旋轉資訊
* 色彩格式
* 是否包含 HDR metadata

建議使用 JSON 格式輸出：

```bash
ffprobe -v error -print_format json -show_format -show_streams "input.mp4"
```

---

## 7.3 每秒擷取張數

### FR-005 擷取頻率設定

使用者可以設定每秒擷取張數。

允許輸入：

* 0.01 張／秒
* 0.1 張／秒
* 0.5 張／秒
* 1 張／秒
* 2 張／秒
* 5 張／秒
* 10 張／秒
* 30 張／秒
* 自訂數值

設定範圍：

* 最小值：0.01 張／秒
* 最大值：來源影片有效幀率
* 小數位數：最多 3 位

範例：

|      設定 | 實際效果       |
| ------: | ---------- |
| 0.1 張／秒 | 每 10 秒擷取一張 |
| 0.5 張／秒 | 每 2 秒擷取一張  |
|   1 張／秒 | 每秒一張       |
|   2 張／秒 | 每 0.5 秒一張  |
|  10 張／秒 | 每 0.1 秒一張  |

### FR-006 幀率上限檢查

若使用者設定的擷取張數高於影片原始幀率，軟體應顯示警告：

> 設定值高於來源影片幀率。重複擷取不會產生更多不同畫面。

預設不允許超過影片來源幀率，除非使用者啟用進階設定。

---

## 7.4 最高解析度輸出

### FR-007 保留原始解析度

「最高解析度」定義為：

* 使用影片解碼後的原始寬度與高度
* 不執行縮放
* 不執行裁切
* 不降低影像尺寸
* 不將低解析度影片人工放大

例如：

| 影片解析度       | 輸出圖片解析度     |
| ----------- | ----------- |
| 1920 × 1080 | 1920 × 1080 |
| 3840 × 2160 | 3840 × 2160 |
| 7680 × 4320 | 7680 × 4320 |
| 1080 × 1920 | 1080 × 1920 |

FFmpeg 指令不得加入 `scale` filter，除非後續版本由使用者明確設定。

### FR-008 旋轉資訊處理

部分手機影片實際儲存尺寸可能為橫向，但 metadata 帶有旋轉角度。

軟體應預設套用 FFmpeg 自動旋轉功能，使輸出圖片方向與播放器看到的方向一致。

進階設定可提供：

* 自動套用旋轉
* 忽略旋轉 metadata

---

## 7.5 輸出格式

### FR-009 PNG 格式

預設輸出格式為 PNG。

特性：

* 無損壓縮
* 保留完整解析度
* 適合 AI、研究與影像分析
* 檔案較大

建議 FFmpeg 指令：

```bash
ffmpeg -hide_banner -y -i "input.mp4" -vf "fps=1" -vsync vfr "output/frame_%08d.png"
```

### FR-010 JPEG 格式

使用者可選擇 JPEG。

JPEG 品質可設定：

* 最高品質
* 高品質
* 標準品質
* 自訂 FFmpeg q:v 值

建議預設：

```bash
-q:v 2
```

指令範例：

```bash
ffmpeg -hide_banner -y -i "input.mp4" -vf "fps=1" -q:v 2 -vsync vfr "output/frame_%08d.jpg"
```

品質對照：

|  q:v | 說明        |
| ---: | --------- |
|    1 | 極高品質，檔案最大 |
|    2 | 高品質，建議預設  |
|  3–5 | 中高品質      |
| 6 以上 | 壓縮較明顯     |

### FR-011 WebP 格式

可列為第二階段功能。

WebP 可提供：

* 無損 WebP
* 有損 WebP

第一版不是必要功能。

---

## 7.6 時間範圍

### FR-012 全片擷取

預設擷取整部影片。

### FR-013 指定時間範圍

使用者可設定：

* 開始時間
* 結束時間

格式：

```text
HH:MM:SS.mmm
```

範例：

```text
00:01:30.000
00:03:45.500
```

FFmpeg 指令範例：

```bash
ffmpeg -hide_banner -y \
-ss 00:01:30.000 \
-to 00:03:45.500 \
-i "input.mp4" \
-vf "fps=2" \
-vsync vfr \
"output/frame_%08d.png"
```

系統應檢查：

* 開始時間不得小於 0
* 結束時間不得超過影片長度
* 結束時間必須晚於開始時間

---

# 8. FFmpeg 指令規格

## 8.1 基本指令模板

PNG：

```bash
ffmpeg -hide_banner -y \
-i "{input_path}" \
-vf "fps={frames_per_second}" \
-vsync vfr \
"{output_directory}/frame_%08d.png"
```

JPEG：

```bash
ffmpeg -hide_banner -y \
-i "{input_path}" \
-vf "fps={frames_per_second}" \
-q:v {jpeg_quality} \
-vsync vfr \
"{output_directory}/frame_%08d.jpg"
```

## 8.2 建議新版 FFmpeg 寫法

部分新版 FFmpeg 已不建議使用舊式 `-vsync` 參數，可改用：

```bash
-fps_mode vfr
```

新版指令：

```bash
ffmpeg -hide_banner -y \
-i "{input_path}" \
-vf "fps={frames_per_second}" \
-fps_mode vfr \
"{output_directory}/frame_%08d.png"
```

程式應根據內附 FFmpeg 版本固定採用一致語法，避免不同版本行為差異。

## 8.3 進度資訊

建議加入：

```bash
-progress pipe:1
```

完整範例：

```bash
ffmpeg -hide_banner -y \
-i "input.mp4" \
-vf "fps=2" \
-fps_mode vfr \
-progress pipe:1 \
"output/frame_%08d.png"
```

FFmpeg 可能輸出：

```text
frame=226
fps=18.4
out_time_ms=226000000
out_time=00:03:46.000000
speed=4.52x
progress=continue
```

完成時：

```text
progress=end
```

後端應解析：

* `frame`
* `fps`
* `out_time_ms`
* `out_time`
* `speed`
* `progress`

---

# 9. 輸出資料夾規格

## 9.1 根目錄

軟體預設於可執行檔或應用程式資料位置建立：

```text
/output
```

建議 Windows 安裝版不要直接寫入 `Program Files`，避免權限問題。

推薦輸出位置：

```text
{application_data_directory}/output
```

或由使用者第一次啟動時指定工作目錄。

可攜版則可使用：

```text
FrameExtractor/
├─ FrameExtractor.exe
├─ ffmpeg/
├─ output/
├─ logs/
└─ config/
```

## 9.2 每部影片的子資料夾

每部影片建立獨立資料夾：

```text
output/
└─ sample_20260801_203000/
   ├─ frame_00000001.png
   ├─ frame_00000002.png
   ├─ frame_00000003.png
   ├─ metadata.json
   └─ extraction-log.txt
```

資料夾命名格式：

```text
{影片檔名}_{YYYYMMDD}_{HHMMSS}
```

特殊字元應轉換為安全字元。

例如：

```text
測試 影片#01.mp4
```

轉為：

```text
測試_影片_01_20260801_203000
```

## 9.3 圖片命名

預設命名：

```text
frame_00000001.png
frame_00000002.png
frame_00000003.png
```

使用 8 位數流水號，以支援大量圖片並維持檔案排序。

可選擇時間戳命名：

```text
frame_00h00m01s000ms.png
frame_00h00m02s000ms.png
```

第一版以流水號為預設，時間戳記錄於 metadata。

---

# 10. Metadata 規格

每次處理完成後，應建立：

```text
metadata.json
```

內容範例：

```json
{
  "application": "Frame Extractor GUI",
  "application_version": "0.1.0",
  "created_at": "2026-08-01T20:30:00+08:00",
  "input": {
    "filename": "sample.mp4",
    "path": "D:\\Videos\\sample.mp4",
    "size_bytes": 1342177280,
    "duration_seconds": 332.4,
    "width": 3840,
    "height": 2160,
    "source_fps": 29.97,
    "video_codec": "h264"
  },
  "extraction": {
    "frames_per_second": 1.0,
    "start_time_seconds": 0,
    "end_time_seconds": 332.4,
    "output_format": "png",
    "preserve_original_resolution": true,
    "output_width": 3840,
    "output_height": 2160,
    "output_frame_count": 332
  },
  "output": {
    "directory": "output\\sample_20260801_203000",
    "filename_pattern": "frame_%08d.png"
  },
  "result": {
    "status": "completed",
    "elapsed_seconds": 73.2
  }
}
```

---

# 11. 預估輸出張數

## 11.1 計算公式

```text
預估圖片數量 = 擷取時間長度 × 每秒擷取張數
```

程式建議使用向下取整或依 FFmpeg 實際結果校正。

範例：

```text
影片長度：120 秒
每秒擷取：2 張
預估輸出：240 張
```

若設定範圍為 30 秒至 90 秒：

```text
擷取時間長度：60 秒
每秒擷取：5 張
預估輸出：300 張
```

GUI 應標示為「預估」，最終數量以 FFmpeg 實際輸出為準。

---

# 12. 磁碟空間預估

## 12.1 預估機制

系統可抽取或模擬一張代表性畫面，估算平均圖片大小。

第一版也可使用簡化估算：

PNG：

```text
預估單張大小 = 寬度 × 高度 × 3 × 壓縮係數
```

JPEG：

依解析度與品質提供粗略估算。

GUI 應顯示：

```text
預估輸出張數：1,200 張
預估磁碟需求：約 8.4 GB
目前可用空間：125.6 GB
```

若剩餘空間不足，應在執行前阻止操作並顯示警告。

---

# 13. 執行控制

## 13.1 開始

按下「開始擷取」後：

1. 鎖定主要參數。
2. 驗證輸出資料夾。
3. 檢查磁碟剩餘空間。
4. 建立執行工作。
5. 啟動 FFmpeg。
6. 顯示即時進度。

## 13.2 暫停

由於 FFmpeg 對跨平台安全暫停的控制較複雜，第一版可採以下兩種方案之一。

方案 A：

* 不提供暫停
* 僅提供取消
* UI 不顯示暫停按鈕

方案 B：

* Windows 使用 process suspend/resume
* 暫停後保留目前輸出
* 恢復後繼續 process

建議第一版採方案 A，以降低程序損壞與相容性問題。

## 13.3 取消

使用者按下取消後：

1. 顯示確認視窗。
2. 向 FFmpeg 傳送正常終止訊號。
3. 若無法正常終止，再強制結束 process。
4. 已產生的圖片預設保留。
5. metadata 狀態記錄為 `cancelled`。

確認訊息：

> 是否取消目前工作？已輸出的圖片將保留。

## 13.4 軟體關閉

若仍有工作執行中，使用者關閉視窗時應顯示：

> 目前仍有影片正在處理。關閉軟體將終止 FFmpeg 工作，是否繼續？

不得直接讓 FFmpeg 成為孤立 process。

---

# 14. 多影片佇列

## 14.1 佇列表格

| 狀態  | 影片名稱        |       解析度 |    長度 | FPS 設定 |   進度 |
| --- | ----------- | --------: | ----: | -----: | ---: |
| 已完成 | video01.mp4 | 1920×1080 | 02:30 |      1 | 100% |
| 處理中 | video02.mov | 3840×2160 | 08:15 |      2 |  46% |
| 等待中 | video03.mkv |  1280×720 | 12:05 |    0.5 |   0% |

## 14.2 佇列操作

使用者可：

* 新增影片
* 移除等待中的影片
* 上移
* 下移
* 清除已完成項目
* 取消目前工作
* 重試失敗項目
* 對全部影片使用相同設定
* 對個別影片設定不同參數

---

# 15. 錯誤處理

## 15.1 FFmpeg 不存在

訊息：

> 找不到 FFmpeg。請重新安裝軟體，或在設定頁指定 FFmpeg 執行檔位置。

## 15.2 FFprobe 不存在

訊息：

> 找不到 FFprobe，因此無法讀取影片資訊。

## 15.3 無法讀取影片

可能原因：

* 檔案損壞
* 格式不支援
* 路徑權限不足
* 檔案正在被其他程式鎖定
* 影片串流資訊不完整

訊息：

> 無法讀取此影片。請確認檔案未損壞，並查看錯誤紀錄。

## 15.4 磁碟空間不足

訊息：

> 目前磁碟空間不足。預估需要 8.4 GB，但輸出磁碟僅剩 3.1 GB。

## 15.5 輸出資料夾無寫入權限

訊息：

> 無法寫入輸出資料夾。請選擇其他位置或確認資料夾權限。

## 15.6 檔名衝突

預設使用不同時間戳資料夾，避免覆蓋。

若仍有同名資料夾，依序增加：

```text
sample_20260801_203000
sample_20260801_203000_02
sample_20260801_203000_03
```

## 15.7 FFmpeg 非正常結束

應記錄：

* Exit code
* stderr
* 執行指令
* 輸入檔案
* 已輸出張數
* 發生時間

GUI 顯示簡化錯誤，完整資訊寫入 Log。

---

# 16. Log 規格

## 16.1 Log 資料夾

```text
logs/
├─ app-2026-08-01.log
└─ error/
   └─ ffmpeg-error-20260801-203522.log
```

## 16.2 一般 Log

應記錄：

* 軟體啟動
* 軟體版本
* Windows 版本
* FFmpeg 版本
* FFprobe 版本
* 選擇的影片
* 擷取設定
* 輸出路徑
* 工作開始
* 工作完成
* 工作取消
* 使用時間

## 16.3 錯誤 Log

內容範例：

```text
Timestamp: 2026-08-01T20:35:22+08:00
Application Version: 0.1.0
FFmpeg Version: 8.x
Input File: D:\Videos\sample.mp4
Output Directory: D:\FrameExtractor\output\sample_20260801_203000

Command:
ffmpeg -hide_banner -y -i "D:\Videos\sample.mp4" -vf "fps=2" ...

Exit Code:
1

STDERR:
[完整 FFmpeg 錯誤訊息]
```

---

# 17. FFmpeg 部署方式

## 17.1 內建 Sidecar

建議將固定版本 FFmpeg 與 FFprobe 隨軟體一起提供：

```text
resources/
└─ ffmpeg/
   ├─ ffmpeg.exe
   ├─ ffprobe.exe
   └─ LICENSE.txt
```

優點：

* 使用者不需要安裝 FFmpeg
* 避免 PATH 設定問題
* 可固定測試版本
* 不同電腦執行結果較一致

## 17.2 外部 FFmpeg

設定頁可提供：

```text
FFmpeg 路徑：
C:\Tools\ffmpeg\bin\ffmpeg.exe

FFprobe 路徑：
C:\Tools\ffmpeg\bin\ffprobe.exe
```

優先順序：

1. 使用者指定路徑
2. 軟體內建 sidecar
3. Windows PATH
4. 顯示錯誤

## 17.3 授權資訊

應於「關於」頁面及安裝目錄內保留：

* FFmpeg 版本
* FFmpeg 官方授權資訊
* 使用的 build 來源
* LGPL 或 GPL 授權聲明
* 對應 license 文件

實際軟體授權策略應依使用的 FFmpeg build 與編譯選項確認。

---

# 18. 設定頁

設定項目包括：

## 18.1 一般設定

* 預設輸出格式
* 預設每秒擷取張數
* 預設輸出資料夾
* 完成後自動開啟資料夾
* 啟動時檢查 FFmpeg
* 記住上次設定
* 介面語言

## 18.2 FFmpeg 設定

* FFmpeg 路徑
* FFprobe 路徑
* 顯示 FFmpeg 版本
* 測試 FFmpeg
* 還原內建版本

## 18.3 輸出設定

* PNG
* JPEG
* JPEG 品質
* 檔名格式
* 資料夾命名格式
* 是否產生 metadata
* 是否產生 extraction log

## 18.4 效能設定

* 同時執行工作數量
* FFmpeg thread 數量
* Process priority
* 是否啟用硬體解碼

第一版建議：

```text
同時工作數量：1
FFmpeg thread：自動
硬體解碼：關閉
```

原因是擷取靜態圖片時，硬體解碼在不同 GPU 與影片格式上的穩定性可能不同。

---

# 19. 效能與資源需求

## 19.1 最低系統需求

* Windows 10 64-bit
* 雙核心 CPU
* 4 GB RAM
* 500 MB 軟體安裝空間
* 足夠的圖片輸出空間

## 19.2 建議系統需求

* Windows 11 64-bit
* 4 核心以上 CPU
* 8 GB RAM 以上
* SSD
* 10 GB 以上可用空間
* 4K 影片建議 16 GB RAM

## 19.3 CPU 使用

FFmpeg 解碼與 PNG 編碼可能造成高 CPU 使用率。

可在設定中提供：

* 自動
* 低負載
* 平衡
* 高效能

第一版可透過 FFmpeg `-threads` 或 process priority 控制。

---

# 20. 安全性要求

本軟體預設完全離線。

不得：

* 自動上傳影片
* 自動上傳擷取圖片
* 將使用者路徑傳送至外部伺服器
* 執行來源不明的外部指令
* 直接拼接未經處理的使用者字串至 shell command

後端應使用 process API 傳入 argument array，而不是建立未轉義的完整 shell 字串。

例如應使用：

```rust
Command::new(ffmpeg_path)
    .arg("-hide_banner")
    .arg("-y")
    .arg("-i")
    .arg(input_path)
```

不應使用：

```rust
Command::new("cmd")
    .arg("/C")
    .arg(format!("ffmpeg -i {}", input_path))
```

以避免：

* 路徑空白問題
* 特殊字元問題
* Command injection
* 引號錯誤

---

# 21. 非功能性需求

## NFR-001 穩定性

* 單一影片處理失敗不得造成整個軟體崩潰。
* FFmpeg process 與 GUI process 應分離管理。
* GUI 關閉時必須清理子程序。

## NFR-002 可用性

* 使用者在三個主要步驟內即可開始處理：

  1. 選擇影片
  2. 設定每秒張數
  3. 開始擷取

## NFR-003 準確性

* 不得自行縮放解析度。
* 擷取張數應與 FFmpeg 輸出結果一致。
* GUI 最終結果必須依實際檔案數重新統計。

## NFR-004 可追蹤性

* 每次執行必須有 Log。
* FFmpeg 失敗時必須保留 stderr。
* metadata 應保留來源檔案與設定資訊。

## NFR-005 相容性

檔案路徑應支援：

* 英文
* 繁體中文
* 簡體中文
* 日文
* 空白
* 括號
* 長檔名

## NFR-006 UI 回應性

FFmpeg 執行期間不得阻塞 GUI thread。

使用者應能：

* 移動視窗
* 查看進度
* 查看佇列
* 取消工作
* 開啟 Log

---

# 22. 建議資料結構

## 22.1 VideoInfo

```typescript
interface VideoInfo {
  id: string;
  inputPath: string;
  filename: string;
  fileSizeBytes: number;
  durationSeconds: number;
  width: number;
  height: number;
  sourceFps: number;
  codecName: string;
  formatName: string;
  rotationDegrees: number;
}
```

## 22.2 ExtractionSettings

```typescript
interface ExtractionSettings {
  framesPerSecond: number;
  outputFormat: "png" | "jpeg";
  jpegQuality: number;
  preserveOriginalResolution: boolean;
  autoRotate: boolean;
  startTimeSeconds: number;
  endTimeSeconds: number | null;
  outputDirectory: string;
  createMetadata: boolean;
  openFolderAfterCompletion: boolean;
}
```

## 22.3 ExtractionJob

```typescript
interface ExtractionJob {
  id: string;
  video: VideoInfo;
  settings: ExtractionSettings;
  status:
    | "pending"
    | "analyzing"
    | "running"
    | "completed"
    | "cancelled"
    | "failed";
  progressPercent: number;
  currentOutputFrame: number;
  estimatedOutputFrames: number;
  ffmpegProcessId?: number;
  errorMessage?: string;
}
```

---

# 23. 驗收標準

## AC-001 基本擷取

給定一部 10 秒、1920×1080、30 fps 的 MP4：

* 設定每秒 1 張
* 選擇 PNG
* 執行完成後應產生約 10 張圖片
* 每張圖片解析度應為 1920×1080

## AC-002 高頻擷取

給定一部 10 秒、30 fps 影片：

* 設定每秒 10 張
* 應產生約 100 張圖片
* 圖片順序正確
* 不應出現檔名覆蓋

## AC-003 低頻擷取

給定一部 100 秒影片：

* 設定每秒 0.1 張
* 應約每 10 秒擷取一張
* 最終圖片數量約為 10 張

## AC-004 4K 影片

給定 3840×2160 影片：

* 輸出 PNG 必須維持 3840×2160
* 不得縮小為 1920×1080

## AC-005 直式手機影片

給定直式手機影片：

* GUI 顯示方向正確
* 擷取圖片方向應與一般播放器一致
* 解析度應符合套用旋轉後的顯示方向

## AC-006 中文路徑

輸入路徑：

```text
D:\測試影片\消防實驗 01.mp4
```

輸出路徑：

```text
D:\擷取結果\
```

軟體應正常處理，不得因中文字元或空白失敗。

## AC-007 取消工作

處理進度達 30% 時取消：

* FFmpeg process 應停止
* GUI 狀態變更為已取消
* 已輸出圖片保留
* metadata 記錄 `cancelled`

## AC-008 異常影片

輸入損壞影片：

* 軟體不得崩潰
* GUI 應顯示錯誤
* 應建立錯誤 Log
* 佇列中的下一個影片仍可繼續執行

## AC-009 磁碟空間不足

當預估空間大於磁碟剩餘空間：

* 禁止開始
* 顯示所需與可用空間
* 允許使用者變更輸出位置

---

# 24. 第一版開發優先級

## P0：必要功能

* Windows GUI
* 單一影片選擇
* 拖曳影片
* FFprobe 影片分析
* 每秒擷取張數設定
* PNG 輸出
* JPEG 輸出
* 保留原始解析度
* 自動建立 `output` 資料夾
* 執行進度
* 取消功能
* 開啟輸出資料夾
* 錯誤 Log
* 內建 FFmpeg 與 FFprobe

## P1：建議功能

* 多影片佇列
* 指定開始與結束時間
* 預估輸出張數
* 預估磁碟空間
* metadata.json
* 儲存上次設定
* 自訂輸出位置
* 自訂 JPEG 品質

## P2：後續功能

* 畫面預覽
* 影片時間軸
* 依場景變化擷取
* 依關鍵幀擷取
* 每隔 N 秒擷取
* 每隔 N 幀擷取
* WebP 輸出
* 硬體解碼
* GPU 加速
* 浮水印
* 圖片裁切
* 圖片縮放
* AI 模糊畫面排除
* 相似圖片自動去除
* 黑畫面自動排除
* 影片批次資料集匯出

---

# 25. 建議專案結構

```text
frame-extractor-gui/
├─ README.md
├─ package.json
├─ src/
│  ├─ components/
│  │  ├─ DropZone.vue
│  │  ├─ VideoInfoPanel.vue
│  │  ├─ ExtractionSettings.vue
│  │  ├─ JobQueue.vue
│  │  └─ ProgressPanel.vue
│  ├─ pages/
│  │  ├─ HomePage.vue
│  │  └─ SettingsPage.vue
│  ├─ stores/
│  │  ├─ jobStore.ts
│  │  └─ settingsStore.ts
│  └─ types/
│     └─ extraction.ts
├─ src-tauri/
│  ├─ Cargo.toml
│  ├─ tauri.conf.json
│  ├─ src/
│  │  ├─ main.rs
│  │  ├─ commands/
│  │  │  ├─ ffprobe.rs
│  │  │  ├─ extraction.rs
│  │  │  ├─ filesystem.rs
│  │  │  └─ process.rs
│  │  ├─ models/
│  │  ├─ services/
│  │  │  ├─ ffmpeg_service.rs
│  │  │  ├─ ffprobe_service.rs
│  │  │  ├─ log_service.rs
│  │  │  └─ metadata_service.rs
│  │  └─ utils/
│  └─ resources/
│     └─ ffmpeg/
│        ├─ ffmpeg.exe
│        ├─ ffprobe.exe
│        └─ LICENSE.txt
├─ output/
├─ logs/
├─ config/
│  └─ settings.json
├─ docs/
│  ├─ software-spec-v0.1.md
│  ├─ ffmpeg-command-reference.md
│  └─ test-plan-v0.1.md
└─ tests/
```

---

# 26. 開發階段規劃

## Phase 1：FFmpeg 核心驗證

* 確認 FFmpeg 指令
* 確認 PNG 與 JPEG 輸出
* 確認 0.1、0.5、1、2、10 fps
* 確認中文路徑
* 確認手機旋轉影片
* 確認 4K 影片

## Phase 2：後端整合

* 建立 FFprobe parser
* 建立 FFmpeg process manager
* 建立 progress parser
* 建立取消與 process cleanup
* 建立 Log

## Phase 3：GUI

* 拖曳區
* 影片資訊
* 擷取設定
* 進度顯示
* 輸出資料夾操作
* 錯誤訊息

## Phase 4：多影片佇列

* Job queue
* 逐一執行
* 重試
* 移除
* 狀態儲存

## Phase 5：測試與封裝

* Windows 10 測試
* Windows 11 測試
* 中文路徑測試
* 1080p／4K／直式影片測試
* MSI 或 NSIS 安裝
* Portable EXE
* FFmpeg license 文件確認

---

# 27. 開發注意事項

1. 「最高解析度」應解釋為保留來源影片解析度，而不是進行 AI 放大。
2. 預設使用 PNG，確保影像資料無損。
3. 高解析度 PNG 可能快速占用大量磁碟空間，因此必須顯示預估空間。
4. FFmpeg 的 stderr 並不一定代表錯誤，因為一般進度資訊也可能輸出至 stderr。
5. 判斷成功或失敗應以：

   * process exit code
   * `progress=end`
   * 實際輸出檔案
     為綜合依據。
6. 不應以 shell 拼接方式執行 FFmpeg。
7. GUI 不得被 FFmpeg process 阻塞。
8. 軟體結束時必須清理所有子程序。
9. 輸出完成後應重新掃描資料夾，取得實際圖片數量。
10. FFmpeg 與 FFprobe 應使用相同版本與 build 來源。

---

# 28. 第一版完成定義

第一版可被視為完成，需同時符合：

* 可在 Windows 10／11 啟動。
* 不需使用者額外安裝 FFmpeg。
* 可匯入主流影片格式。
* 可設定每秒擷取張數。
* 可輸出 PNG 或高品質 JPEG。
* 圖片維持來源影片解析度。
* 圖片自動儲存至 `output` 子資料夾。
* GUI 可顯示進度。
* 使用者可取消工作。
* 完成後可直接開啟輸出資料夾。
* 發生錯誤時軟體不崩潰。
* 所有執行均有可追蹤 Log。
* 可正確處理中文、空白及特殊字元路徑。
