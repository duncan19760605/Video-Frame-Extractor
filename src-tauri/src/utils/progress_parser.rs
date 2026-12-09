use serde::Serialize;

/// FFmpeg `-progress pipe:1` 輸出的單一鍵值（規格 §8.3）
#[derive(Debug, Default, Serialize, Clone)]
pub struct ProgressSample {
    pub frame: u64,
    pub fps: f64,
    pub out_time_ms: i64,
    pub out_time: String,
    pub speed: f64,
    pub bitrate: f64,
    pub total_size: u64,
    pub progress: String,
}

impl ProgressSample {
    pub fn is_end(&self) -> bool {
        self.progress == "end"
    }
    pub fn out_time_seconds(&self) -> f64 {
        (self.out_time_ms as f64) / 1_000_000.0
    }
}

/// 解析一行 `key=value` 並更新 sample
pub fn apply_line(sample: &mut ProgressSample, line: &str) {
    let Some((key, value)) = line.split_once('=') else { return };
    let key = key.trim();
    let value = value.trim();
    match key {
        "frame" => sample.frame = value.parse().unwrap_or(0),
        "fps" => sample.fps = value.parse().unwrap_or(0.0),
        "out_time_ms" => sample.out_time_ms = value.parse().unwrap_or(0),
        "out_time_us" => sample.out_time_ms = value.parse().unwrap_or(0),
        "out_time" => sample.out_time = value.to_string(),
        "speed" => sample.speed = value.trim_end_matches('x').parse().unwrap_or(0.0),
        "bitrate" => sample.bitrate = value.trim_end_matches("kbits/s").trim().parse().unwrap_or(0.0),
        "total_size" => sample.total_size = value.parse().unwrap_or(0),
        "progress" => sample.progress = value.to_string(),
        _ => {}
    }
}