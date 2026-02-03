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

/// Resolves and validates the desktop path from an optional custom path.
/// Falls back to the system desktop directory if no custom path is provided.
fn resolve_desktop_path(custom_path: Option<PathBuf>) -> Result<PathBuf> {
    let path = custom_path
        .or_else(dirs::desktop_dir)
        .context("Could not find Desktop directory")?;

    if !path.exists() {
        anyhow::bail!("Desktop path does not exist: {}", path.display());
    }
    if !path.is_dir() {
        anyhow::bail!("Desktop path is not a directory: {}", path.display());
    }
    Ok(path)
}

/// Main application logic separated from argument parsing for testability.
fn run(args: Args) -> Result<()> {
    let desktop_path = resolve_desktop_path(args.desktop)?;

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

    println!(
        "\nCleanup script created: {}\n\
         Files marked for deletion: {}\n\n\
         To execute the cleanup, run:\n  bash {}",
        script_path.display(),
        files_to_delete.len(),
        script_path.display()
    );

    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();
    run(args)
}
