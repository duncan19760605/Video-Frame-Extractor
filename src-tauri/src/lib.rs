// 多階段開發中：尚未由命令引用的公開 API 暫時容許死碼，待後續 Phase 接線後移除。
#![allow(dead_code)]

mod commands;
mod models;
mod services;
mod state;
mod utils;

#[cfg(test)]
mod tests;

use commands::extraction::{cancel_extraction, start_extraction};
use commands::ffprobe::analyze_video;
use commands::preview::{extract_preview_frame, extract_timeline_thumbs};
use commands::system::{
    app_version, check_tooling, get_app_config, reset_app_config, set_app_config,
};
use state::JobManager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .try_init()
        .ok();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .manage(JobManager::new())
        .invoke_handler(tauri::generate_handler![
            app_version,
            check_tooling,
            analyze_video,
            start_extraction,
            cancel_extraction,
            get_app_config,
            set_app_config,
            reset_app_config,
            extract_preview_frame,
            extract_timeline_thumbs,
        ])
        .setup(|_app| {
            #[cfg(debug_assertions)]
            {
                use tauri::Manager;
                if let Some(win) = _app.get_webview_window("main") {
                    win.open_devtools();
                }
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while running Frame Extractor")
        .run(|app_handle, event| {
            // 離開前廣播取消，確保執行中的 ffmpeg 子行程一併結束（不阻止離開）
            if matches!(
                event,
                tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit
            ) {
                use tauri::Manager;
                let n = app_handle.state::<JobManager>().cancel_all();
                if n > 0 {
                    services::log_service::app_log(&format!("程式關閉：已取消 {n} 項執行中工作"));
                }
            }
        });
}