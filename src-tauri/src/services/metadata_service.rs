use std::fs::File;
use std::io::Write;
use std::path::Path;
use serde::Serialize;
use crate::models::{ExtractionSettings, VideoInfo};

#[derive(Serialize)]
pub struct MetadataFile {
    pub application: &'static str,
    pub application_version: &'static str,
    pub created_at: String,
    pub input: MetadataInput,
    pub extraction: MetadataExtraction,
    pub output: MetadataOutput,
    pub result: MetadataResult,
}

#[derive(Serialize)]
pub struct MetadataInput {
    pub filename: String,
    pub path: String,
    pub size_bytes: u64,
    pub duration_seconds: f64,
    pub width: u32,
    pub height: u32,
    pub source_fps: f64,
    pub video_codec: String,
}

#[derive(Serialize)]
pub struct MetadataExtraction {
    pub frames_per_second: f64,
    pub mode: String,
    pub start_time_seconds: f64,
    pub end_time_seconds: Option<f64>,
    pub output_format: String,
    pub preserve_original_resolution: bool,
    pub auto_rotate: bool,
    pub output_width: u32,
    pub output_height: u32,
    pub output_frame_count: u64,
}

#[derive(Serialize)]
pub struct MetadataOutput {
    pub directory: String,
    pub filename_pattern: String,
}

#[derive(Serialize)]
pub struct MetadataResult {
    pub status: String,
    pub elapsed_seconds: f64,
}

pub fn write(
    output_dir: &Path,
    video: &VideoInfo,
    settings: &ExtractionSettings,
    actual_frame_count: u64,
    status: &str,
    elapsed_seconds: f64,
    pattern: &str,
) -> std::io::Result<()> {
    // 實際輸出尺寸：非最高解析度時會縮放至 1920×1080，旋轉 90/270 時長寬互換
    let (out_w, out_h) = settings.output_dimensions(video);
    let meta = MetadataFile {
        application: "Frame Extractor GUI",
        application_version: env!("CARGO_PKG_VERSION"),
        created_at: chrono::Local::now().to_rfc3339(),
        input: MetadataInput {
            filename: video.filename.clone(),
            path: video.input_path.clone(),
            size_bytes: video.file_size_bytes,
            duration_seconds: video.duration_seconds,
            width: video.width,
            height: video.height,
            source_fps: video.source_fps,
            video_codec: video.codec_name.clone(),
        },
        extraction: MetadataExtraction {
            frames_per_second: settings.frames_per_second,
            mode: format!("{:?}", settings.mode).to_lowercase(),
            start_time_seconds: settings.start_time_seconds,
            end_time_seconds: settings.end_time_seconds,
            output_format: format!("{:?}", settings.output_format).to_lowercase(),
            preserve_original_resolution: settings.preserve_original_resolution,
            auto_rotate: settings.auto_rotate,
            output_width: out_w,
            output_height: out_h,
            output_frame_count: actual_frame_count,
        },
        output: MetadataOutput {
            directory: output_dir.display().to_string(),
            filename_pattern: pattern.to_string(),
        },
        result: MetadataResult {
            status: status.to_string(),
            elapsed_seconds,
        },
    };
    let json = serde_json::to_string_pretty(&meta)?;
    let path = output_dir.join("metadata.json");
    let mut f = File::create(&path)?;
    f.write_all(json.as_bytes())?;
    Ok(())
}