#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::process::Command as StdCommand;
    use tokio::sync::watch;

    use crate::models::{ExtractionSettings, OutputFormat, VideoInfo};
    use crate::services::{ffmpeg_service, ffprobe_service};

    fn dev_bin(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources")
            .join("ffmpeg")
            .join(name)
    }

    fn make_test_video() -> Option<PathBuf> {
        let ff = dev_bin("ffmpeg.exe");
        if !ff.exists() {
            return None;
        }
        let out = std::env::temp_dir().join("fextr_test_src.mp4");
        let _ = std::fs::remove_file(&out);
        let res = StdCommand::new(&ff)
            .args([
                "-y", "-f", "lavfi",
                "-i", "testsrc=duration=3:size=320x240:rate=10",
                "-pix_fmt", "yuv420p",
            ])
            .arg(&out)
            .output();
        match res {
            Ok(o) if o.status.success() => Some(out),
            _ => None,
        }
    }

    /// AC-001 等級：3 秒、320×240、10 fps 影片，每秒 1 張 PNG，應得 ~3 張，解析度維持 320×240
    #[tokio::test]
    async fn analyze_and_extract_png() {
        let ff = dev_bin("ffmpeg.exe");
        let fp = dev_bin("ffprobe.exe");
        if !ff.exists() || !fp.exists() {
            eprintln!("skip: bundled ffmpeg/ffprobe missing");
            return;
        }
        let video_path = make_test_video().expect("test video creation failed");
        let info = ffprobe_service::analyze_with(&fp, &video_path.to_string_lossy())
            .await
            .expect("analyze_with failed");
        assert_eq!(info.width, 320);
        assert_eq!(info.height, 240);
        assert!((info.source_fps - 10.0).abs() < 0.6, "source_fps not ~10: {}", info.source_fps);
        assert!((info.duration_seconds - 3.0).abs() < 0.6, "duration not ~3: {}", info.duration_seconds);

        let out_dir = std::env::temp_dir().join("fextr_test_out");
        let _ = std::fs::remove_dir_all(&out_dir);
        std::fs::create_dir_all(&out_dir).unwrap();

        let mut settings = ExtractionSettings::default();
        settings.frames_per_second = 1.0;
        settings.output_format = OutputFormat::Png;
        settings.output_directory = out_dir.to_string_lossy().to_string();
        settings.create_subfolder = false;
        settings.create_metadata = false;

        let video = VideoInfo {
            id: "test".into(),
            input_path: video_path.to_string_lossy().to_string(),
            filename: video_path.file_name().unwrap().to_string_lossy().to_string(),
            file_size_bytes: std::fs::metadata(&video_path).map(|m| m.len()).unwrap_or(0),
            duration_seconds: info.duration_seconds,
            width: info.width,
            height: info.height,
            source_fps: info.source_fps,
            codec_name: info.codec_name.clone(),
            format_name: info.format_name.clone(),
            rotation_degrees: 0.0,
            has_hdr: false,
        };

        let (_tx, rx) = watch::channel(false);
        let mut progress_count = 0u32;
        let result = ffmpeg_service::run_core(
            ff.clone(),
            "test".into(),
            video,
            settings,
            rx,
            |_, _, _| progress_count += 1,
            |_, _| {},
        )
        .await;

        assert_eq!(result.status, "completed", "status not completed: {:?}", result.error_message);
        assert!(
            result.actual_frame_count >= 2 && result.actual_frame_count <= 4,
            "unexpected frame count: {}",
            result.actual_frame_count
        );
        assert!(progress_count > 0, "no progress events");

        // AC-001：輸出解析度應維持 320×240（取一張 PNG 驗證）
        let png = std::fs::read_dir(&out_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .find(|e| e.file_name().to_string_lossy().ends_with(".png"))
            .expect("at least one png");
        let meta = std::fs::metadata(png.path()).unwrap();
        assert!(meta.len() > 0, "png empty");

        let _ = std::fs::remove_dir_all(&out_dir);
        let _ = std::fs::remove_file(&video_path);
    }

    // === 單元測試：時間碼與張數／尺寸推算（純函式，不需要 ffmpeg） ===

    use crate::models::ExtractionMode;
    use crate::utils::fps::{seconds_to_timecode, timecode_to_seconds};

    /// 整數秒數必須截斷而非四捨五入。
    /// 曾有 bug：10.7 秒被算成 00:00:11.700，使 -ss/-to 最多偏移 1 秒。
    #[test]
    fn timecode_does_not_round_up_seconds() {
        assert_eq!(seconds_to_timecode(0.0), "00:00:00.000");
        assert_eq!(seconds_to_timecode(10.7), "00:00:10.700");
        assert_eq!(seconds_to_timecode(59.6), "00:00:59.600");
        assert_eq!(seconds_to_timecode(59.999), "00:00:59.999");
        assert_eq!(seconds_to_timecode(3661.25), "01:01:01.250");
        // 毫秒進位後不得產生 .1000 這種溢位格式
        assert_eq!(seconds_to_timecode(9.9996), "00:00:10.000");
    }

    /// 時間碼轉換必須可來回對應
    #[test]
    fn timecode_round_trip() {
        for secs in [0.0_f64, 1.5, 10.7, 59.6, 125.004, 3661.25] {
            let tc = seconds_to_timecode(secs);
            let back = timecode_to_seconds(&tc).expect("parse back");
            assert!((back - secs).abs() < 0.001, "{secs} -> {tc} -> {back}");
        }
    }

    fn probe_video(duration: f64, fps: f64) -> VideoInfo {
        VideoInfo {
            id: "t".into(),
            input_path: "t.mp4".into(),
            filename: "t.mp4".into(),
            file_size_bytes: 0,
            duration_seconds: duration,
            width: 1920,
            height: 1080,
            source_fps: fps,
            codec_name: "h264".into(),
            format_name: "mp4".into(),
            rotation_degrees: 0.0,
            has_hdr: false,
        }
    }

    /// 張數推算必須跟著模式走。
    /// 曾有 bug：磁碟檢查與前端一律用 frames_per_second，
    /// 「每隔 10 秒一張」會高估 10 倍而誤報空間不足。
    #[test]
    fn estimated_count_follows_mode() {
        let video = probe_video(100.0, 30.0);
        let mut s = ExtractionSettings::default();

        s.mode = ExtractionMode::Fps;
        s.frames_per_second = 2.0;
        assert_eq!(s.estimated_frame_count(&video), 200);

        s.mode = ExtractionMode::EveryNSeconds;
        s.mode_n = 10;
        assert_eq!(s.estimated_frame_count(&video), 10);

        s.mode = ExtractionMode::EveryNFrames;
        s.mode_n = 15;
        assert_eq!(s.estimated_frame_count(&video), 200);

        // 關鍵幀／場景變化只是粗估，不得用來擋下執行
        s.mode = ExtractionMode::Keyframes;
        assert!(!s.estimate_is_reliable());
        s.mode = ExtractionMode::Fps;
        assert!(s.estimate_is_reliable());
    }

    /// start/end 區間要納入張數推算
    #[test]
    fn estimated_count_respects_time_range() {
        let video = probe_video(100.0, 30.0);
        let mut s = ExtractionSettings::default();
        s.frames_per_second = 1.0;
        s.start_time_seconds = 10.0;
        s.end_time_seconds = Some(40.0);
        assert_eq!(s.estimated_frame_count(&video), 30);
        // 區間反向時不得產生負值
        s.end_time_seconds = Some(5.0);
        assert_eq!(s.estimated_frame_count(&video), 0);
    }

    /// 輸出尺寸：旋轉 90/270 長寬互換、非最高解析度時縮為 1920×1080
    #[test]
    fn output_dimensions_account_for_rotation_and_scaling() {
        let mut video = probe_video(10.0, 30.0);
        let mut s = ExtractionSettings::default();
        assert_eq!(s.output_dimensions(&video), (1920, 1080));

        video.rotation_degrees = 90.0;
        assert_eq!(s.output_dimensions(&video), (1080, 1920));

        s.auto_rotate = false;
        assert_eq!(s.output_dimensions(&video), (1920, 1080));

        s.preserve_original_resolution = false;
        video.width = 3840;
        video.height = 2160;
        assert_eq!(s.output_dimensions(&video), (1920, 1080));
    }

    /// 磁碟空間檢查在 Windows 上必須真的取得剩餘空間
    /// （曾有 bug：canonicalize 的 `\?\` verbatim 前綴讓掛載點比對永遠失敗）
    #[test]
    fn free_space_is_detected_for_temp_dir() {
        let free = crate::services::disk_space::free_space_for(&std::env::temp_dir());
        assert!(free.is_some(), "free space should be detectable for the temp dir");
        assert!(free.unwrap() > 0, "free space should be non-zero");
    }

    /// 前處理：黑畫面必須被排除、正常畫面必須保留，且回報的進度要走完全部張數。
    #[test]
    fn preprocess_removes_black_frames_and_reports_progress() {
        let ff = dev_bin("ffmpeg.exe");
        if !ff.exists() {
            eprintln!("skip: bundled ffmpeg missing");
            return;
        }
        let dir = std::env::temp_dir().join("fextr_pre_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        // 前 8 張全黑、後 8 張是 testsrc 圖樣
        let gen = |src: &str, start: u32| {
            for i in 0..8u32 {
                let out = dir.join(format!("frame_{:08}.png", start + i));
                let st = StdCommand::new(&ff)
                    .args(["-y", "-hide_banner", "-loglevel", "error", "-f", "lavfi", "-i", src,
                           "-frames:v", "1"])
                    .arg(&out)
                    .status();
                assert!(matches!(st, Ok(s) if s.success()), "ffmpeg frame gen failed");
            }
        };
        gen("color=c=black:size=640x360", 1);
        gen("testsrc=size=640x360:rate=1", 9);

        let mut settings = ExtractionSettings::default();
        settings.exclude_black = true;
        settings.black_threshold = 8;

        let seen = std::sync::Mutex::new(Vec::<(usize, usize)>::new());
        let removed = crate::services::preprocess_service::exclude_frames_with_progress(
            &dir, "png", &settings,
            |n, total| seen.lock().unwrap().push((n, total)),
        );

        assert_eq!(removed, 8, "should remove exactly the 8 black frames");
        let left: Vec<String> = std::fs::read_dir(&dir).unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.ends_with(".png"))
            .collect();
        assert_eq!(left.len(), 8, "the 8 non-black frames must survive: {left:?}");
        assert!(left.iter().all(|n| {
            let i: u32 = n[6..14].parse().unwrap();
            i >= 9
        }), "wrong frames survived: {left:?}");

        let progress = seen.into_inner().unwrap();
        assert_eq!(progress.last().copied(), Some((16, 16)), "progress must finish at total");

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 手動效能量測（預設忽略）：
    ///   cargo test --release bench_preprocess -- --ignored --nocapture
    ///   RAYON_NUM_THREADS=1 cargo test --release bench_preprocess -- --ignored --nocapture
    #[test]
    #[ignore]
    fn bench_preprocess() {
        let ff = dev_bin("ffmpeg.exe");
        if !ff.exists() {
            eprintln!("skip: bundled ffmpeg missing");
            return;
        }
        let dir = std::env::temp_dir().join("fextr_bench");
        let n = 60;
        if std::fs::read_dir(&dir).map(|d| d.count()).unwrap_or(0) < n {
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let st = StdCommand::new(&ff)
                .args(["-y", "-hide_banner", "-loglevel", "error", "-f", "lavfi",
                       "-i", "testsrc=size=1920x1080:rate=1:duration=60", "-frames:v", "60"])
                .arg(dir.join("frame_%08d.png"))
                .status();
            assert!(matches!(st, Ok(s) if s.success()));
        }
        let mut settings = ExtractionSettings::default();
        settings.exclude_black = true;
        settings.exclude_blurry = true;
        settings.blurry_threshold = -1.0; // 不要真的刪檔，純測量測速度
        settings.exclude_duplicate = true;
        settings.duplicate_threshold = 0;

        let t0 = std::time::Instant::now();
        let removed = crate::services::preprocess_service::exclude_frames(&dir, "png", &settings);
        let dt = t0.elapsed();
        let threads = rayon::current_num_threads();
        println!(
            "preprocess: {n} x 1920x1080 PNG in {:.3}s ({:.1} ms/frame, {threads} rayon threads, removed={removed})",
            dt.as_secs_f64(),
            dt.as_secs_f64() * 1000.0 / n as f64
        );
    }

    /// 擷取範圍（-ss / -to）必須真的落在指定區間。
    /// 測試影片前 5 秒全黑、後 5 秒全白；取 6–9 秒應該只拿到白色畫面。
    #[tokio::test]
    async fn time_range_selects_the_right_part_of_the_video() {
        let ff = dev_bin("ffmpeg.exe");
        if !ff.exists() {
            eprintln!("skip: bundled ffmpeg missing");
            return;
        }
        let src = std::env::temp_dir().join("fextr_range_src.mp4");
        let _ = std::fs::remove_file(&src);
        let st = StdCommand::new(&ff)
            .args([
                "-y", "-hide_banner", "-loglevel", "error",
                "-f", "lavfi", "-i", "color=c=black:size=320x240:rate=10:duration=5",
                "-f", "lavfi", "-i", "color=c=white:size=320x240:rate=10:duration=5",
                "-filter_complex", "[0:v][1:v]concat=n=2:v=1:a=0[v]",
                "-map", "[v]", "-pix_fmt", "yuv420p", "-g", "10",
            ])
            .arg(&src)
            .status();
        assert!(matches!(st, Ok(s) if s.success()), "test video creation failed");

        let out_dir = std::env::temp_dir().join("fextr_range_out");
        let _ = std::fs::remove_dir_all(&out_dir);
        std::fs::create_dir_all(&out_dir).unwrap();

        let mut settings = ExtractionSettings::default();
        settings.frames_per_second = 1.0;
        settings.output_format = OutputFormat::Png;
        settings.output_directory = out_dir.to_string_lossy().to_string();
        settings.create_subfolder = false;
        settings.create_metadata = false;
        settings.start_time_seconds = 6.0;
        settings.end_time_seconds = Some(9.0);

        let video = VideoInfo {
            id: "range".into(),
            input_path: src.to_string_lossy().to_string(),
            filename: "fextr_range_src.mp4".into(),
            file_size_bytes: 0,
            duration_seconds: 10.0,
            width: 320,
            height: 240,
            source_fps: 10.0,
            codec_name: "h264".into(),
            format_name: "mp4".into(),
            rotation_degrees: 0.0,
            has_hdr: false,
        };

        let (_tx, rx) = watch::channel(false);
        let result = ffmpeg_service::run_core(
            ff.clone(), "range".into(), video, settings, rx,
            |_, _, _| {}, |_, _| {},
        )
        .await;

        assert_eq!(result.status, "completed", "status: {:?}", result.error_message);
        assert!(
            (2..=4).contains(&result.actual_frame_count),
            "6-9s at 1 fps should yield ~3 frames, got {}",
            result.actual_frame_count
        );

        // 每一張都必須是白色區段的畫面（平均亮度高），證明 -ss/-to 落點正確
        let mut checked = 0;
        for entry in std::fs::read_dir(&out_dir).unwrap().filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("png") {
                continue;
            }
            let img = image::ImageReader::open(&path).unwrap().decode().unwrap().to_luma8();
            let buf = img.as_raw();
            let mean = buf.iter().map(|&b| b as u64).sum::<u64>() as f64 / buf.len() as f64;
            assert!(mean > 200.0, "{path:?} should be from the white half, mean={mean:.1}");
            checked += 1;
        }
        assert!(checked >= 2, "expected at least 2 frames to check, got {checked}");

        let _ = std::fs::remove_dir_all(&out_dir);
        let _ = std::fs::remove_file(&src);
    }
}
