use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// Find all Screenshot*.png files in the specified desktop directory.
///
/// Returns a vector of absolute paths to matching screenshot files.
pub fn find_screenshots(desktop_path: &Path) -> Result<Vec<PathBuf>> {
    let pattern = desktop_path.join("Screenshot*.png");
    let pattern_str = pattern
        .to_str()
        .context("Desktop path contains invalid UTF-8")?;

    let paths: Vec<PathBuf> = glob::glob(pattern_str)
        .context("Failed to read glob pattern")?
        .filter_map(|entry| entry.ok())
        .collect();

    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use tempfile::TempDir;

    #[test]
    fn test_find_screenshots_empty_dir() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let result = find_screenshots(temp_dir.path()).expect("Should succeed");
        assert!(result.is_empty());
    }

    #[test]
    fn test_find_screenshots_with_matches() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");

        // Create test screenshot files
        File::create(temp_dir.path().join("Screenshot 2024-01-01.png"))
            .expect("Failed to create file");
        File::create(temp_dir.path().join("Screenshot 2024-01-02.png"))
            .expect("Failed to create file");

        let result = find_screenshots(temp_dir.path()).expect("Should succeed");
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_find_screenshots_ignores_non_screenshots() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");

        // Create test files
        File::create(temp_dir.path().join("Screenshot 2024-01-01.png"))
            .expect("Failed to create file");
        File::create(temp_dir.path().join("other_image.png")).expect("Failed to create file");
        File::create(temp_dir.path().join("document.txt")).expect("Failed to create file");

        let result = find_screenshots(temp_dir.path()).expect("Should succeed");
        assert_eq!(result.len(), 1);
    }
}
