use anyhow::{Context, Result};
use sha1::{Digest, Sha1};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};

const BUFFER_SIZE: usize = 8192;

/// Compute the SHA1 hash of a file's contents.
///
/// Returns the hash as a hexadecimal string.
pub fn hash_file(path: &Path) -> Result<String> {
    let file =
        File::open(path).with_context(|| format!("Failed to open file: {}", path.display()))?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha1::new();
    let mut buffer = [0u8; BUFFER_SIZE];

    loop {
        let bytes_read = reader
            .read(&mut buffer)
            .with_context(|| format!("Failed to read file: {}", path.display()))?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    let result = hasher.finalize();
    Ok(format!("{:x}", result))
}

/// Group files by their SHA1 hash.
///
/// Returns a HashMap where keys are SHA1 hashes and values are vectors of paths
/// that have that hash. Only groups with 2 or more files (duplicates) are included.
pub fn group_by_hash(files: Vec<PathBuf>) -> Result<HashMap<String, Vec<PathBuf>>> {
    let mut groups: HashMap<String, Vec<PathBuf>> = HashMap::new();

    for path in files {
        match hash_file(&path) {
            Ok(hash) => {
                groups.entry(hash).or_default().push(path);
            }
            Err(e) => {
                eprintln!("Warning: skipping {}: {}", path.display(), e);
            }
        }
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

    #[test]
    fn test_hash_file_identical_content() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");

        let file1_path = temp_dir.path().join("file1.txt");
        let file2_path = temp_dir.path().join("file2.txt");

        let content = b"Hello, world!";
        File::create(&file1_path)
            .expect("Failed to create file")
            .write_all(content)
            .expect("Failed to write");
        File::create(&file2_path)
            .expect("Failed to create file")
            .write_all(content)
            .expect("Failed to write");

        let hash1 = hash_file(&file1_path).expect("Should hash file1");
        let hash2 = hash_file(&file2_path).expect("Should hash file2");

        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_hash_file_different_content() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");

        let file1_path = temp_dir.path().join("file1.txt");
        let file2_path = temp_dir.path().join("file2.txt");

        File::create(&file1_path)
            .expect("Failed to create file")
            .write_all(b"Hello")
            .expect("Failed to write");
        File::create(&file2_path)
            .expect("Failed to create file")
            .write_all(b"World")
            .expect("Failed to write");

        let hash1 = hash_file(&file1_path).expect("Should hash file1");
        let hash2 = hash_file(&file2_path).expect("Should hash file2");

        assert_ne!(hash1, hash2);
    }

    #[test]
    fn test_group_by_hash_finds_duplicates() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");

        let file1_path = temp_dir.path().join("file1.txt");
        let file2_path = temp_dir.path().join("file2.txt");
        let file3_path = temp_dir.path().join("file3.txt");

        let duplicate_content = b"Duplicate content";
        File::create(&file1_path)
            .expect("Failed to create file")
            .write_all(duplicate_content)
            .expect("Failed to write");
        File::create(&file2_path)
            .expect("Failed to create file")
            .write_all(duplicate_content)
            .expect("Failed to write");
        File::create(&file3_path)
            .expect("Failed to create file")
            .write_all(b"Unique content")
            .expect("Failed to write");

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

        let file1_path = temp_dir.path().join("file1.txt");
        let file2_path = temp_dir.path().join("file2.txt");

        File::create(&file1_path)
            .expect("Failed to create file")
            .write_all(b"Content 1")
            .expect("Failed to write");
        File::create(&file2_path)
            .expect("Failed to create file")
            .write_all(b"Content 2")
            .expect("Failed to write");

        let files = vec![file1_path, file2_path];
        let groups = group_by_hash(files).expect("Should group files");

        assert!(groups.is_empty());
    }
}
