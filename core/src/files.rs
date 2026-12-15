use crate::{Result, err};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
#[derive(Clone, serde::Serialize)]
pub struct Entry {
    pub path: String,
    pub folder: i64,
    pub bytes: i64,
    pub modified: i64,
    pub image: i64,
}

pub static GENERATION: AtomicU64 = AtomicU64::new(0);

pub fn scan(root: &Path, deep: bool, generation: u64) -> Result<(Vec<Entry>, usize)> {
    let mut files = vec![];
    let mut skipped = 0;
    let mut pending = vec![root.to_owned()];
    while let Some(dir) = pending.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if dir == root => return Err(err(e)),
            Err(_) => {
                skipped += 1;
                continue;
            }
        };
        for item in entries {
            if generation != GENERATION.load(Ordering::Relaxed) {
                return Err("Cancelled".into());
            }
            let Ok(e) = item else {
                skipped += 1;
                continue;
            };
            let full = e.path();
            let name = e.file_name();
            let n = name.to_string_lossy();
            if n.starts_with('.') {
                continue;
            }
            let Ok(kind) = e.file_type() else {
                skipped += 1;
                continue;
            };
            if !(kind.is_dir() || kind.is_file()) {
                continue;
            }
            if deep && kind.is_dir() {
                if matches!(
                    n.as_ref(),
                    "Library" | "node_modules" | "target" | "Volumes" | "System"
                ) || matches!(
                    full.extension().and_then(|x| x.to_str()),
                    Some("app" | "photoslibrary" | "bundle")
                ) {
                    continue;
                }
                pending.push(full.clone());
            }
            let Ok(m) = e.metadata() else {
                skipped += 1;
                continue;
            };
            let Some(path) = full.strip_prefix(root).unwrap().to_str() else {
                skipped += 1;
                continue;
            };
            let ext = e
                .path()
                .extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase();
            files.push(Entry {
                path: path.into(),
                folder: (m.is_dir() && e.path().extension().is_none_or(|x| x != "app")) as i64,
                bytes: if m.is_dir() { 0 } else { m.len() as i64 },
                modified: m
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |t| t.as_secs() as i64),
                image: (m.is_file()
                    && matches!(
                        ext.as_str(),
                        "png" | "jpg" | "jpeg" | "heic" | "tif" | "tiff" | "webp"
                    )) as i64,
            });
        }
    }
    Ok((files, skipped))
}
