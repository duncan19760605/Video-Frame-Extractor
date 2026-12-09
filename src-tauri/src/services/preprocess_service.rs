use std::path::{Path, PathBuf};
use rayon::prelude::*;
use crate::models::ExtractionSettings;

/// 單張畫面的量測結果。解碼一次就把三個判斷所需的數值都算出來。
#[derive(Default)]
struct FrameMetrics {
    decoded: bool,
    mean_luma: f64,
    blur_variance: f64,
    hash: u64,
}

/// 輸出後影像前處理：依設定排除黑畫面／模糊畫面／相似畫面（規格 §24 P2，傳統 CV）。
/// 直接刪除不符合的輸出圖片，回傳移除張數。
pub fn exclude_frames(dir: &Path, ext: &str, settings: &ExtractionSettings) -> u32 {
    exclude_frames_with_progress(dir, ext, settings, |_, _| {})
}

/// 與 `exclude_frames` 相同，但會回報進度（已處理張數 / 總張數）。
///
/// 解碼與量測是整個流程最吃 CPU 的部分（4K PNG 每張約 800 萬像素），
/// 因此第一階段用 rayon 平行處理；第二階段才依序套用門檻——
/// 「排除相似畫面」是跟前一張保留的畫面比較，必須保持順序。
pub fn exclude_frames_with_progress<F>(
    dir: &Path,
    ext: &str,
    settings: &ExtractionSettings,
    on_progress: F,
) -> u32
where
    F: Fn(usize, usize) + Send + Sync,
{
    if !settings.exclude_black && !settings.exclude_blurry && !settings.exclude_duplicate {
        return 0;
    }
    let frames = collect_frames(dir, ext);
    let total = frames.len();
    if total == 0 {
        return 0;
    }

    let do_black = settings.exclude_black;
    let do_blur = settings.exclude_blurry;
    let do_dup = settings.exclude_duplicate;

    // --- 第一階段：平行量測 ---
    let done = std::sync::atomic::AtomicUsize::new(0);
    let metrics: Vec<FrameMetrics> = frames
        .par_iter()
        .map(|path| {
            let m = measure(path, do_black, do_blur, do_dup);
            // 每張都發事件會洗掉 IPC，累積到一定數量才回報
            let n = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            if n % 16 == 0 || n == total {
                on_progress(n, total);
            }
            m
        })
        .collect();

    // --- 第二階段：依序套用門檻並刪檔 ---
    let black_thr = settings.black_threshold as f64;
    let blur_thr = settings.blurry_threshold;
    let dup_thr = settings.duplicate_threshold;

    let mut removed: u32 = 0;
    let mut last_hash: Option<u64> = None;
    for (path, m) in frames.iter().zip(metrics.iter()) {
        if !m.decoded {
            continue;
        }
        let mut drop = do_black && m.mean_luma < black_thr;
        if !drop && do_blur {
            drop = m.blur_variance < blur_thr;
        }
        if !drop && do_dup {
            if let Some(lh) = last_hash {
                drop = (m.hash ^ lh).count_ones() < dup_thr;
            }
            if !drop {
                last_hash = Some(m.hash);
            }
        }
        if drop {
            let _ = std::fs::remove_file(path);
            removed += 1;
        }
    }
    removed
}

fn collect_frames(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let ext_dot = format!(".{ext}");
    let mut frames: Vec<PathBuf> = rd
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            let n = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            n.starts_with("frame_") && n.ends_with(&ext_dot)
        })
        .collect();
    frames.sort();
    frames
}

fn measure(path: &Path, do_black: bool, do_blur: bool, do_dup: bool) -> FrameMetrics {
    let Some(img) = image::ImageReader::open(path).ok().and_then(|r| r.decode().ok()) else {
        return FrameMetrics::default();
    };
    let gray = img.to_luma8();
    FrameMetrics {
        decoded: true,
        mean_luma: if do_black { mean_luma(&gray) } else { 0.0 },
        blur_variance: if do_blur { laplacian_variance(&gray) } else { 0.0 },
        hash: if do_dup { ahash(&gray) } else { 0 },
    }
}

fn mean_luma(img: &image::GrayImage) -> f64 {
    let buf = img.as_raw();
    if buf.is_empty() {
        return 0.0;
    }
    let sum: u64 = buf.iter().map(|&b| b as u64).sum();
    sum as f64 / buf.len() as f64
}

/// Laplacian（4-鄰）變異數：值越大代表邊緣越銳利；模糊畫面變異數偏低。
/// 以 row slice 取值，避免每個像素都做一次 `y * w + x` 的位址計算與邊界檢查。
fn laplacian_variance(img: &image::GrayImage) -> f64 {
    let (w, h) = img.dimensions();
    if w < 3 || h < 3 {
        return 0.0;
    }
    let (w, h) = (w as usize, h as usize);
    let buf = img.as_raw();
    let mut sum: f64 = 0.0;
    let mut sumsq: f64 = 0.0;
    for y in 1..h - 1 {
        let up = &buf[(y - 1) * w..(y - 1) * w + w];
        let mid = &buf[y * w..y * w + w];
        let down = &buf[(y + 1) * w..(y + 1) * w + w];
        for x in 1..w - 1 {
            let lap = 4 * (mid[x] as i32)
                - mid[x - 1] as i32
                - mid[x + 1] as i32
                - up[x] as i32
                - down[x] as i32;
            let lf = lap as f64;
            sum += lf;
            sumsq += lf * lf;
        }
    }
    let n = ((w - 2) * (h - 2)) as f64;
    let mean = sum / n;
    (sumsq / n) - mean * mean
}

/// 平均雜湊（aHash）：縮為 8×8 灰階、以均值為門檻產生 64-bit 雜湊。
/// 用 `thumbnail`（盒狀平均）而非 Nearest 取樣：4K 縮到 8×8 時 Nearest 只會取到
/// 64 個單一像素，雜訊一點就讓雜湊跳動，相似畫面判斷因此不可靠。
fn ahash(img: &image::GrayImage) -> u64 {
    let small = image::imageops::thumbnail(img, 8, 8);
    let buf = small.as_raw();
    let mean = buf.iter().map(|&b| b as u64).sum::<u64>() as f64 / buf.len() as f64;
    let mut hash: u64 = 0;
    for (i, &v) in buf.iter().enumerate() {
        if (v as f64) > mean {
            hash |= 1u64 << i;
        }
    }
    hash
}
