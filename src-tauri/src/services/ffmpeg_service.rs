use std::path::{Path, PathBuf};
use std::time::Instant;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::watch;
use tauri::{AppHandle, Emitter};
use crate::commands::system::{resolve_tool, FFMPEG_EXE};
use crate::models::{ExtractionMode, ExtractionSettings, OutputFormat, VideoInfo};
use crate::services::{disk_space, log_service, metadata_service, preprocess_service};
use crate::utils::app_dirs::output_root;
use crate::utils::fps::seconds_to_timecode;
use crate::utils::path_sanitizer::{build_subfolder_name, local_timestamp_now, resolve_unique_dir, sanitize_filename};
use crate::utils::progress_parser::{apply_line, ProgressSample};

pub struct RunResult {
    pub status: String,
    pub actual_frame_count: u64,
    pub output_directory: String,
    pub error_message: Option<String>,
    pub elapsed_seconds: f64,
}

/// 組裝 `-vf` 濾鏡鏈（依模式），保留原始解析度（規格 §7.4）
fn build_vf(settings: &ExtractionSettings) -> Option<String> {
    let base = match settings.mode {
        ExtractionMode::Fps => Some(format!("fps={}", settings.frames_per_second)),
        ExtractionMode::EveryNSeconds => {
            let f = 1.0 / (settings.mode_n.max(1) as f64);
            Some(format!("fps={f}"))
        }
        ExtractionMode::EveryNFrames => Some(format!("framestep={}", settings.mode_n.max(1))),
        ExtractionMode::Keyframes => Some("select=eq(pict_type\\,I)".to_string()),
        ExtractionMode::SceneChange => {
            let th = settings.scene_threshold.clamp(0.0, 1.0);
            Some(format!("select=gt(scene\\,{th})"))
        }
    }?;
    let chain = if !settings.preserve_original_resolution {
        format!("{base},scale=1920:1080:force_original_aspect_ratio=decrease,pad=1920:1080:(ow-iw)/2:(oh-ih)/2")
    } else {
        base
    };
    Some(chain)
}

fn readable_command(args: &[String]) -> String {
    args.iter()
        .map(|a| if a.contains(' ') || a.contains('\\') { format!("\"{a}\"") } else { a.clone() })
        .collect::<Vec<_>>()
        .join(" ")
}

fn is_frame_file(name: &str, ext: &str) -> bool {
    name.starts_with("frame_") && name.ends_with(&format!(".{ext}"))
}

/// 列出輸出目錄中符合 `frame_*.ext` 的檔名。
fn frame_file_names(dir: &Path, ext: &str) -> std::collections::HashSet<String> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Default::default() };
    entries
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| is_frame_file(n, ext))
        .collect()
}

/// 本次執行實際產出的張數。
/// 關閉「建立子資料夾」時輸出目錄可能已有上一次的 `frame_*`，
/// 這些舊檔不能計入，否則張數會虛報、甚至把失敗誤判為完成。
fn count_frames(dir: &Path, ext: &str, pre_existing: &std::collections::HashSet<String>) -> u64 {
    frame_file_names(dir, ext)
        .iter()
        .filter(|n| !pre_existing.contains(*n))
        .count() as u64
}

fn first_stderr_meaningful(stderr: &str) -> Option<String> {
    stderr.lines().rev().find(|l| !l.trim().is_empty()).map(|l| l.trim().to_string())
}

fn done(status: &str, count: u64, out: PathBuf, err: Option<String>, elapsed: f64) -> RunResult {
    RunResult {
        status: status.to_string(),
        actual_frame_count: count,
        output_directory: out.to_string_lossy().to_string(),
        error_message: err,
        elapsed_seconds: elapsed,
    }
}

fn failed(err: String, start: Instant, out: &Path) -> RunResult {
    log_service::app_log(&format!("失敗：{err}"));
    RunResult {
        status: "failed".to_string(),
        actual_frame_count: 0,
        output_directory: out.to_string_lossy().to_string(),
        error_message: Some(err),
        elapsed_seconds: start.elapsed().as_secs_f64(),
    }
}

