use std::path::Path;
use sysinfo::Disks;
use crate::models::{ExtractionSettings, OutputFormat, VideoInfo};

/// Windows 的 `canonicalize()` 會回傳 verbatim 前綴（\\?\C:\...），
/// 其 Prefix 元件與 sysinfo 回報的掛載點（C:\）並不相等，
/// 因此用字串 `starts_with` 比對會永遠失敗、磁碟空間檢查實質失效。
/// 改為比對「磁碟區代號」：Disk 與 VerbatimDisk 視為同一個磁碟。
fn volume_key(path: &Path) -> Option<String> {
    use std::path::{Component, Prefix};
    match path.components().next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::Disk(d) | Prefix::VerbatimDisk(d) => {
                Some((d as char).to_ascii_uppercase().to_string())
            }
            Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share) => Some(format!(
                "{}|{}",
                server.to_string_lossy().to_lowercase(),
                share.to_string_lossy().to_lowercase()
            )),
            _ => None,
        },
        _ => None,
    }
}

/// 取得指定路徑所在磁碟的可用空間（bytes）
pub fn free_space_for(path: &Path) -> Option<u64> {
    let abs = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let want = volume_key(&abs);
    let disks = Disks::new_with_refreshed_list();
    let mut best: Option<(u64, usize)> = None;
    for disk in disks.list() {
        let mp = disk.mount_point();
        // 同一磁碟區（Windows），或掛載點是路徑前綴（Unix 式巢狀掛載）
        let matches = match (&want, volume_key(mp)) {
            (Some(a), Some(b)) => *a == b,
            _ => abs.starts_with(mp),
        };
        if !matches {
            continue;
        }
        // 多個掛載點都符合時取最深的那個
        let depth = mp.as_os_str().len();
        if best.map_or(true, |(_, d)| depth > d) {
            best = Some((disk.available_space(), depth));
        }
    }
    best.map(|(avail, _)| avail)
}

/// 預估單張圖片大小（bytes，規格 §12.1）
fn estimated_per_frame_bytes(format: OutputFormat, width: u32, height: u32, jpeg_q: u32) -> u64 {
    let pixels = (width as u64) * (height as u64);
    let bpp = match format {
        OutputFormat::Png => 0.6,            // PNG 無損，4K≈4.5MB
        OutputFormat::Jpeg => match jpeg_q { // q 越高品質越大
            1 => 0.30,
            2 => 0.22,
            3 => 0.18,
            _ if jpeg_q <= 5 => 0.14,
            _ => 0.10,
        },
        OutputFormat::Webp => 0.35,
    };
    (pixels as f64 * bpp) as u64
}

/// 預估總磁碟需求（bytes）。
/// 張數與輸出尺寸一律取自 `ExtractionSettings` 的共用推算，
/// 否則非 fps 模式（例如每隔 10 秒一張）會高估 10 倍而誤擋執行。
pub fn estimate_total(settings: &ExtractionSettings, video: &VideoInfo) -> u64 {
    let count = settings.estimated_frame_count(video).max(1);
    let (w, h) = settings.output_dimensions(video);
    let per = estimated_per_frame_bytes(settings.output_format, w.max(1), h.max(1), settings.jpeg_quality);
    per.saturating_mul(count)
}

/// 磁碟檢查結果
pub struct DiskCheck {
    pub estimated_bytes: u64,
    pub free_bytes: Option<u64>,
    pub ok: bool,
    pub message: String,
}

pub fn check(settings: &ExtractionSettings, video: &VideoInfo, output_dir: &Path) -> DiskCheck {
    let est = estimate_total(settings, video);
    let free = free_space_for(output_dir);
    let ok = match free {
        Some(f) if f > est => true,
        // 關鍵幀／場景變化的張數只是粗估，不足以據此擋下使用者的工作
        Some(_) => !settings.estimate_is_reliable(),
        None => true, // 無法判斷時不阻擋
    };
    let message = match (&free, ok) {
        (Some(f), true) => format!("預估 {:.2} GB / 可用 {:.2} GB", est as f64 / 1e9, *f as f64 / 1e9),
        (Some(f), false) => format!("空間不足：預估 {:.2} GB，僅剩 {:.2} GB", est as f64 / 1e9, *f as f64 / 1e9),
        (None, _) => "無法取得磁碟剩餘空間".to_string(),
    };
    DiskCheck { estimated_bytes: est, free_bytes: free, ok, message }
}