use anyhow::{Context, Result};
use rayon::prelude::*;
use sha1::{Digest, Sha1};
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

/// Compute the SHA1 hash of a file's contents.
///
/// Returns the hash as a hexadecimal string.
pub fn hash_file(path: &Path) -> Result<String> {
    let file =
        File::open(path).with_context(|| format!("Failed to open file: {}", path.display()))?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha1::new();

    std::io::copy(&mut reader, &mut hasher)
        .with_context(|| format!("Failed to read file: {}", path.display()))?;

    let result = hasher.finalize();
    Ok(format!("{:x}", result))
}

/// Group files by their SHA1 hash.
///
/// Returns a HashMap where keys are SHA1 hashes and values are vectors of paths
/// that have that hash. Only groups with 2 or more files (duplicates) are included.
///
/// File hashing is performed in parallel using rayon for better performance
/// on systems with multiple cores.
pub fn group_by_hash(files: Vec<PathBuf>) -> Result<HashMap<String, Vec<PathBuf>>> {
    // Hash files in parallel, collecting results as (path, hash) pairs
    let hashed: Vec<(PathBuf, String)> = files
        .into_par_iter()
        .filter_map(|path| match hash_file(&path) {
            Ok(hash) => Some((path, hash)),
            Err(e) => {
                eprintln!("Warning: skipping {}: {}", path.display(), e);
                None
            }
        })
        .collect();

    // Group by hash (sequential since HashMap is not thread-safe)
    let mut groups: HashMap<String, Vec<PathBuf>> = HashMap::new();
    for (path, hash) in hashed {
        groups.entry(hash).or_default().push(path);
    }

    // Filter to only groups with duplicates (2+ files)
    let duplicates: HashMap<String, Vec<PathBuf>> = groups
        .into_iter()
        .filter(|(_, paths)| paths.len() >= 2)
        .collect();

    Ok(duplicates)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::TempDir;

    fn create_temp_file(dir: &Path, name: &str, content: &[u8]) -> PathBuf {
        let path = dir.join(name);
        File::create(&path)
            .expect("Failed to create file")
            .write_all(content)
            .expect("Failed to write");
        path
    }

    #[test]
    fn test_hash_file_identical_content() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");

        let content = b"Hello, world!";
        let file1_path = create_temp_file(temp_dir.path(), "file1.txt", content);
        let file2_path = create_temp_file(temp_dir.path(), "file2.txt", content);

        let hash1 = hash_file(&file1_path).expect("Should hash file1");
        let hash2 = hash_file(&file2_path).expect("Should hash file2");

        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_hash_file_different_content() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");

        let file1_path = create_temp_file(temp_dir.path(), "file1.txt", b"Hello");
        let file2_path = create_temp_file(temp_dir.path(), "file2.txt", b"World");

        let hash1 = hash_file(&file1_path).expect("Should hash file1");
        let hash2 = hash_file(&file2_path).expect("Should hash file2");

        assert_ne!(hash1, hash2);
    }

    #[test]
    fn test_group_by_hash_finds_duplicates() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");

        let duplicate_content = b"Duplicate content";
        let file1_path = create_temp_file(temp_dir.path(), "file1.txt", duplicate_content);
        let file2_path = create_temp_file(temp_dir.path(), "file2.txt", duplicate_content);
        let file3_path = create_temp_file(temp_dir.path(), "file3.txt", b"Unique content");

        let files = vec![file1_path.clone(), file2_path.clone(), file3_path];
        let groups = group_by_hash(files).expect("Should group files");

        assert_eq!(groups.len(), 1);
        let duplicate_group = groups.values().next().expect("Should have one group");
        assert_eq!(duplicate_group.len(), 2);
        assert!(duplicate_group.contains(&file1_path));
        assert!(duplicate_group.contains(&file2_path));
    }

    #[test]
    fn test_group_by_hash_no_duplicates() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");

        let file1_path = create_temp_file(temp_dir.path(), "file1.txt", b"Content 1");
        let file2_path = create_temp_file(temp_dir.path(), "file2.txt", b"Content 2");

        let files = vec![file1_path, file2_path];
        let groups = group_by_hash(files).expect("Should group files");

        assert!(groups.is_empty());
    }
}
