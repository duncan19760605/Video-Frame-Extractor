# FFmpeg Frame Extractor — Option 4 UI Pack

本資源包提供方案 4「科技風格」Windows UI 與 App icon，可交由 AI coding agent 整合。

## 技術目標
- Windows App SDK / WinUI 3
- XAML 介面（XML 語法）
- 深色科技風：#050E18
- 青藍主色：#00D9FF
- 支援繁體中文

## 檔案
- `src/MainWindow.xaml`：主畫面
- `src/ThemeResources.xaml`：顏色與共用樣式
- `src/SettingsDialog.xaml`：設定對話框
- `src/QueuePanel.xaml`：多影片佇列元件
- `src/Package.appxmanifest`：Windows 套件資訊
- `docs/ui-spec.xml`：與框架無關的 UI 行為規格
- `assets/icons/frame-extractor.ico`：Windows 多尺寸 icon
- `assets/icons/png/`：16–512 px PNG
- `assets/icons/frame-extractor.svg`：可編輯向量原稿

## 整合提醒
1. 將 PNG 複製至 WinUI 專案的 `Assets` 資料夾並依 manifest 名稱配置。
2. `.ico` 用於 EXE、安裝程式與捷徑。
3. XAML 中事件處理、ViewModel 與 FFmpeg process 尚需由 coding agent 實作。
4. FFmpeg 指令需透過 Process API argument list 執行，不要直接拼接 shell 字串。
