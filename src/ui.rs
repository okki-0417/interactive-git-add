use std::io::stdout;

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};

use crate::git::{self, FileEntry};

struct App<'a> {
    files: &'a [FileEntry],
    selected: Vec<bool>,
    list_state: ListState,
    diff_scroll: u16,
    diff_cache: Option<(usize, String)>,
    prev_idx: Option<usize>,
}

impl<'a> App<'a> {
    fn new(files: &'a [FileEntry]) -> Self {
        let mut list_state = ListState::default();
        list_state.select(Some(0));

        Self {
            files,
            selected: vec![false; files.len()],
            list_state,
            diff_scroll: 0,
            diff_cache: None,
            prev_idx: None,
        }
    }

    fn current_idx(&self) -> usize {
        self.list_state.selected().unwrap_or(0)
    }

    fn current_file(&self) -> &FileEntry {
        &self.files[self.current_idx()]
    }

    fn get_diff(&mut self) -> String {
        let idx = self.current_idx();

        // Reset scroll when file changes
        if self.prev_idx != Some(idx) {
            self.diff_scroll = 0;
            self.prev_idx = Some(idx);
        }

        // Return cached diff if available
        if let Some((cached_idx, ref cached_diff)) = self.diff_cache {
            if cached_idx == idx {
                return cached_diff.clone();
            }
        }

        let diff = git::get_diff(&self.current_file().path);
        self.diff_cache = Some((idx, diff.clone()));
        diff
    }

    fn draw(&mut self, frame: &mut Frame) {
        let diff = self.get_diff();

        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
            .split(frame.area());

        self.draw_file_list(frame, chunks[0]);
        self.draw_diff(frame, chunks[1], &diff);
    }

    fn draw_file_list(&mut self, frame: &mut Frame, area: Rect) {
        let items: Vec<ListItem> = self
            .files
            .iter()
            .enumerate()
            .map(|(i, file)| {
                let checkbox = if self.selected[i] { "[x]" } else { "[ ]" };
                ListItem::new(format!("{} {} {}", checkbox, file.status.label(), file.path))
            })
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .title("Files (Space:toggle Enter:confirm q:quit)")
                    .borders(Borders::ALL),
            )
            .highlight_style(Style::default().add_modifier(Modifier::REVERSED));

        frame.render_stateful_widget(list, area, &mut self.list_state);
    }

    fn draw_diff(&self, frame: &mut Frame, area: Rect, diff: &str) {
        let diff_lines: Vec<Line> = diff
            .lines()
            .map(|line| {
                let style = if line.starts_with('+') && !line.starts_with("+++") {
                    Style::default().fg(Color::Green)
                } else if line.starts_with('-') && !line.starts_with("---") {
                    Style::default().fg(Color::Red)
                } else if line.starts_with("@@") {
                    Style::default().fg(Color::Cyan)
                } else {
                    Style::default()
                };
                Line::styled(line, style)
            })
            .collect();

        let diff_widget = Paragraph::new(diff_lines)
            .block(
                Block::default()
                    .title(format!("Diff: {} (h/l: scroll)", self.current_file().path))
                    .borders(Borders::ALL),
            )
            .scroll((self.diff_scroll, 0));

        frame.render_widget(diff_widget, area);
    }

    fn handle_input(&mut self, key: KeyCode) -> bool {
        match key {
            KeyCode::Char('q') | KeyCode::Esc => {
                self.selected = vec![false; self.files.len()];
                return true;
            }
            KeyCode::Enter => return true,
            KeyCode::Char(' ') => {
                let i = self.current_idx();
                self.selected[i] = !self.selected[i];
            }
            KeyCode::Char('a') => {
                let all_selected = self.selected.iter().all(|&s| s);
                self.selected.fill(!all_selected);
            }
            KeyCode::Up | KeyCode::Char('k') => {
                let i = self.current_idx();
                let next = if i == 0 { self.files.len() - 1 } else { i - 1 };
                self.list_state.select(Some(next));
            }
            KeyCode::Down | KeyCode::Char('j') => {
                let i = self.current_idx();
                let next = if i >= self.files.len() - 1 { 0 } else { i + 1 };
                self.list_state.select(Some(next));
            }
            KeyCode::Char('h') => {
                self.diff_scroll = self.diff_scroll.saturating_sub(5);
            }
            KeyCode::Char('l') => {
                if let Some((_, ref diff)) = self.diff_cache {
                    let max_scroll = diff.lines().count().saturating_sub(1) as u16;
                    self.diff_scroll = self.diff_scroll.saturating_add(5).min(max_scroll);
                }
            }
            _ => {}
        }
        false
    }

    fn selected_files(&self) -> Vec<String> {
        self.files
            .iter()
            .enumerate()
            .filter(|(i, _)| self.selected[*i])
            .map(|(_, f)| f.path.clone())
            .collect()
    }
}

pub struct RatatuiSelector;

impl RatatuiSelector {
    pub fn select_files(&self, files: &[FileEntry]) -> Vec<String> {
        let mut app = App::new(files);

        enable_raw_mode().expect("failed to enable raw mode");
        stdout()
            .execute(EnterAlternateScreen)
            .expect("failed to enter alternate screen");
        let mut terminal =
            Terminal::new(CrosstermBackend::new(stdout())).expect("failed to create terminal");

        loop {
            terminal.draw(|frame| app.draw(frame)).expect("failed to draw");

            if let Event::Key(key) = event::read().expect("failed to read event") {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                if app.handle_input(key.code) {
                    break;
                }
            }
        }

        disable_raw_mode().expect("failed to disable raw mode");
        stdout()
            .execute(LeaveAlternateScreen)
            .expect("failed to leave alternate screen");

        app.selected_files()
    }
}
