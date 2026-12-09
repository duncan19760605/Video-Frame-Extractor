use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use crate::utils::app_dirs::{config_root, ensure_dir};

/// 應用程式層級設定（規格 §17.2：使用者指定 FFmpeg/FFprobe 路徑）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub ffmpeg_path: Option<String>,
    #[serde(default)]
    pub ffprobe_path: Option<String>,
}

fn config_path() -> PathBuf {
    config_root().join("settings.json")
}

/// 載入應用程式設定；檔案不存時回傳預設值
pub fn load() -> AppConfig {
    let p = config_path();
    match std::fs::read_to_string(&p) {
        Ok(s) => serde_json::from_str(&s).unwrap_or_default(),
        Err(_) => AppConfig::default(),
    }
}

/// 寫入應用程式設定
pub fn save(cfg: &AppConfig) -> std::io::Result<()> {
    ensure_dir(&config_root())?;
    let json = serde_json::to_string_pretty(cfg)?;
    std::fs::write(config_path(), json)
}

/// 取得自訂路徑；不存在或為空字串則回傳 None
pub fn custom_path(cfg: &AppConfig, exe: &str) -> Option<PathBuf> {
    let raw = if exe == crate::commands::system::FFMPEG_EXE {
        cfg.ffmpeg_path.as_deref()?
    } else {
        cfg.ffprobe_path.as_deref()?
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let p = PathBuf::from(trimmed);
    p.exists().then_some(p)
}