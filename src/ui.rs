use anyhow::{Context, Result};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use image::imageops::FilterType;
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame, Terminal,
};
use ratatui_image::{picker::Picker, protocol::StatefulProtocol, StatefulImage};
use std::io::{self, Stdout};
use std::path::{Path, PathBuf};

const IMAGE_DISPLAY_SIZE: u32 = 200;
const MAX_DISPLAYED_IMAGES: usize = 5;

/// State for displaying a group of duplicate files
struct GroupDisplayState<'a> {
    group: &'a [PathBuf],
    images: &'a mut [Option<StatefulProtocol>],
    current_index: usize,
    total_groups: usize,
}

/// User decision for a duplicate group
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GroupDecision {
    DeleteAll,
    Skip,
    Cancel,
}

/// Run the interactive UI for reviewing duplicate groups.
///
/// Returns a vector of files that the user has marked for deletion.
pub fn run_ui(duplicate_groups: Vec<Vec<PathBuf>>) -> Result<Vec<PathBuf>> {
    let mut terminal = setup_terminal().context("Failed to setup terminal")?;
    let result = run_ui_loop(&mut terminal, duplicate_groups);
    restore_terminal(&mut terminal).context("Failed to restore terminal")?;
    result
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<Stdout>>> {
    enable_raw_mode().context("Failed to enable raw mode")?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen).context("Failed to enter alternate screen")?;
    let backend = CrosstermBackend::new(stdout);
    Terminal::new(backend).context("Failed to create terminal")
}

fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> Result<()> {
    disable_raw_mode().context("Failed to disable raw mode")?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)
        .context("Failed to leave alternate screen")?;
    terminal.show_cursor().context("Failed to show cursor")?;
    Ok(())
}

fn run_ui_loop(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    duplicate_groups: Vec<Vec<PathBuf>>,
) -> Result<Vec<PathBuf>> {
    let mut files_to_delete: Vec<PathBuf> = Vec::new();
    let total_groups = duplicate_groups.len();

    // Initialize image picker for terminal graphics
    let mut picker = Picker::from_query_stdio().context("Failed to initialize image picker")?;

    for (group_index, group) in duplicate_groups.into_iter().enumerate() {
        // Load and resize images for this group
        let mut images: Vec<Option<StatefulProtocol>> = Vec::new();

        for path in &group {
            match load_and_resize_image(path, &mut picker) {
                Ok(protocol) => images.push(Some(protocol)),
                Err(_) => images.push(None),
            }
        }

        // Display the group and get user decision
        let mut state = GroupDisplayState {
            group: &group,
            images: &mut images,
            current_index: group_index + 1,
            total_groups,
        };
        let decision = display_group(terminal, &mut state)?;

        match decision {
            GroupDecision::DeleteAll => {
                files_to_delete.extend(group);
            }
            GroupDecision::Skip => {
                // Do nothing, skip this group
            }
            GroupDecision::Cancel => {
                // Exit the loop, proceed with files collected so far
                break;
            }
        }
    }

    Ok(files_to_delete)
}

fn load_and_resize_image(path: &Path, picker: &mut Picker) -> Result<StatefulProtocol> {
    let img =
        image::open(path).with_context(|| format!("Failed to open image: {}", path.display()))?;

    // Resize to 100x100 maintaining aspect ratio
    let resized = img.resize(IMAGE_DISPLAY_SIZE, IMAGE_DISPLAY_SIZE, FilterType::Lanczos3);

    // Convert to protocol for terminal display
    let protocol = picker.new_resize_protocol(resized);

    Ok(protocol)
}

fn display_group(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    state: &mut GroupDisplayState<'_>,
) -> Result<GroupDecision> {
    loop {
        terminal.draw(|frame| {
            render_group(frame, state);
        })?;

        if let Event::Key(key) = event::read().context("Failed to read event")?
            && key.kind == KeyEventKind::Press
        {
            match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') => return Ok(GroupDecision::DeleteAll),
                KeyCode::Char('n') | KeyCode::Char('N') => return Ok(GroupDecision::Skip),
                KeyCode::Char('c') | KeyCode::Char('C') | KeyCode::Esc => {
                    return Ok(GroupDecision::Cancel)
                }
                _ => {}
            }
        }
    }
}

fn render_group(frame: &mut Frame, state: &mut GroupDisplayState<'_>) {
    let area = frame.area();

    // Main layout: images area at top, file list in middle, prompt at bottom
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(15), // Images area
            Constraint::Min(5),     // File list
            Constraint::Length(3),  // Prompt
        ])
        .split(area);

    // Title block
    let title = format!(
        " Duplicate Group {}/{} ",
        state.current_index, state.total_groups
    );
    let images_block = Block::default().title(title).borders(Borders::ALL);
    let images_inner = images_block.inner(chunks[0]);
    frame.render_widget(images_block, chunks[0]);

    // Render images side by side
    render_images(frame, images_inner, state.images);

    // File list
    let file_items: Vec<ListItem> = state.group
        .iter()
        .enumerate()
        .map(|(i, path)| {
            let filename = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Unknown");
            let line = Line::from(vec![
                Span::styled(
                    format!("[{}] ", i + 1),
                    Style::default().fg(Color::Yellow),
                ),
                Span::raw(filename),
            ]);
            ListItem::new(line)
        })
        .collect();

    let file_list = List::new(file_items)
        .block(Block::default().title(" Files ").borders(Borders::ALL))
        .style(Style::default().fg(Color::White));
    frame.render_widget(file_list, chunks[1]);

    // Prompt
    let prompt = Paragraph::new(Line::from(vec![
        Span::styled(
            "[Y]",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        ),
        Span::raw("es delete all  "),
        Span::styled(
            "[N]",
            Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD),
        ),
        Span::raw("o skip  "),
        Span::styled(
            "[C]",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        ),
        Span::raw("ancel"),
    ]))
    .block(Block::default().title(" Action ").borders(Borders::ALL))
    .style(Style::default().fg(Color::White));
    frame.render_widget(prompt, chunks[2]);
}

fn render_images(frame: &mut Frame, area: Rect, images: &mut [Option<StatefulProtocol>]) {
    if images.is_empty() || area.width < 2 || area.height < 2 {
        return;
    }

    // Calculate width for each image
    let image_count = images.len().min(MAX_DISPLAYED_IMAGES);
    let image_width = (area.width / image_count as u16).saturating_sub(1);

    if image_width < 5 {
        return;
    }

    for (i, maybe_image) in images.iter_mut().take(image_count).enumerate() {
        let x = area.x + (i as u16 * (image_width + 1));
        let image_area = Rect::new(
            x,
            area.y,
            image_width.min(area.width - x + area.x),
            area.height,
        );

        if let Some(protocol) = maybe_image {
            let image_widget = StatefulImage::new(None);
            frame.render_stateful_widget(image_widget, image_area, protocol);
        } else {
            // Render placeholder for failed images
            let placeholder =
                Paragraph::new("[Image load failed]").style(Style::default().fg(Color::Red));
            frame.render_widget(placeholder, image_area);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_group_decision_variants() {
        assert_ne!(GroupDecision::DeleteAll, GroupDecision::Skip);
        assert_ne!(GroupDecision::Skip, GroupDecision::Cancel);
        assert_ne!(GroupDecision::DeleteAll, GroupDecision::Cancel);
    }
}
