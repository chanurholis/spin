//! Cache files, as the desktop's `cache.rs` writes and trims them.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

const STALE_TMP_AGE: Duration = Duration::from_secs(3600);

/// Written beside its place and then moved there, so a half-written file is never read.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    static WRITES: AtomicU64 = AtomicU64::new(0);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension(format!("{}.{}.tmp", std::process::id(), WRITES.fetch_add(1, Ordering::Relaxed)));
    std::fs::write(&tmp, bytes).and_then(|()| std::fs::rename(&tmp, path)).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

/// Its modified time is what [`trim`] evicts by.
pub fn touch(path: &Path) {
    if let Ok(f) = std::fs::File::options().write(true).open(path) {
        let _ = f.set_modified(SystemTime::now());
    }
}

/// Keeps the files in `dir` ending in `ext` under `cap` bytes: the ones `stale` says are
/// no use go first, then the least recently used. Returns how many went for room, and
/// the bytes left.
pub fn trim(dir: &Path, ext: &str, cap: u64, stale: impl Fn(&Path, &std::fs::Metadata) -> bool) -> (usize, u64) {
    let Ok(entries) = std::fs::read_dir(dir) else { return (0, 0) };
    let mut kept = Vec::new();
    for e in entries.flatten() {
        let (path, Ok(meta)) = (e.path(), e.metadata()) else { continue };
        if !meta.is_file() {
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        if !name.ends_with(ext) {
            // An unfinished write. A recent one may still be under way.
            if name.ends_with(".tmp") && meta.modified().ok().and_then(|m| m.elapsed().ok()).is_some_and(|age| age > STALE_TMP_AGE) {
                let _ = std::fs::remove_file(&path);
            }
        } else if stale(&path, &meta) {
            let _ = std::fs::remove_file(&path);
        } else {
            kept.push((meta.modified().unwrap_or(SystemTime::UNIX_EPOCH), meta.len(), path));
        }
    }
    kept.sort();
    let mut total: u64 = kept.iter().map(|k| k.1).sum();
    let mut evicted = 0;
    for (_, len, path) in kept {
        if total <= cap {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            total -= len;
            evicted += 1;
        }
    }
    (evicted, total)
}