/// 已知 FFmpeg 路徑執行擷取核心（不依賴 Tauri AppHandle，可供測試）
pub async fn run_core<F, G>(
    ffmpeg: PathBuf,
    job_id: String,
    video: VideoInfo,
    mut settings: ExtractionSettings,
    mut cancel_rx: watch::Receiver<bool>,
    mut on_progress: F,
    mut on_preprocess: G,
) -> RunResult
where
    F: FnMut(ProgressSample, f64, f64) + Send,
    G: FnMut(usize, usize) + Send,
{
    let start = Instant::now();
    let _est_total = settings.estimated_frame_count(&video).max(1);

    if settings.output_directory.trim().is_empty() {
        settings.output_directory = output_root().to_string_lossy().to_string();
    }
    let base = PathBuf::from(&settings.output_directory);
    let out_dir = if settings.create_subfolder {
        let stem = Path::new(&video.filename)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| sanitize_filename(&video.filename));
        let name = build_subfolder_name(&stem, &local_timestamp_now());
        resolve_unique_dir(&base, &name)
    } else {
        base.clone()
    };
    if std::fs::create_dir_all(&out_dir).is_err() {
        return failed(format!("無法建立輸出資料夾：{}", out_dir.display()), start, &out_dir);
    }

    let disk = disk_space::check(&settings, &video, &out_dir);
    if !disk.ok {
        return failed(disk.message.clone(), start, &out_dir);
    }

    let ext = settings.output_format.extension();
    let pattern = out_dir.join(format!("frame_%08d.{ext}"));
    // 先記下既有的 frame_* 檔名，收尾時才能只算本次新產出的張數
    let pre_existing = frame_file_names(&out_dir, ext);

    let mut args: Vec<String> = vec!["-hide_banner".into(), "-y".into()];
    if settings.use_hardware_decode {
        args.push("-hwaccel".into()); args.push("auto".into());
    }
    if settings.start_time_seconds > 0.0 {
        args.push("-ss".into()); args.push(seconds_to_timecode(settings.start_time_seconds));
    }
    if let Some(end) = settings.end_time_seconds {
        args.push("-to".into()); args.push(seconds_to_timecode(end));
    }
    if !settings.auto_rotate {
        args.push("-noautorotate".into());
    }
    args.push("-i".into()); args.push(video.input_path.clone());
    if let Some(vf) = build_vf(&settings) {
        args.push("-vf".into()); args.push(vf);
    }
    match settings.output_format {
        OutputFormat::Jpeg => { args.push("-q:v".into()); args.push(settings.jpeg_quality.to_string()); }
        OutputFormat::Webp if settings.webp_lossless => { args.push("-lossless".into()); args.push("1".into()); }
        _ => {}
    }
    if settings.threads > 0 {
        args.push("-threads".into()); args.push(settings.threads.to_string());
    }
    args.push("-fps_mode".into()); args.push("vfr".into());
    args.push("-progress".into()); args.push("pipe:1".into());
    args.push("-nostats".into());
    let pattern_str = pattern.to_string_lossy().to_string();
    args.push(pattern_str.clone());
    let cmd_string = readable_command(&args);

    let mut child = match Command::new(&ffmpeg).args(&args)
        .kill_on_drop(true)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => return failed(format!("啟動 FFmpeg 失敗：{e}"), start, &out_dir),
    };

    let stdout = child.stdout.take().expect("stdout pipe");
    let stderr = child.stderr.take().expect("stderr pipe");
    let mut reader = BufReader::new(stdout).lines();
    let stderr_task = tokio::spawn(async move {
        let mut buf = Vec::with_capacity(8192);
        let mut s = stderr;
        let _ = s.read_to_end(&mut buf).await;
        String::from_utf8_lossy(&buf).to_string()
    });

    log_service::app_log(&format!("開始擷取：{}", video.filename));

    let total_duration = match settings.end_time_seconds {
        Some(end) => (end - settings.start_time_seconds).max(0.01),
        None => (video.duration_seconds - settings.start_time_seconds).max(0.01),
    };
    let mut sample = ProgressSample::default();
    let mut saw_end = false;
    let mut cancelled = false;
    // 取消通道的 sender 一旦被丟棄，`changed()` 會立刻回傳 Err。
    // 因為用了 `biased`，這個分支會被優先輪詢，若不把它停用就會空轉占滿 CPU，
    // 而且永遠讀不到 ffmpeg 的進度輸出。
    let mut cancel_closed = false;

    loop {
        tokio::select! {
            biased;
            res = cancel_rx.changed(), if !cancel_closed => {
                match res {
                    Ok(()) if *cancel_rx.borrow() => {
                        cancelled = true;
                        let _ = child.kill().await;
                    }
                    Ok(()) => {}
                    Err(_) => cancel_closed = true,
                }
            }
            line = reader.next_line() => {
                match line {
                    Ok(Some(l)) => {
                        apply_line(&mut sample, &l);
                        if l.starts_with("progress=") {
                            let pct = (sample.out_time_seconds() / total_duration * 100.0).clamp(0.0, 100.0);
                            let elapsed = start.elapsed().as_secs_f64();
                            on_progress(sample.clone(), pct, elapsed);
                            if sample.is_end() { saw_end = true; }
                        }
                    }
                    Ok(None) => break,
                    Err(_) => break,
                }
            }
        }
        if cancelled { break; }
    }

    let _ = child.wait().await;
    let stderr_str = stderr_task.await.unwrap_or_default();
    let elapsed = start.elapsed().as_secs_f64();

    if cancelled {
        let actual = count_frames(&out_dir, ext, &pre_existing);
        log_service::app_log(&format!("已取消：{}（已輸出 {actual} 張）", video.filename));
        if settings.create_metadata {
            let _ = metadata_service::write(&out_dir, &video, &settings, actual, "cancelled", elapsed, "frame_%08d.*");
        }
        return done("cancelled", actual, out_dir, None, elapsed);
    }

    let exit_ok = saw_end;

    // P2 影像前處理：排除黑／模糊／相似畫面（規格 §24）。
    // 這一段對 4K PNG 可能跑上數分鐘，必須回報進度，否則 UI 會停在 100% 像當掉。
    if settings.exclude_black || settings.exclude_blurry || settings.exclude_duplicate {
        let d = out_dir.clone();
        let e = ext.to_string();
        let st = settings.clone();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<(usize, usize)>();
        let handle = tokio::task::spawn_blocking(move || {
            preprocess_service::exclude_frames_with_progress(&d, &e, &st, move |n, total| {
                let _ = tx.send((n, total));
            })
        });
        // 工作結束時 sender 被丟棄，recv 回傳 None，迴圈自然結束
        while let Some((n, total)) = rx.recv().await {
            on_preprocess(n, total);
        }
        let removed = handle.await.unwrap_or(0);
        if removed > 0 {
            log_service::app_log(&format!("前處理：已排除 {removed} 張畫面"));
        }
    }

    let actual = count_frames(&out_dir, ext, &pre_existing);
    let status = if exit_ok || actual > 0 { "completed" } else { "failed" };

    let result = if status == "completed" {
        log_service::app_log(&format!("完成：{}（{actual} 張，{elapsed:.1}s）", video.filename));
        if settings.create_metadata {
            let _ = metadata_service::write(&out_dir, &video, &settings, actual, status, elapsed, "frame_%08d.*");
        }
        done(status, actual, out_dir, None, elapsed)
    } else {
        let err = first_stderr_meaningful(&stderr_str).unwrap_or_else(|| format!("FFmpeg 結束，未輸出任何圖片"));
        let _log = log_service::ffmpeg_error_log(&video.input_path, &out_dir.to_string_lossy(), &cmd_string, None, &stderr_str);
        log_service::app_log(&format!("失敗：{} — {err}", video.filename));
        if settings.create_metadata {
            let _ = metadata_service::write(&out_dir, &video, &settings, actual, status, elapsed, "frame_%08d.*");
        }
        done(status, 0, out_dir, Some(err), elapsed)
    };
    let _ = job_id;
    result
}

