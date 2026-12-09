// 對齊規格 §22 資料結構（與 Rust models 對應）
export type OutputFormat = "png" | "jpeg" | "webp";
export type ExtractionMode = "fps" | "everynseconds" | "everynframes" | "keyframes" | "scenechange";
export type JobStatus = "pending" | "analyzing" | "running" | "completed" | "cancelled" | "failed";

export interface VideoInfo {
  id: string;
  input_path: string;
  filename: string;
  file_size_bytes: number;
  duration_seconds: number;
  width: number;
  height: number;
  source_fps: number;
  codec_name: string;
  format_name: string;
  rotation_degrees: number;
  has_hdr: boolean;
}

export interface ExtractionSettings {
  frames_per_second: number;
  mode: ExtractionMode;
  mode_n: number;
  scene_threshold: number;
  output_format: OutputFormat;
  jpeg_quality: number;
  webp_lossless: boolean;
  preserve_original_resolution: boolean;
  auto_rotate: boolean;
  start_time_seconds: number;
  end_time_seconds: number | null;
  output_directory: string;
  create_subfolder: boolean;
  create_metadata: boolean;
  open_folder_after_completion: boolean;
  exclude_blurry: boolean;
  blurry_threshold: number;
  exclude_duplicate: boolean;
  duplicate_threshold: number;
  exclude_black: boolean;
  black_threshold: number;
  threads: number;
  use_hardware_decode: boolean;
}

export interface ExtractionJob {
  id: string;
  video_filename: string;
  status: JobStatus;
  phase: JobPhase;
  progress_percent: number;
  current_output_frame: number;
  estimated_output_frames: number;
  elapsed_seconds: number;
  error_message: string | null;
}

export interface ToolingStatus {
  ffmpeg_path: string | null;
  ffprobe_path: string | null;
  ffmpeg_source: string;
  ffprobe_source: string;
  ffmpeg_version: string | null;
  ffprobe_version: string | null;
  ok: boolean;
}

export type JobPhase = "extracting" | "preprocessing";

export interface ProgressEvent {
  job_id: string;
  /** 擷取中，或擷取完畢後的影像前處理 */
  phase: JobPhase;
  frame: number;
  /** 0–100。後端已算好，前端不要再從 frame 推算 */
  percent: number;
  fps?: number;
  out_time_ms?: number;
  out_time?: string;
  speed?: number;
  progress?: "continue" | "end";
  elapsed?: number;
  preprocess_done?: number;
  preprocess_total?: number;
}

export interface JobFinishedEvent {
  job_id: string;
  status: "completed" | "cancelled" | "failed";
  output_directory: string;
  actual_frame_count: number;
  error_message: string | null;
  elapsed_seconds: number;
}

export const defaultSettings = (): ExtractionSettings => ({
  frames_per_second: 1,
  mode: "fps",
  mode_n: 1,
  scene_threshold: 0.3,
  output_format: "png",
  jpeg_quality: 2,
  webp_lossless: true,
  preserve_original_resolution: true,
  auto_rotate: true,
  start_time_seconds: 0,
  end_time_seconds: null,
  output_directory: "",
  create_subfolder: true,
  create_metadata: true,
  open_folder_after_completion: true,
  exclude_blurry: false,
  blurry_threshold: 100,
  exclude_duplicate: false,
  duplicate_threshold: 5,
  exclude_black: false,
  black_threshold: 8,
  threads: 0,
  use_hardware_decode: false,
});
/// 各模式實際的「每秒輸出張數」。
/// 必須與 Rust 端 `ExtractionSettings::effective_fps` 一致，
/// 否則畫面上顯示的預估張數會與實際輸出不符。
export function effectiveFps(s: ExtractionSettings, sourceFps: number): number {
  switch (s.mode) {
    case "fps":
      return Math.max(0, s.frames_per_second);
    case "everynseconds":
      return 1 / Math.max(1, s.mode_n);
    case "everynframes":
      return Math.max(0, sourceFps / Math.max(1, s.mode_n));
    case "keyframes":
      return 0.5; // 典型 GOP 約 2 秒一個關鍵幀
    case "scenechange":
      return 0.2; // 場景變化平均約 5 秒一次
  }
}

/// 預估輸出張數（套用 start/end 區間）
export function estimateFrameCount(
  s: ExtractionSettings,
  video: Pick<VideoInfo, "duration_seconds" | "source_fps">,
): number {
  const end = s.end_time_seconds ?? video.duration_seconds;
  const span = Math.max(0, end - s.start_time_seconds);
  const fps = effectiveFps(s, video.source_fps);
  if (span <= 0 || fps <= 0) return 0;
  return Math.floor(span * fps);
}
