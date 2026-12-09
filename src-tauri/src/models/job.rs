use serde::{Deserialize, Serialize};

/// 佇列工作狀態（規格 FR-003 / §22.3）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Pending,
    Analyzing,
    Running,
    Completed,
    Cancelled,
    Failed,
}

impl Default for JobStatus {
    fn default() -> Self {
        Self::Pending
    }
}

/// 擷取工作（規格 §22.3）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionJob {
    pub id: String,
    pub video_filename: String,
    pub status: JobStatus,
    pub progress_percent: f64,
    pub current_output_frame: u64,
    pub estimated_output_frames: u64,
    pub elapsed_seconds: f64,
    pub error_message: Option<String>,
}