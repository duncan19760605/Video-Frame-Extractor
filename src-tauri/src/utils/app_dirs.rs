use std::path::{Path, PathBuf};

/// 應用程式工作根目錄（規格 §9.1）。
/// - 可攜式（exe 在任意資料夾）：使用 exe 同目錄
/// - 安裝版（exe 在 Program Files 等系統目錄）：改用 `%APPDATA%\Video Frame Extractor`，避免寫入權限問題
/// - 開發（exe 在 target/debug）：使用專案根
pub fn app_base_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(p) = exe.parent() {
            // 開發：target/debug 或 target/release -> 專案根
            // （漏掉 release 的話，`cargo run --release` 會把 output/ 寫進 target/release 底下）
            let in_target = matches!(
                p.file_name().and_then(|n| n.to_str()),
                Some("debug") | Some("release")
            ) && p
                .parent()
                .map_or(false, |pp| pp.file_name().and_then(|n| n.to_str()) == Some("target"));
            if in_target {
                if let Some(root) = p.parent().and_then(|pp| pp.parent()) {
                    return root.to_path_buf();
                }
            }
            // 安裝版：偵測系統目錄
            let lower = p.to_string_lossy().to_lowercase();
            if lower.contains(r"\program files\") || lower.contains(r"\program files (x86)\") {
                if let Ok(appdata) = std::env::var("APPDATA") {
                    return PathBuf::from(appdata).join("Video Frame Extractor");
                }
            }
            // 可攜式
            return p.to_path_buf();
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn output_root() -> PathBuf { app_base_dir().join("output") }
pub fn logs_root() -> PathBuf { app_base_dir().join("logs") }
pub fn error_logs_root() -> PathBuf { logs_root().join("error") }
pub fn config_root() -> PathBuf { app_base_dir().join("config") }

/// 確保目標目錄及其父目錄存在
pub fn ensure_dir(p: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(p)
}