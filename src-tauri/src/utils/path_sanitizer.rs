/// 路徑／檔名安全化（規格 §9.2 / §20）。
/// 將檔名中不安全字元轉為底線，供子資料夾命名使用，
/// 並補上時間戳 `{檔名}_{YYYYMMDD}_{HHMMSS}`。
pub fn sanitize_filename(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        match c {
            // Windows 不可用字元與常見分隔符 -> 底線
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '.' | '#' | '%'
            | '&' | '{' | '}' | '$' | '!' | '`' | '=' | '@' => out.push('_'),
            // 連續空白集合為單一底線
            ' ' | '\t' => {
                if !out.ends_with('_') {
                    out.push('_');
                }
            }
            _ => out.push(c),
        }
    }
    let trimmed = out.trim_matches('_').to_string();
    if trimmed.is_empty() {
        "video".to_string()
    } else {
        trimmed
    }
}

/// 產生子資料夾名稱：`{sanitized_stem}_{YYYYMMDD}_{HHMMSS}`
pub fn build_subfolder_name(filename: &str, timestamp_local: &str) -> String {
    let stem = sanitize_filename(filename);
    format!("{stem}_{timestamp_local}")
}

/// 時間戳格式 `YYYYMMDD_HHMMSS`
pub fn local_timestamp_now() -> String {
    chrono::Local::now().format("%Y%m%d_%H%M%S").to_string()
}

/// 當資料夾已存在時附加 `_02`、`_03`…（規格 §15.6）
pub fn resolve_unique_dir(base_parent: &std::path::Path, name: &str) -> std::path::PathBuf {
    let primary = base_parent.join(name);
    if !primary.exists() {
        return primary;
    }
    for n in 2..u32::MAX {
        let candidate = base_parent.join(format!("{name}_{n:02}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    primary
}