use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use tauri::{AppHandle, Manager};

/// FFmpeg / FFprobe 在軟體內建资源目录下的檔名
pub const FFMPEG_EXE: &str = "ffmpeg.exe";
pub const FFPROBE_EXE: &str = "ffprobe.exe";

/// 取得應用程式版本
#[tauri::command]
pub fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// 自內建 resources/ffmpeg 目錄解析執行檔路徑（打包後）
pub fn resolve_bundled(app: &AppHandle, exe: &str) -> Option<PathBuf> {
    let resource = app.path().resource_dir().ok()?.join("resources").join("ffmpeg").join(exe);
    resource.exists().then_some(resource)
}

/// 開發階段 resources 位於 src-tauri/resources/ffmpeg（CARGO_MANIFEST_DIR）
pub fn resolve_dev_resource(exe: &str) -> Option<PathBuf> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources").join("ffmpeg").join(exe);
    p.exists().then_some(p)
}

/// 在系統 PATH 上搜尋執行檔
pub fn resolve_from_path(exe: &str) -> Option<PathBuf> {
    let Ok(path_var) = std::env::var("PATH") else { return None };
    for entry in path_var.split(';') {
        if entry.is_empty() { continue }
        let candidate = PathBuf::from(entry).join(exe);
        if candidate.exists() { return Some(candidate) }
    }
    None
}

