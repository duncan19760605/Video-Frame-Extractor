use std::fs::{create_dir_all, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use chrono::Local;
use crate::utils::app_dirs::{logs_root, error_logs_root};

/// 寫入一筆一般 Log（JSON Lines 格式，規格 §16.2）
pub fn app_log(message: &str) {
    let dir = logs_root();
    let _ = create_dir_all(&dir);
    let date = Local::now().format("%Y-%m-%d").to_string();
    let path: PathBuf = dir.join(format!("app-{date}.log"));
    let line = serde_json::json!({
        "ts": Local::now().to_rfc3339(),
        "msg": message,
    })
    .to_string();
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{line}");
    }
}

/// 寫入 FFmpeg 錯誤 Log（規格 §16.3）
pub fn ffmpeg_error_log(input: &str, output_dir: &str, command: &str, exit_code: Option<i32>, stderr: &str) -> PathBuf {
    let dir = error_logs_root();
    let _ = create_dir_all(&dir);
    let stamp = Local::now().format("%Y%m%d-%H%M%S").to_string();
    let path = dir.join(format!("ffmpeg-error-{stamp}.log"));
    if let Ok(mut f) = OpenOptions::new().create(true).truncate(true).write(true).open(&path) {
        let _ = writeln!(f, "Timestamp: {}", Local::now().to_rfc3339());
        let _ = writeln!(f, "Application Version: {}", env!("CARGO_PKG_VERSION"));
        let _ = writeln!(f, "Input File: {input}");
        let _ = writeln!(f, "Output Directory: {output_dir}");
        let _ = writeln!(f, "\nCommand:\n{command}");
        let _ = writeln!(f, "\nExit Code:\n{}", exit_code.map(|c| c.to_string()).unwrap_or_else(|| "N/A".into()));
        let _ = writeln!(f, "\nSTDERR:\n{stderr}");
    }
    path
}