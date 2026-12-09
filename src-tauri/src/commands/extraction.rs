use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::watch;
use crate::models::{ExtractionSettings, VideoInfo};
use crate::services::ffmpeg_service;
use crate::state::JobManager;

/// 開始擷取（規格 §13.1）。前端 invoke("start_extraction", { jobId, video, settings })
#[tauri::command]
pub async fn start_extraction(
    app: AppHandle,
    state: State<'_, JobManager>,
    job_id: String,
    video: VideoInfo,
    settings: ExtractionSettings,
) -> Result<(), String> {
    if state.has(&job_id) {
        return Err("該工作已在執行".into());
    }
    // 規格 §18.4 預設同時 1 工作：此處交由前端控制逐一啟動；此命令僅啟動單一工作。
    let (tx, rx) = watch::channel(false);
    state.insert(job_id.clone(), tx);

    let app2 = app.clone();
    let id = job_id.clone();
    tokio::spawn(async move {
        let result = ffmpeg_service::run(&app2, id.clone(), video, settings, rx).await;
        let _ = app2.emit(
            "job-finished",
            serde_json::json!({
                "job_id": id,
                "status": result.status,
                "output_directory": result.output_directory,
                "actual_frame_count": result.actual_frame_count,
                "error_message": result.error_message,
                "elapsed_seconds": result.elapsed_seconds,
            }),
        );
        // 工作結束後從管理器移除（NFR-001：清理）
        app2.state::<JobManager>().remove(&id);
        // 符合設定：完成後自動開啟輸出資料夾（規格 §6 / FR）
        // 由前端依 settings.open_folder_after_completion 處理，此處不重複。
    });

    Ok(())
}

/// 取消擷取（規格 §13.3）。前端 invoke("cancel_extraction", { jobId })
#[tauri::command]
pub async fn cancel_extraction(state: State<'_, JobManager>, job_id: String) -> Result<(), String> {
    match state.remove(&job_id) {
        Some(tx) => {
            let _ = tx.send(true);
            Ok(())
        }
        None => Err("找不到執行中的工作".into()),
    }
}