/// 已解析路徑的快取。`resolve_tool` 會在每次預覽圖、時間軸縮圖與 ffprobe 分析時呼叫，
/// 未快取時每次都要讀取並解析 config JSON 再做數次檔案存在檢查。
type ToolCache = HashMap<String, (PathBuf, &'static str)>;
fn tool_cache() -> &'static Mutex<ToolCache> {
    static CACHE: OnceLock<Mutex<ToolCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 使用者變更自訂路徑後必須清掉快取，否則仍會沿用舊的執行檔。
pub fn invalidate_tool_cache() {
    if let Ok(mut c) = tool_cache().lock() {
        c.clear();
    }
    if let Ok(mut c) = version_cache().lock() {
        c.clear();
    }
}

/// 依優先順序解析（規格 §17.2：自訂 > 內建 > PATH）；回傳 (path, source)
pub fn resolve_tool(app: &AppHandle, exe: &str) -> Option<(PathBuf, &'static str)> {
    // 快取命中時只做一次 stat 驗證，比重新解析設定檔便宜得多
    if let Ok(c) = tool_cache().lock() {
        if let Some(hit) = c.get(exe) {
            if hit.0.exists() {
                return Some(hit.clone());
            }
        }
    }
    let resolved = resolve_tool_uncached(app, exe)?;
    if let Ok(mut c) = tool_cache().lock() {
        c.insert(exe.to_string(), resolved.clone());
    }
    Some(resolved)
}

fn resolve_tool_uncached(app: &AppHandle, exe: &str) -> Option<(PathBuf, &'static str)> {
    // 1. 使用者自訂路徑（最高優先）
    let cfg = crate::services::settings_service::load();
    if let Some(p) = crate::services::settings_service::custom_path(&cfg, exe) {
        return Some((p, "custom"));
    }
    // 2. 內建 sidecar：打包資源優先。
    //    `resolve_dev_resource` 是編譯期寫死的 CARGO_MANIFEST_DIR，若放在前面，
    //    在開發機上執行打包好的程式會去用開發樹裡的 ffmpeg，而不是自己帶的那份。
    if let Some(p) = resolve_bundled(app, exe) { return Some((p, "bundled")) }
    if let Some(p) = resolve_dev_resource(exe) { return Some((p, "bundled")) }
    // 3. 系統 PATH
    if let Some(p) = resolve_from_path(exe) { return Some((p, "path")) }
    None
}

/// 工具可用性結果
#[derive(serde::Serialize)]
pub struct ToolingStatus {
    pub ffmpeg_path: Option<String>,
    pub ffprobe_path: Option<String>,
    pub ffmpeg_source: String,
    pub ffprobe_source: String,
    pub ffmpeg_version: Option<String>,
    pub ffprobe_version: Option<String>,
    pub ok: bool,
}

/// 檢查 FFmpeg / FFprobe 可用性（規格 §17.2）
#[tauri::command]
pub async fn check_tooling(app: AppHandle) -> Result<ToolingStatus, String> {
    let ffmpeg = resolve_tool(&app, FFMPEG_EXE);
    let ffprobe = resolve_tool(&app, FFPROBE_EXE);

    let ffmpeg_version = match &ffmpeg {
        Some((p, _)) => run_version(p).await,
        None => None,
    };
    let ffprobe_version = match &ffprobe {
        Some((p, _)) => run_version(p).await,
        None => None,
    };

    let (ffmpeg_path, ffmpeg_source) = match ffmpeg {
        Some((p, s)) => (Some(p.to_string_lossy().to_string()), s.to_string()),
        None => (None, "missing".to_string()),
    };
    let (ffprobe_path, ffprobe_source) = match ffprobe {
        Some((p, s)) => (Some(p.to_string_lossy().to_string()), s.to_string()),
        None => (None, "missing".to_string()),
    };

    Ok(ToolingStatus {
        ok: ffmpeg_path.is_some() && ffprobe_path.is_some(),
        ffmpeg_path,
        ffprobe_path,
        ffmpeg_source,
        ffprobe_source,
        ffmpeg_version,
        ffprobe_version,
    })
}

/// `-version` 的結果快取。ffmpeg.exe / ffprobe.exe 各約 145 MB，
/// 每次啟動與每次儲存設定都重新啟動這兩個行程只為了讀一行版本字串，
/// 代價不小且結果不會變；以路徑為鍵快取即可。
fn version_cache() -> &'static Mutex<HashMap<PathBuf, Option<String>>> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, Option<String>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

async fn run_version(exe: &PathBuf) -> Option<String> {
    if let Ok(c) = version_cache().lock() {
        if let Some(hit) = c.get(exe) {
            return hit.clone();
        }
    }
    let version = run_version_uncached(exe).await;
    if let Ok(mut c) = version_cache().lock() {
        c.insert(exe.clone(), version.clone());
    }
    version
}

async fn run_version_uncached(exe: &PathBuf) -> Option<String> {
    let output = tokio::process::Command::new(exe)
        .arg("-version")
        .kill_on_drop(true)
        .output()
        .await
        .ok()?;
    if !output.status.success() { return None }
    String::from_utf8_lossy(&output.stdout).lines().next().map(|l| l.trim().to_string())
}

// === 應用程式設定（自訂 FFmpeg/FFprobe 路徑，規格 §17.2 / §18.2） ===

#[tauri::command]
pub fn get_app_config() -> crate::services::settings_service::AppConfig {
    crate::services::settings_service::load()
}

#[tauri::command]
pub fn set_app_config(
    ffmpeg_path: Option<String>,
    ffprobe_path: Option<String>,
) -> Result<crate::services::settings_service::AppConfig, String> {
    let mut cfg = crate::services::settings_service::load();
    if let Some(p) = ffmpeg_path {
        let t = p.trim();
        cfg.ffmpeg_path = if t.is_empty() { None } else { Some(t.to_string()) };
    }
    if let Some(p) = ffprobe_path {
        let t = p.trim();
        cfg.ffprobe_path = if t.is_empty() { None } else { Some(t.to_string()) };
    }
    crate::services::settings_service::save(&cfg).map_err(|e| e.to_string())?;
    invalidate_tool_cache();
    Ok(cfg)
}

/// 還原內建版本：清空自訂路徑
#[tauri::command]
pub fn reset_app_config() -> Result<crate::services::settings_service::AppConfig, String> {
    let cfg = crate::services::settings_service::AppConfig::default();
    crate::services::settings_service::save(&cfg).map_err(|e| e.to_string())?;
    invalidate_tool_cache();
    Ok(cfg)
}