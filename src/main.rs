mod hasher;
mod scanner;
mod script;
mod ui;

use anyhow::{Context, Result};
use clap::Parser;
use std::path::PathBuf;

/// A CLI tool to find and clean duplicate screenshots on macOS Desktop
#[derive(Parser, Debug)]
#[command(name = "desktop-cleaner")]
#[command(version = "1.1.1")]
#[command(about = "Find and clean duplicate screenshots on macOS Desktop")]
struct Args {
    /// Custom desktop path (default: ~/Desktop)
    #[arg(short, long)]
    desktop: Option<PathBuf>,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Determine desktop path
    let desktop_path = match args.desktop {
        Some(path) => path,
        None => dirs::desktop_dir().context("Could not find Desktop directory")?,
    };

    // Validate desktop path exists
    if !desktop_path.exists() {
        anyhow::bail!("Desktop path does not exist: {}", desktop_path.display());
    }

    if !desktop_path.is_dir() {
        anyhow::bail!("Desktop path is not a directory: {}", desktop_path.display());
    }

    println!("Scanning for screenshots in: {}", desktop_path.display());

    // Find screenshots
    let screenshots = scanner::find_screenshots(&desktop_path)
        .context("Failed to scan for screenshots")?;

    if screenshots.is_empty() {
        println!("No screenshots found.");
        return Ok(());
    }

    println!("Found {} screenshot(s).", screenshots.len());

    // Group by hash
    let duplicates = hasher::group_by_hash(screenshots)
        .context("Failed to group files by hash")?;

    if duplicates.is_empty() {
        println!("No duplicate screenshots found.");
        return Ok(());
    }

    println!(
        "Found {} group(s) of duplicate screenshots.",
        duplicates.len()
    );

    // Convert HashMap to Vec for UI
    let duplicate_groups: Vec<Vec<PathBuf>> = duplicates.into_values().collect();

    // Run UI to get user selections
    let files_to_delete = ui::run_ui(duplicate_groups)
        .context("UI error")?;

    if files_to_delete.is_empty() {
        println!("No files selected for deletion.");
        return Ok(());
    }

    // Generate cleanup script
    let script_path = script::create_script(&files_to_delete)
        .context("Failed to create cleanup script")?;

    println!("\nCleanup script created: {}", script_path.display());
    println!("Files marked for deletion: {}", files_to_delete.len());
    println!("\nTo execute the cleanup, run:");
    println!("  bash {}", script_path.display());

    Ok(())
}
