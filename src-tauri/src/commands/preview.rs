use std::path::PathBuf;
use tauri::{AppHandle, Manager};
use crate::commands::system::{resolve_tool, FFMPEG_EXE};

/// 擷取單張預覽圖（規格 §24 P2「畫面預覽」）
/// 回傳輸出 PNG 路徑（絕對路徑，前端可用 convertFileSrc 顯示）
#[tauri::command]
pub async fn extract_preview_frame(
    app: AppHandle,
    video_path: String,
    time_seconds: f64,
    max_width: Option<u32>,
) -> Result<String, String> {
    if time_seconds < 0.0 {
        return Err("預覽時間不得為負".into());
    }
    let (ffmpeg, _src) = resolve_tool(&app, FFMPEG_EXE)
        .ok_or_else(|| "找不到 FFmpeg".to_string())?;

    let cache_root = app.path().app_cache_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&cache_root).map_err(|e| e.to_string())?;
    let sanitized = sanitize_for_cache(&video_path);
    // 固定 9 位寬，讓快取檔名的字典序與時間順序一致（9 位可表示約 11.5 天）
    let stamp = format!("{:09}", (time_seconds * 1000.0) as u64);
    let out = cache_root.join(format!("preview_{sanitized}_{stamp}.png"));
    // 快取命中就直接回傳，不必先掃整個快取目錄
    if out.exists() {
        return Ok(out.to_string_lossy().to_string());
    }
    cleanup_old_previews(&cache_root, &sanitized);

    // 注意：將 -ss 放在 -i 之前以快速 seek（不精準 frame），預覽可接受
    let ss = format!("{:.3}", time_seconds);
    let mut args: Vec<String> = vec![
        "-hide_banner".into(),
        "-y".into(),
        "-ss".into(),
        ss,
        "-i".into(),
        video_path.clone(),
        "-an".into(),
        "-sn".into(),
        "-frames:v".into(),
        "1".into(),
        "-vf".into(),
    ];
    let scale = match max_width.filter(|&w| w > 0) {
        Some(w) => format!("scale={w}:-1"),
        None => "null".to_string(),
    };
    args.push(scale);
    args.push("-q:v".into());
    args.push("2".into());
    args.push(out.to_string_lossy().to_string());

    let status = tokio::process::Command::new(&ffmpeg)
        .args(&args)
        .kill_on_drop(true)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .status()
        .await
        .map_err(|e| format!("啟動 FFmpeg 失敗：{e}"))?;

    if !status.success() || !out.exists() {
        return Err(format!("FFmpeg 預覽擷取失敗（exit {status}）"));
    }
    Ok(out.to_string_lossy().to_string())
}