/// Tauri 版本：解析 FFmpeg 並透過 event 推送進度
pub async fn run(
    app: &AppHandle,
    job_id: String,
    video: VideoInfo,
    settings: ExtractionSettings,
    cancel_rx: watch::Receiver<bool>,
) -> RunResult {
    let (ffmpeg, _) = match resolve_tool(app, FFMPEG_EXE) {
        Some(t) => t,
        None => return failed("找不到 FFmpeg".into(), Instant::now(), &output_root()),
    };
    let app_emit = app.clone();
    let jid = job_id.clone();
    let app_pre = app.clone();
    let jid_pre = job_id.clone();
    run_core(
        ffmpeg,
        job_id,
        video,
        settings,
        cancel_rx,
        move |sample, pct, elapsed| {
            let _ = app_emit.emit("progress", serde_json::json!({
                "job_id": jid,
                "phase": "extracting",
                "frame": sample.frame,
                "fps": sample.fps,
                "out_time_ms": sample.out_time_ms,
                "out_time": sample.out_time,
                "speed": sample.speed,
                "progress": sample.progress,
                "percent": pct,
                "elapsed": elapsed,
            }));
        },
        move |n, total| {
            let pct = if total > 0 { (n as f64 / total as f64) * 100.0 } else { 0.0 };
            let _ = app_pre.emit("progress", serde_json::json!({
                "job_id": jid_pre,
                "phase": "preprocessing",
                "frame": n,
                "percent": pct,
                "preprocess_done": n,
                "preprocess_total": total,
            }));
        },
    )
    .await
}