use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

#[cfg(feature = "wasm")]
pub mod wasm;

use sha2::{Digest, Sha256};

#[derive(Debug, Clone)]
pub struct DuplicateGroup {
    pub size: u64,
    pub hash: String,
    pub paths: Vec<PathBuf>,
}

/// Two-phase duplicate finder: groups files by byte size first, then SHA-256 hashes only collisions.
pub fn find_duplicates(roots: &[PathBuf], min_size: u64) -> io::Result<Vec<DuplicateGroup>> {
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    for root in roots {
        collect_by_size(root, min_size, &mut by_size)?;
    }

    let mut groups = Vec::new();
    for (size, paths) in by_size {
        if paths.len() < 2 {
            continue;
        }
        let mut by_hash: HashMap<String, Vec<PathBuf>> = HashMap::new();
        for p in paths {
            if let Ok(digest) = sha256_file(&p) {
                by_hash.entry(digest).or_default().push(p);
            }
        }
        for (hash, mut dup_paths) in by_hash {
            if dup_paths.len() > 1 {
                dup_paths.sort();
                groups.push(DuplicateGroup {
                    size,
                    hash,
                    paths: dup_paths,
                });
            }
        }
    }

    // Sort largest wasted space first
    groups.sort_by(|a, b| {
        let waste_a = a.size * (a.paths.len() as u64 - 1);
        let waste_b = b.size * (b.paths.len() as u64 - 1);
        waste_b.cmp(&waste_a).then_with(|| a.hash.cmp(&b.hash))
    });

    Ok(groups)
}

fn collect_by_size(
    path: &Path,
    min_size: u64,
    by_size: &mut HashMap<u64, Vec<PathBuf>>,
) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() {
        return Ok(());
    }
    if meta.is_file() {
        let size = meta.len();
        if size >= min_size {
            by_size.entry(size).or_default().push(path.to_path_buf());
        }
        return Ok(());
    }
    if meta.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let p = entry.path();
            let _ = collect_by_size(&p, min_size, by_size);
        }
    }
    Ok(())
}

/// Streams a file through SHA-256 in 64 KiB chunks.
pub fn sha256_file(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn detects_exact_duplicates_and_ignores_unique_files() {
        let dir = tempdir().unwrap();
        let a = dir.path().join("a.bin");
        let b = dir.path().join("b.bin");
        let c = dir.path().join("c.bin");
        let unique = dir.path().join("unique.bin");

        fs::write(&a, b"duplicate payload").unwrap();
        fs::write(&b, b"duplicate payload").unwrap();
        fs::write(&c, b"different payload").unwrap(); // same length, different bytes
        fs::write(&unique, b"short").unwrap();

        let groups = find_duplicates(&[dir.path().to_path_buf()], 1).unwrap();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].paths, vec![a, b]);
    }
}