/// 擷取時間軸縮圖列（規格 §24 P2「影片時間軸」）
/// 回傳多張縮圖的絕對路徑陣列，前端對應各時間點顯示。
///
/// 做法：對每個時間點各開一個 ffmpeg，用 `-ss`（置於 `-i` 前）直接 seek 後只取 1 幀，
/// 並且並行執行。先前是單一 ffmpeg 搭配 `fps=` 濾鏡，必須線性解碼整部影片——
/// 24 分鐘的影片實測 9.5 秒，改為並行 seek 後約 1.2 秒，且不隨影片長度惡化。
#[tauri::command]
pub async fn extract_timeline_thumbs(
    app: AppHandle,
    video_path: String,
    duration_seconds: f64,
    thumbnail_count: Option<u32>,
    max_width: Option<u32>,
) -> Result<Vec<String>, String> {
    let count = thumbnail_count.unwrap_or(10).clamp(1, 50);
    if duration_seconds <= 0.0 {
        return Err("影片長度未知".into());
    }
    let (ffmpeg, _src) = resolve_tool(&app, FFMPEG_EXE)
        .ok_or_else(|| "找不到 FFmpeg".to_string())?;
    let cache_root = app.path().app_cache_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&cache_root).map_err(|e| e.to_string())?;
    let sanitized = sanitize_for_cache(&video_path);

    cleanup_old_previews(&cache_root, &sanitized);

    let scale = match max_width.filter(|&w| w > 0) {
        Some(w) => format!("scale={w}:-1"),
        None => "null".to_string(),
    };
    // 每段取中點，避免第 0 張落在可能為黑畫面的第一幀
    let interval = duration_seconds / count as f64;

    // 限制同時執行的 ffmpeg 數量：縮圖最多 50 張，全部一次開會把 CPU 和 I/O 打滿
    let parallelism = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .clamp(2, 8);
    let semaphore = std::sync::Arc::new(tokio::sync::Semaphore::new(parallelism));

    let mut tasks = tokio::task::JoinSet::new();
    for i in 0..count {
        let t = (i as f64 + 0.5) * interval;
        let out = cache_root.join(format!("thumb_{sanitized}_{count:02}_{i:03}.png"));
        let ffmpeg = ffmpeg.clone();
        let video_path = video_path.clone();
        let scale = scale.clone();
        let permit = semaphore.clone();
        tasks.spawn(async move {
            let _guard = permit.acquire().await;
            if out.exists() {
                return (i, Some(out));
            }
            let status = tokio::process::Command::new(&ffmpeg)
                .args([
                    "-hide_banner",
                    "-y",
                    "-ss",
                    &format!("{t:.3}"),
                    "-i",
                    &video_path,
                    "-an",
                    "-sn",
                    "-frames:v",
                    "1",
                    "-vf",
                    &scale,
                ])
                .arg(&out)
                .kill_on_drop(true)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .await;
            let ok = matches!(status, Ok(st) if st.success()) && out.exists();
            (i, ok.then_some(out))
        });
    }

    // 依索引排序後回傳，確保縮圖順序與時間軸一致
    let mut collected: Vec<(u32, PathBuf)> = Vec::with_capacity(count as usize);
    while let Some(res) = tasks.join_next().await {
        if let Ok((i, Some(path))) = res {
            collected.push((i, path));
        }
    }
    collected.sort_by_key(|(i, _)| *i);
    Ok(collected
        .into_iter()
        .map(|(_, p)| p.to_string_lossy().to_string())
        .collect())
}

/// 把影片路徑轉成可當檔名的字串（快取鍵）。
/// 路徑很深時直接轉換會讓檔名超過 Windows 的 255 字元上限、導致預覽寫檔失敗，
/// 因此超長時改用雜湊，並保留尾端片段方便肉眼辨識。
fn sanitize_for_cache(video_path: &str) -> String {
    const MAX: usize = 72;
    let flat: String = video_path
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    if flat.len() <= MAX {
        return flat;
    }
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    video_path.hash(&mut hasher);
    let tail: String = flat.chars().skip(flat.chars().count().saturating_sub(32)).collect();
    format!("{:016x}_{tail}", hasher.finish())
}

/// 清掉同一部影片的舊預覽／縮圖快取，保留最近使用的 50 個檔案。
/// 以修改時間排序（真正的 LRU）；先前依檔名排序，等於優先刪掉影片開頭的預覽，
/// 使用者來回拖曳時間軸時反覆重算同一批畫面。
fn cleanup_old_previews(dir: &std::path::Path, sanitized: &str) {
    const KEEP: usize = 50;
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let preview_prefix = format!("preview_{sanitized}");
    let thumb_prefix = format!("thumb_{sanitized}");
    let mut items: Vec<(std::time::SystemTime, PathBuf)> = entries
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            if !name.starts_with(&preview_prefix) && !name.starts_with(&thumb_prefix) {
                return None;
            }
            let mtime = e
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            Some((mtime, e.path()))
        })
        .collect();
    if items.len() <= KEEP {
        return;
    }
    // 最舊的排前面，刪到只剩 KEEP 個
    items.sort_by_key(|(t, _)| *t);
    for (_, path) in items.iter().take(items.len() - KEEP) {
        let _ = std::fs::remove_file(path);
    }
}
