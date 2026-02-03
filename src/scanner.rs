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
        .collect::<Result<Vec<_>, _>>()
        .context("Failed to read directory entry")?;

    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use tempfile::TempDir;

    fn touch(dir: &Path, name: &str) {
        File::create(dir.join(name)).expect("Failed to create test file");
    }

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
        touch(temp_dir.path(), "Screenshot 2024-01-01.png");
        touch(temp_dir.path(), "Screenshot 2024-01-02.png");

        let result = find_screenshots(temp_dir.path()).expect("Should succeed");
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_find_screenshots_ignores_non_screenshots() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");

        // Create test files
        touch(temp_dir.path(), "Screenshot 2024-01-01.png");
        touch(temp_dir.path(), "other_image.png");
        touch(temp_dir.path(), "document.txt");

        let result = find_screenshots(temp_dir.path()).expect("Should succeed");
        assert_eq!(result.len(), 1);
    }
}
