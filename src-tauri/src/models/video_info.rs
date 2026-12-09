use serde::{Deserialize, Serialize};

/// FFprobe 解析出的影片資訊（規格 §22.1 / FR-004）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoInfo {
    pub id: String,
    pub input_path: String,
    pub filename: String,
    pub file_size_bytes: u64,
    pub duration_seconds: f64,
    pub width: u32,
    pub height: u32,
    pub source_fps: f64,
    pub codec_name: String,
    pub format_name: String,
    pub rotation_degrees: f64,
    pub has_hdr: bool,
}

impl VideoInfo {
    pub fn resolution_string(&self) -> String {
        format!("{} × {}", self.width, self.height)
    }
}