use std::path::{Path, PathBuf};
use std::{cmp::Reverse, collections::HashSet, os::unix::fs::MetadataExt};
use walkdir::WalkDir;
#[derive(serde::Serialize)]
pub struct Artifact {
    pub protected: bool,
    pub path: PathBuf,
    pub bytes: u64,
    pub skipped: usize,
    pub kind: String,
}
pub fn measure(paths: Vec<PathBuf>) -> Vec<Artifact> {
    let mut seen = HashSet::new();
    let mut out = vec![];
    for path in paths {
        if !path.is_dir() || path.is_symlink() {
            continue;
        }
        let mut bytes = 0;
        let mut skipped = 0;
        for entry in WalkDir::new(&path).follow_root_links(false) {
            let Ok(e) = entry else {
                skipped += 1;
                continue;
            };
            if !e.file_type().is_file() {
                continue;
            }
            let Ok(m) = e.metadata() else {
                skipped += 1;
                continue;
            };
            if m.nlink() == 1 || seen.insert((m.dev(), m.ino())) {
                bytes += m.len()
            }
        }
        let kind = if path.parent().unwrap().ends_with("DerivedData") {
            "DerivedData".into()
        } else {
            path.file_name().unwrap().to_string_lossy().into_owned()
        };
        out.push(Artifact {
            protected: running_inside(&path),
            path,
            bytes,
            skipped,
            kind,
        })
    }
    out.sort_by_key(|a| Reverse(a.bytes));
    out
}
pub fn running_inside(path: &Path) -> bool {
    std::env::current_exe().map_or(true, |exe| exe.starts_with(path))
}
