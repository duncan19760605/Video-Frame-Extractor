/// 將 FFprobe 回報的幀率字串解析為 f64，
/// 支援 `29.97`、`30000/1001` 等格式（規格 FR-004）。
pub fn parse_fps(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some((num, den)) = trimmed.split_once('/') {
        let n: f64 = num.trim().parse().ok()?;
        let d: f64 = den.trim().parse().ok()?;
        if d == 0.0 {
            return None;
        }
        return Some(n / d);
    }
    trimmed.parse::<f64>().ok()
}

pub fn parse_f64(raw: &str) -> Option<f64> {
    raw.trim().parse::<f64>().ok()
}

pub fn parse_u64(raw: &str) -> Option<u64> {
    raw.trim().parse::<u64>().ok()
}

/// 依時間長度與每秒張數計算預估輸出張數（規格 §11.1，向下取整）。
pub fn estimate_frame_count(duration_seconds: f64, fps: f64) -> u64 {
    if duration_seconds <= 0.0 || fps <= 0.0 {
        return 0;
    }
    (duration_seconds * fps).floor() as u64
}

/// 秒轉 `HH:MM:SS.mmm` 字串。
/// 整數部分必須截斷（trunc）而非四捨五入——否則 10.7 秒會變成 00:00:11.700，
/// 使傳給 FFmpeg 的 `-ss` / `-to` 最多偏移 1 秒。
pub fn seconds_to_timecode(seconds: f64) -> String {
    if seconds.is_nan() || seconds < 0.0 {
        return "00:00:00.000".to_string();
    }
    // 先把毫秒進位後再分解，避免 9.9996 秒得出 00:00:09.1000 這種溢位格式
    let total_ms = (seconds * 1000.0).round() as u64;
    let h = total_ms / 3_600_000;
    let m = (total_ms % 3_600_000) / 60_000;
    let s = (total_ms % 60_000) / 1000;
    let ms = total_ms % 1000;
    format!("{h:02}:{m:02}:{s:02}.{ms:03}")
}

/// `HH:MM:SS.mmm` 轉秒
pub fn timecode_to_seconds(tc: &str) -> Option<f64> {
    let tc = tc.trim();
    let (rest, ms_part) = match tc.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (tc, None),
    };
    let parts: Vec<&str> = rest.split(':').collect();
    let (h, m, s) = match parts.len() {
        3 => (parts[0], parts[1], parts[2]),
        2 => ("0", parts[0], parts[1]),
        1 => ("0", "0", parts[0]),
        _ => return None,
    };
    let h: f64 = h.parse().ok()?;
    let m: f64 = m.parse().ok()?;
    let s: f64 = s.parse().ok()?;
    let ms: f64 = match ms_part {
        Some(b) => {
            let padded = format!("{b:<3}").replace(' ', "0");
            let v: f64 = padded.chars().take(3).collect::<String>().parse().ok()?;
            v / 1000.0
        }
        None => 0.0,
    };
    Some(h * 3600.0 + m * 60.0 + s + ms)
}