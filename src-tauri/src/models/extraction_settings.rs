use serde::{Deserialize, Serialize};

use super::VideoInfo;
use crate::utils::fps::estimate_frame_count;

/// 輸出圖片格式（規格 FR-009 / FR-010 / FR-011）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    Png,
    Jpeg,
    Webp,
}

impl Default for OutputFormat {
    fn default() -> Self {
        Self::Png
    }
}

impl OutputFormat {
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Webp => "webp",
        }
    }
}

/// JNIStyle 擷取模式（規格 §24 P2：固定 fps / 每隔 N 秒 / 每隔 N 幀 / 關鍵幀 / 場景變化）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExtractionMode {
    /// 每秒固定張數（FR-005）
    Fps,
    /// 每隔 N 秒一張（P2）
    EveryNSeconds,
    /// 每隔 N 幀一張（P2）
    EveryNFrames,
    /// 僅關鍵幀（P2）
    Keyframes,
    /// 場景變化點（P2）
    SceneChange,
}

impl Default for ExtractionMode {
    fn default() -> Self {
        Self::Fps
    }
}

/// 擷取設定（規格 §22.2）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionSettings {
    pub frames_per_second: f64,
    pub mode: ExtractionMode,
    pub mode_n: u64,
    pub scene_threshold: f64,
    pub output_format: OutputFormat,
    pub jpeg_quality: u32,
    pub webp_lossless: bool,
    pub preserve_original_resolution: bool,
    pub auto_rotate: bool,
    pub start_time_seconds: f64,
    pub end_time_seconds: Option<f64>,
    pub output_directory: String,
    pub create_subfolder: bool,
    pub create_metadata: bool,
    pub open_folder_after_completion: bool,
    /// 進階影像前處理（P2）
    pub exclude_blurry: bool,
    pub blurry_threshold: f64,
    pub exclude_duplicate: bool,
    pub duplicate_threshold: u32,
    pub exclude_black: bool,
    pub black_threshold: u32,
    /// 效能設定（§18.4）
    pub threads: i32,
    pub use_hardware_decode: bool,
}

impl Default for ExtractionSettings {
    fn default() -> Self {
        Self {
            frames_per_second: 1.0,
            mode: ExtractionMode::Fps,
            mode_n: 1,
            scene_threshold: 0.3,
            output_format: OutputFormat::Png,
            jpeg_quality: 2,
            webp_lossless: true,
            preserve_original_resolution: true,
            auto_rotate: true,
            start_time_seconds: 0.0,
            end_time_seconds: None,
            output_directory: String::new(),
            create_subfolder: true,
            create_metadata: true,
            open_folder_after_completion: true,
            exclude_blurry: false,
            blurry_threshold: 100.0,
            exclude_duplicate: false,
            duplicate_threshold: 5,
            exclude_black: false,
            black_threshold: 8,
            threads: 0,
            use_hardware_decode: false,
        }
    }
}
impl ExtractionSettings {
    /// 實際要處理的時間長度（秒）：套用 start/end 後的區間。
    pub fn span_seconds(&self, video: &VideoInfo) -> f64 {
        let end = self.end_time_seconds.unwrap_or(video.duration_seconds);
        (end - self.start_time_seconds).max(0.0)
    }

    /// 各模式實際的「每秒輸出張數」。
    /// Keyframes / SceneChange 無法由設定推算，採用保守經驗值
    /// （典型 GOP 約 2 秒一個關鍵幀；場景變化平均約 5 秒一次）。
    pub fn effective_fps(&self, video: &VideoInfo) -> f64 {
        match self.mode {
            ExtractionMode::Fps => self.frames_per_second.max(0.0),
            ExtractionMode::EveryNSeconds => 1.0 / (self.mode_n.max(1) as f64),
            ExtractionMode::EveryNFrames => {
                (video.source_fps / self.mode_n.max(1) as f64).max(0.0)
            }
            ExtractionMode::Keyframes => 0.5,
            ExtractionMode::SceneChange => 0.2,
        }
    }

    /// 預估輸出張數（規格 §11.1）。所有模式共用，避免前後端與磁碟檢查各算一套。
    pub fn estimated_frame_count(&self, video: &VideoInfo) -> u64 {
        estimate_frame_count(self.span_seconds(video), self.effective_fps(video))
    }

    /// 預估值是否足以據此阻擋執行。Keyframes / SceneChange 只是粗估，
    /// 不應用來擋下使用者的工作（規格 §12.1 僅要求事前提示）。
    pub fn estimate_is_reliable(&self) -> bool {
        !matches!(
            self.mode,
            ExtractionMode::Keyframes | ExtractionMode::SceneChange
        )
    }

    /// 實際輸出圖片尺寸：套用旋轉與（非最高解析度時的）1920×1080 內嵌縮放。
    pub fn output_dimensions(&self, video: &VideoInfo) -> (u32, u32) {
        if !self.preserve_original_resolution {
            return (1920, 1080);
        }
        let rot = (video.rotation_degrees.round() as i64).rem_euclid(360);
        let swap = self.auto_rotate && (rot == 90 || rot == 270);
        if swap {
            (video.height, video.width)
        } else {
            (video.width, video.height)
        }
    }
}
