use tauri::AppHandle;
use crate::models::VideoInfo;
use crate::services::ffprobe_service;

/// FFprobe 分析影片（規格 FR-004）。前端 invoke("analyze_video", { path })
#[tauri::command]
pub async fn analyze_video(app: AppHandle, path: String) -> Result<VideoInfo, String> {
    ffprobe_service::analyze(&app, &path).await
}