use std::path::Path;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use crate::commands::system::{resolve_tool, FFPROBE_EXE};
use crate::models::VideoInfo;
use crate::utils::fps::{parse_fps, parse_f64, parse_u64};

/// FFprobe JSON 結構（僅擷取所需欄位）
#[derive(Debug, Deserialize)]
struct FfprobeOutput {
    streams: Vec<Stream>,
    format: Option<Format>,
}

#[derive(Debug, Deserialize)]
struct Stream {
    codec_name: Option<String>,
    codec_type: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    avg_frame_rate: Option<String>,
    r_frame_rate: Option<String>,
    duration: Option<String>,
    color_transfer: Option<String>,
    color_primaries: Option<String>,
    #[serde(default)]
    side_data_list: Vec<Sidedatum>,
    #[serde(default)]
    tags: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct Sidedatum {
    side_data_type: Option<String>,
    rotation: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct Format {
    filename: Option<String>,
    format_name: Option<String>,
    duration: Option<String>,
    size: Option<String>,
    bit_rate: Option<String>,
}

/// 分析影片資訊（規格 FR-004）。
pub async fn analyze(app: &AppHandle, input_path: &str) -> Result<VideoInfo, String> {
    let (probe, _src) = resolve_tool(app, FFPROBE_EXE)
        .ok_or_else(|| "找不到 ffprobe，請至設定指定路徑或重新安裝軟體".to_string())?;
    analyze_with(probe.as_path(), input_path).await
}

/// 已知 ffprobe 路徑的分析核心（供整合測試使用）。
pub async fn analyze_with(probe: &Path, input_path: &str) -> Result<VideoInfo, String> {
    if !Path::new(input_path).exists() {
        return Err(format!("檔案不存在：{input_path}"));
    }

    // 規格 §20：使用 argument array，禁止 shell 拼接
    let output = tokio::process::Command::new(probe)
        .arg("-v").arg("error")
        .arg("-print_format").arg("json")
        .arg("-show_format")
        .arg("-show_streams")
        .arg(input_path)
        .kill_on_drop(true)
        .output()
        .await
        .map_err(|e| format!("執行 ffprobe 失敗：{e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("ffprobe 失敗（exit {}）：{}", output.status, stderr.trim()));
    }

    parse_ffprobe_output(&output.stdout, input_path)
}

/// 解析 ffprobe JSON 輸出為 VideoInfo（供測試重用）。
pub fn parse_ffprobe_output(stdout: &[u8], input_path: &str) -> Result<VideoInfo, String> {
    let parsed: FfprobeOutput = serde_json::from_slice(stdout)
        .map_err(|e| format!("解析 ffprobe JSON 失敗：{e}"))?;

    let vstream = parsed
        .streams
        .iter()
        .find(|s| s.codec_type.as_deref() == Some("video"))
        .ok_or_else(|| "此檔案未包含視訊串流".to_string())?;

    let duration = parsed
        .format
        .as_ref()
        .and_then(|f| f.duration.as_deref())
        .and_then(parse_f64)
        .or_else(|| vstream.duration.as_deref().and_then(parse_f64))
        .unwrap_or(0.0);

    let size = parsed
        .format
        .as_ref()
        .and_then(|f| f.size.as_deref())
        .and_then(parse_u64)
        .unwrap_or(0);

    let source_fps = vstream
        .avg_frame_rate
        .as_deref()
        .and_then(parse_fps)
        .or_else(|| vstream.r_frame_rate.as_deref().and_then(parse_fps))
        .unwrap_or(0.0);

    let rotation = rotation_from_stream(vstream);

    let has_hdr = matches!(
        vstream.color_transfer.as_deref(),
        Some("smpte2084") | Some("arib-std-b67")
    ) || vstream.color_primaries.as_deref() == Some("bt2020");

    let filename = Path::new(input_path)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| input_path.to_string());

    Ok(VideoInfo {
        id: uuid::Uuid::new_v4().to_string(),
        input_path: input_path.to_string(),
        filename,
        file_size_bytes: size,
        duration_seconds: duration,
        width: vstream.width.unwrap_or(0),
        height: vstream.height.unwrap_or(0),
        source_fps,
        codec_name: vstream.codec_name.clone().unwrap_or_default(),
        format_name: parsed
            .format
            .as_ref()
            .and_then(|f| f.format_name.clone())
            .unwrap_or_default(),
        rotation_degrees: rotation,
        has_hdr,
    })
}

fn rotation_from_stream(s: &Stream) -> f64 {
    // 新版 ffprobe：side_data_list 內 Display Matrix 的 rotation
    for sd in &s.side_data_list {
        if sd.side_data_type.as_deref() == Some("Display Matrix") {
            if let Some(r) = sd.rotation {
                return r.round();
            }
        }
    }
    // 舊版 MP4 tag rotate（度，正數）
    if let Some(r) = s.tags.get("rotate").and_then(|v| v.parse::<f64>().ok()) {
        return r.round();
    }
    0.0
}

/// 顯示用：取得 ffprobe 版本字串
#[allow(dead_code)]
pub async fn version(app: &AppHandle) -> Option<String> {
    let (probe, _) = resolve_tool(app, FFPROBE_EXE)?;
    let out = tokio::process::Command::new(&probe)
        .arg("-version")
        .kill_on_drop(true)
        .output()
        .await
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8_lossy(&out.stdout).lines().next().map(|l| l.trim().to_string())
}

/// 供 log 使用的簡化 metadata 序列化
#[derive(Serialize)]
pub struct ProbedSummary {
    pub filename: String,
    pub path: String,
    pub size_bytes: u64,
    pub duration_seconds: f64,
    pub width: u32,
    pub height: u32,
    pub source_fps: f64,
    pub video_codec: String,
}