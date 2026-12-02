use anyhow::{anyhow, Result};
use std::path::{Path, PathBuf};

pub fn segment_path(dir: &Path, filename: &str, start: &str, end: &str) -> Result<PathBuf> {
    let raw = Path::new(filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("video");
    let safe = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect::<String>();
    if safe.is_empty() {
        return Err(anyhow!("Filename is empty after sanitization"));
    }
    let stamp = |s: &str| {
        s.chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>()
    };
    Ok(dir.join(format!("{}_{}_{}.mp4", safe, stamp(start), stamp(end))))
}
