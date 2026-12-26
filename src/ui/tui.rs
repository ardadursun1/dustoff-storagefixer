use std::collections::HashSet;
use std::io::{self, Stdout};
use std::panic;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, SystemTime};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use humansize::{format_size, BINARY};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Clear, Paragraph, Row, Table, TableState, Wrap};
use ratatui::{Frame, Terminal};

use dustoff_storagefixer::core::cleaner;
use dustoff_storagefixer::core::scanner;
use dustoff_storagefixer::core::types::{
    ArtifactItem, DeleteMode, DeleteReport, Ecosystem, ScanErrorEntry, ScanOptions, ScanReport,
};

const SPINNER_FRAMES: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
const POLL_INTERVAL: Duration = Duration::from_millis(80);
const MAX_FAILED_ITEMS_DISPLAY: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    SizeDesc,
    DateOldest,
}

impl SortOrder {
    pub fn toggle(self) -> Self {
        match self {
            Self::SizeDesc => Self::DateOldest,
            Self::DateOldest => Self::SizeDesc,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::SizeDesc => "Size ↓",
            Self::DateOldest => "Date ↑",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanStatus {
    Scanning,
    Done,
    Failed(String),
}

#[derive(Debug)]
pub enum AppModal {
    None,
    ConfirmDelete,
    Deleting,
    DeleteResult(DeleteReport),
}

#[derive(Debug)]
pub enum WorkerMessage {
    ItemFound(ArtifactItem),
    ScanFinished(Result<ScanReport, String>),
    DeleteFinished(DeleteReport),
}

#[derive(Debug)]
pub enum Action {
    None,
    StartDelete(Vec<ArtifactItem>),
    Quit,
}

pub struct App {
    pub root: PathBuf,
    pub delete_mode: DeleteMode,
    pub include_system_caches: bool,
    pub scan_status: ScanStatus,
    pub items: Vec<ArtifactItem>,
    pub scan_errors: Vec<ScanErrorEntry>,
    pub selected: HashSet<PathBuf>,
    pub table_state: TableState,
    pub sort_order: SortOrder,
    pub modal: AppModal,
    pub spinner_tick: usize,
    pub should_quit: bool,
}

impl App {
    pub fn new(root: PathBuf, delete_mode: DeleteMode) -> Self {
        Self {
            root,
            delete_mode,
            include_system_caches: false,
            scan_status: ScanStatus::Scanning,
            items: Vec::new(),
            scan_errors: Vec::new(),
            selected: HashSet::new(),
            table_state: TableState::default(),
            sort_order: SortOrder::SizeDesc,
            modal: AppModal::None,
            spinner_tick: 0,
            should_quit: false,
        }
    }

    pub fn total_size(&self) -> u64 {
        self.items
            .iter()
            .map(|item| item.size_bytes)
            .fold(0u64, u64::saturating_add)
    }

    pub fn selected_size(&self) -> u64 {
        self.items
            .iter()
            .filter(|item| self.selected.contains(&item.path))
            .map(|item| item.size_bytes)
            .fold(0u64, u64::saturating_add)
    }

    pub fn selected_count(&self) -> usize {
        self.items
            .iter()
            .filter(|item| self.selected.contains(&item.path))
            .count()
    }

    pub fn sort_items(&mut self) {
        let current_path = self
            .table_state
            .selected()
            .and_then(|idx| self.items.get(idx))
            .map(|item| item.path.clone());

        match self.sort_order {
            SortOrder::SizeDesc => {
                self.items.sort_by(|a, b| {
                    b.size_bytes
                        .cmp(&a.size_bytes)
                        .then_with(|| a.path.cmp(&b.path))
                });
            }
            SortOrder::DateOldest => {
                self.items.sort_by(|a, b| {
                    a.last_modified
                        .cmp(&b.last_modified)
                        .then_with(|| b.size_bytes.cmp(&a.size_bytes))
                        .then_with(|| a.path.cmp(&b.path))
                });
            }
        }

        if let Some(path) = current_path {
            if let Some(pos) = self.items.iter().position(|item| item.path == path) {
                self.table_state.select(Some(pos));
                return;
            }
        }
        self.clamp_cursor();
    }

    fn clamp_cursor(&mut self) {
        if self.items.is_empty() {
            self.table_state.select(None);
        } else {
            let next = self
                .table_state
                .selected()
                .map(|idx| idx.min(self.items.len() - 1))
                .unwrap_or(0);
            self.table_state.select(Some(next));
        }
    }

    pub fn handle_worker_message(&mut self, msg: WorkerMessage) {
        match msg {
            WorkerMessage::ItemFound(item) => {
                if !self.items.iter().any(|existing| existing.path == item.path) {
                    self.items.push(item);
                    self.sort_items();
                    if self.table_state.selected().is_none() {
                        self.table_state.select(Some(0));
                    }
                }
            }
            WorkerMessage::ScanFinished(Ok(report)) => {
                self.items = report.items;
                self.scan_errors = report.errors;
                self.scan_status = ScanStatus::Done;
                let existing_paths: HashSet<&PathBuf> =
                    self.items.iter().map(|item| &item.path).collect();
                self.selected.retain(|path| existing_paths.contains(path));
                self.sort_items();
            }
            WorkerMessage::ScanFinished(Err(err)) => {
                self.scan_status = ScanStatus::Failed(err);
            }
            WorkerMessage::DeleteFinished(report) => {
                let deleted_paths: HashSet<PathBuf> = report
                    .deleted_items
                    .iter()
                    .map(|item| item.path.clone())
                    .collect();
                self.items
                    .retain(|item| !deleted_paths.contains(&item.path));
                self.selected.retain(|path| !deleted_paths.contains(path));
                self.clamp_cursor();
                self.modal = AppModal::DeleteResult(report);
            }
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Action {
        if key.kind != KeyEventKind::Press {
            return Action::None;
        }

        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.should_quit = true;
            return Action::Quit;
        }

        match &self.modal {
            AppModal::ConfirmDelete => match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                    let targets: Vec<ArtifactItem> = self
                        .items
                        .iter()
                        .filter(|item| self.selected.contains(&item.path))
                        .cloned()
                        .collect();
                    if targets.is_empty() {
                        self.modal = AppModal::None;
                        Action::None
                    } else {
                        self.modal = AppModal::Deleting;
                        Action::StartDelete(targets)
                    }
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    self.modal = AppModal::None;
                    Action::None
                }
                _ => Action::None,
            },
            AppModal::Deleting => Action::None,
            AppModal::DeleteResult(_) => match key.code {
                KeyCode::Enter | KeyCode::Esc | KeyCode::Char(' ') | KeyCode::Char('q') => {
                    self.modal = AppModal::None;
                    Action::None
                }
                _ => Action::None,
            },
            AppModal::None => match key.code {
                KeyCode::Char('q') | KeyCode::Esc => {
                    self.should_quit = true;
                    Action::Quit
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    self.move_down();
                    Action::None
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    self.move_up();
                    Action::None
                }
                KeyCode::Char(' ') => {
                    self.toggle_current_selection();
                    Action::None
                }
                KeyCode::Char('a') => {
                    self.toggle_select_all();
                    Action::None
                }
                KeyCode::Char('s') => {
                    self.sort_order = self.sort_order.toggle();
                    self.sort_items();
                    Action::None
                }
                KeyCode::Char('d') => {
                    if self.selected_count() > 0 {
                        self.modal = AppModal::ConfirmDelete;
                    }
                    Action::None
                }
                _ => Action::None,
            },
        }
    }

    fn move_down(&mut self) {
        if self.items.is_empty() {
            return;
        }
        let next = match self.table_state.selected() {
            Some(idx) => (idx + 1).min(self.items.len() - 1),
            None => 0,
        };
        self.table_state.select(Some(next));
    }

    fn move_up(&mut self) {
        if self.items.is_empty() {
            return;
        }
        let next = match self.table_state.selected() {
            Some(idx) => idx.saturating_sub(1),
            None => 0,
        };
        self.table_state.select(Some(next));
    }

    fn toggle_current_selection(&mut self) {
        let Some(idx) = self.table_state.selected() else {
            return;
        };
        let Some(item) = self.items.get(idx) else {
            return;
        };
        if !self.selected.remove(&item.path) {
            self.selected.insert(item.path.clone());
        }
    }

    fn toggle_select_all(&mut self) {
        if self.items.is_empty() {
            return;
        }
        if self.selected_count() == self.items.len() {
            self.selected.clear();
        } else {
            self.selected = self.items.iter().map(|item| item.path.clone()).collect();
        }
    }
}

pub fn format_age(modified: SystemTime, now: SystemTime) -> String {
    let elapsed = now.duration_since(modified).unwrap_or(Duration::ZERO);
    let secs = elapsed.as_secs();
    if secs < 60 {
        "just now".to_string()
    } else if secs < 3_600 {
        format!("{}m ago", secs / 60)
    } else if secs < 86_400 {
        format!("{}h ago", secs / 3_600)
    } else if secs < 86_400 * 30 {
        format!("{}d ago", secs / 86_400)
    } else if secs < 86_400 * 365 {
        format!("{}mo ago", secs / (86_400 * 30))
    } else {
        format!("{}y ago", secs / (86_400 * 365))
    }
}

struct TerminalGuard {
    restored: bool,
}

impl TerminalGuard {
    fn enter() -> io::Result<Terminal<CrosstermBackend<Stdout>>> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        if let Err(err) = execute!(stdout, EnterAlternateScreen) {
            let _ = disable_raw_mode();
            return Err(err);
        }
        let backend = CrosstermBackend::new(stdout);
        match Terminal::new(backend) {
            Ok(terminal) => Ok(terminal),
            Err(err) => {
                restore_terminal();
                Err(err)
            }
        }
    }

    fn restore(&mut self) {
        if !self.restored {
            restore_terminal();
            self.restored = true;
        }
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        self.restore();
    }
}

fn restore_terminal() {
    let _ = disable_raw_mode();
    let mut stdout = io::stdout();
    let _ = execute!(stdout, LeaveAlternateScreen);
    let _ = crossterm::execute!(stdout, crossterm::cursor::Show);
}

fn install_panic_hook() {
    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        restore_terminal();
        original_hook(panic_info);
    }));
}

pub fn run(root: PathBuf, options: ScanOptions, delete_mode: DeleteMode) -> io::Result<()> {
    install_panic_hook();
    let mut terminal = TerminalGuard::enter()?;
    let mut guard = TerminalGuard { restored: false };

    let (tx, rx) = mpsc::channel::<WorkerMessage>();

    let include_system_caches = options.include_system_caches;
    let custom_rules = options.custom_rules.clone();

    let scan_root = root.clone();
    let scan_tx = tx.clone();
    thread::spawn(move || {
        let result = scanner::scan_with_progress(&scan_root, &options, |item| {
            let _ = scan_tx.send(WorkerMessage::ItemFound(item.clone()));
        })
        .map_err(|err| err.to_string());
        let _ = scan_tx.send(WorkerMessage::ScanFinished(result));
    });

    let mut app = App::new(root, delete_mode);
    app.include_system_caches = include_system_caches;
    let mut draw_result = Ok(());

    while !app.should_quit {
        while let Ok(msg) = rx.try_recv() {
            app.handle_worker_message(msg);
        }

        if let Err(err) = terminal.draw(|frame| render(frame, &mut app)) {
            draw_result = Err(err);
            break;
        }

        if event::poll(POLL_INTERVAL)? {
            if let Event::Key(key) = event::read()? {
                if let Action::StartDelete(items) = app.handle_key(key) {
                    let del_tx = tx.clone();
                    let rules_for_delete = custom_rules.clone();
                    thread::spawn(move || {
                        let report = cleaner::clean_artifacts_with_rules(
                            &items,
                            delete_mode,
                            &rules_for_delete,
                        );
                        let _ = del_tx.send(WorkerMessage::DeleteFinished(report));
                    });
                }
            }
        }

        if matches!(app.scan_status, ScanStatus::Scanning)
            || matches!(app.modal, AppModal::Deleting)
        {
            app.spinner_tick = app.spinner_tick.wrapping_add(1);
        }
    }

    guard.restore();
    draw_result
}

fn render(frame: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
        ])
        .split(frame.area());

    render_header(frame, chunks[0], app);
    render_table(frame, chunks[1], app);
    render_footer(frame, chunks[2], app);

    match &app.modal {
        AppModal::None => {}
        AppModal::ConfirmDelete => render_confirm_modal(frame, app),
        AppModal::Deleting => render_deleting_modal(frame, app),
        AppModal::DeleteResult(report) => render_result_modal(frame, report),
    }
}

fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let spinner = SPINNER_FRAMES[app.spinner_tick % SPINNER_FRAMES.len()];
    let status_span = match &app.scan_status {
        ScanStatus::Scanning => Span::styled(
            format!("{spinner} Scanning"),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        ScanStatus::Done => Span::styled(
            "✓ Scan complete",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ),
        ScanStatus::Failed(_) => Span::styled(
            "✗ Scan failed",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        ),
    };

    let total_size = format_size(app.total_size(), BINARY);
    let sel_size = format_size(app.selected_size(), BINARY);
    let err_part = if app.scan_errors.is_empty() {
        String::new()
    } else {
        format!("  |  {} skipped", app.scan_errors.len())
    };
    let sys_part = if app.include_system_caches {
        "  |  +SysCache"
    } else {
        ""
    };

    let line = Line::from(vec![
        Span::styled(
            " dustoff ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("│ "),
        status_span,
        Span::raw(format!(
            "  |  {} item(s)  |  Total: {}  |  Selected: {} ({})  |  Sort: {}{}{}",
            app.items.len(),
            total_size,
            app.selected_count(),
            sel_size,
            app.sort_order.label(),
            sys_part,
            err_part,
        )),
    ]);

    let title = format!(" {} ", app.root.display());
    let header = Paragraph::new(line)
        .block(Block::default().borders(Borders::ALL).title(title))
        .wrap(Wrap { trim: true });
    frame.render_widget(header, area);
}

fn render_table(frame: &mut Frame, area: Rect, app: &mut App) {
    let now = SystemTime::now();

    if let ScanStatus::Failed(err) = &app.scan_status {
        let error_box = Paragraph::new(err.as_str())
            .style(Style::default().fg(Color::Red))
            .block(Block::default().borders(Borders::ALL).title(" Error "))
            .wrap(Wrap { trim: false });
        frame.render_widget(error_box, area);
        return;
    }

    if app.items.is_empty() {
        let message = match app.scan_status {
            ScanStatus::Scanning => "Searching for cleanable artifacts...",
            ScanStatus::Done => "No matching artifacts found.",
            ScanStatus::Failed(_) => "",
        };
        let empty = Paragraph::new(message)
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL).title(" Artifacts "));
        frame.render_widget(empty, area);
        return;
    }

    let header = Row::new(vec![
        Cell::from("Sel"),
        Cell::from("Ecosystem"),
        Cell::from("Size"),
        Cell::from("Modified"),
        Cell::from("Path"),
    ])
    .style(
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )
    .bottom_margin(0);

    let rows: Vec<Row> =
        app.items
            .iter()
            .map(|item| {
                let is_selected = app.selected.contains(&item.path);
                let marker = if is_selected { "[x]" } else { "[ ]" };
                let row_style = if is_selected {
                    Style::default().fg(Color::Yellow)
                } else {
                    Style::default()
                };
                let ecosystem_cell = match item.ecosystem {
                    Ecosystem::SystemCache => Cell::from("[SysCache]").style(
                        Style::default()
                            .fg(Color::Magenta)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Ecosystem::Custom => Cell::from(item.ecosystem.to_string())
                        .style(Style::default().fg(Color::Cyan)),
                    _ => Cell::from(item.ecosystem.to_string()),
                };
                Row::new(vec![
                    Cell::from(marker),
                    ecosystem_cell,
                    Cell::from(format_size(item.size_bytes, BINARY)),
                    Cell::from(format_age(item.last_modified, now)),
                    Cell::from(item.path.display().to_string()),
                ])
                .style(row_style)
            })
            .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(5),
            Constraint::Length(11),
            Constraint::Length(12),
            Constraint::Length(10),
            Constraint::Min(20),
        ],
    )
    .header(header)
    .block(Block::default().borders(Borders::ALL).title(" Artifacts "))
    .row_highlight_style(
        Style::default()
            .bg(Color::DarkGray)
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    );

    frame.render_stateful_widget(table, area, &mut app.table_state);
}

fn render_footer(frame: &mut Frame, area: Rect, app: &App) {
    let mode_span = match app.delete_mode {
        DeleteMode::Trash => Span::styled(
            "Mode: Trash",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ),
        DeleteMode::Permanent => Span::styled(
            "Mode: PERMANENT",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        ),
        DeleteMode::DryRun => Span::styled(
            "Mode: DryRun",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
    };

    let help = Line::from(vec![
        Span::raw(
            " ↑/↓ or j/k: Move  |  Space: Select  |  a: All  |  s: Sort  |  d: Delete  |  q/Esc: Quit  |  ",
        ),
        mode_span,
    ]);

    let footer = Paragraph::new(help)
        .block(Block::default().borders(Borders::ALL))
        .wrap(Wrap { trim: true });
    frame.render_widget(footer, area);
}

fn render_confirm_modal(frame: &mut Frame, app: &App) {
    let area = centered_rect(64, 32, frame.area());
    frame.render_widget(Clear, area);

    let count = app.selected_count();
    let size = format_size(app.selected_size(), BINARY);
    let (action_label, border_color) = match app.delete_mode {
        DeleteMode::Trash => ("move to OS Trash", Color::Yellow),
        DeleteMode::Permanent => ("PERMANENTLY DELETE (irreversible!)", Color::Red),
        DeleteMode::DryRun => ("dry-run", Color::Cyan),
    };

    let lines = vec![
        Line::from(""),
        Line::from(format!(
            "About to {action_label} {count} artifact(s) ({size})."
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "[y / Enter]",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Confirm    "),
            Span::styled(
                "[n / Esc]",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Cancel"),
        ]),
    ];

    let modal = Paragraph::new(lines)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(border_color))
                .title(" Confirm Deletion "),
        )
        .wrap(Wrap { trim: true });
    frame.render_widget(modal, area);
}

fn render_deleting_modal(frame: &mut Frame, app: &App) {
    let area = centered_rect(48, 22, frame.area());
    frame.render_widget(Clear, area);

    let spinner = SPINNER_FRAMES[app.spinner_tick % SPINNER_FRAMES.len()];
    let text = vec![
        Line::from(""),
        Line::from(Span::styled(
            format!("{spinner} Cleaning selected artifacts..."),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )),
    ];

    let modal = Paragraph::new(text).alignment(Alignment::Center).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Yellow))
            .title(" Deleting "),
    );
    frame.render_widget(modal, area);
}

fn render_result_modal(frame: &mut Frame, report: &DeleteReport) {
    let height_pct = if report.failed_items.is_empty() {
        32
    } else {
        56
    };
    let area = centered_rect(72, height_pct, frame.area());
    frame.render_widget(Clear, area);

    let mut lines = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("Deleted: ", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled(
                format!("{} item(s)", report.deleted_items.len()),
                Style::default().fg(Color::Green),
            ),
            Span::raw("   |   "),
            Span::styled("Reclaimed: ", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled(
                format_size(report.reclaimed_bytes, BINARY),
                Style::default().fg(Color::Cyan),
            ),
        ]),
    ];

    if !report.failed_items.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            format!("Failed ({}):", report.failed_items.len()),
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )));
        for failed in report.failed_items.iter().take(MAX_FAILED_ITEMS_DISPLAY) {
            lines.push(Line::from(Span::styled(
                format!("  • {}: {}", failed.path.display(), failed.reason),
                Style::default().fg(Color::Red),
            )));
        }
        if report.failed_items.len() > MAX_FAILED_ITEMS_DISPLAY {
            lines.push(Line::from(format!(
                "  ... and {} more",
                report.failed_items.len() - MAX_FAILED_ITEMS_DISPLAY
            )));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Press Enter, Esc, or Space to continue",
        Style::default().fg(Color::Gray),
    )));

    let border_color = if report.failed_items.is_empty() {
        Color::Green
    } else {
        Color::Yellow
    };

    let modal = Paragraph::new(lines)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(border_color))
                .title(" Delete Report "),
        )
        .wrap(Wrap { trim: true });
    frame.render_widget(modal, area);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}

#[cfg(test)]
mod tests {
    use super::*;
    use dustoff_storagefixer::core::types::{Ecosystem, FailedItem};

    fn sample_item(path: &str, size_bytes: u64, age_secs: u64) -> ArtifactItem {
        ArtifactItem {
            path: PathBuf::from(path),
            project_root: PathBuf::from("/workspace"),
            ecosystem: Ecosystem::Rust,
            size_bytes,
            file_count: 10,
            last_modified: SystemTime::UNIX_EPOCH + Duration::from_secs(age_secs),
        }
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn seeded_app() -> App {
        let mut app = App::new(PathBuf::from("/workspace"), DeleteMode::Trash);
        let items = vec![
            sample_item("/workspace/a/target", 100, 300),
            sample_item("/workspace/b/target", 500, 100),
            sample_item("/workspace/c/target", 250, 200),
        ];
        app.handle_worker_message(WorkerMessage::ScanFinished(Ok(ScanReport {
            items,
            total_size_bytes: 850,
            errors: Vec::new(),
        })));
        app
    }

    #[test]
    fn navigation_clamps_within_bounds() {
        let mut app = seeded_app();
        assert_eq!(app.table_state.selected(), Some(0));

        app.handle_key(key(KeyCode::Up));
        assert_eq!(app.table_state.selected(), Some(0));

        app.handle_key(key(KeyCode::Char('j')));
        assert_eq!(app.table_state.selected(), Some(1));

        app.handle_key(key(KeyCode::Down));
        assert_eq!(app.table_state.selected(), Some(2));

        app.handle_key(key(KeyCode::Down));
        assert_eq!(app.table_state.selected(), Some(2));

        app.handle_key(key(KeyCode::Char('k')));
        assert_eq!(app.table_state.selected(), Some(1));
    }

    #[test]
    fn space_and_a_toggle_selection() {
        let mut app = seeded_app();
        assert_eq!(app.selected_count(), 0);

        app.handle_key(key(KeyCode::Char(' ')));
        assert_eq!(app.selected_count(), 1);
        assert_eq!(app.selected_size(), 500);

        app.handle_key(key(KeyCode::Char(' ')));
        assert_eq!(app.selected_count(), 0);

        app.handle_key(key(KeyCode::Char('a')));
        assert_eq!(app.selected_count(), 3);
        assert_eq!(app.selected_size(), 850);

        app.handle_key(key(KeyCode::Char('a')));
        assert_eq!(app.selected_count(), 0);
    }

    #[test]
    fn sort_toggle_reorders_items_and_preserves_selection() {
        let mut app = seeded_app();
        // Default: SizeDesc => b (500), c (250), a (100)
        assert_eq!(app.sort_order, SortOrder::SizeDesc);
        assert_eq!(app.items[0].path, PathBuf::from("/workspace/b/target"));

        // Select b (500)
        app.handle_key(key(KeyCode::Char(' ')));
        assert!(app.selected.contains(&PathBuf::from("/workspace/b/target")));

        // Toggle to DateOldest => b (100), c (200), a (300)
        app.handle_key(key(KeyCode::Char('s')));
        assert_eq!(app.sort_order, SortOrder::DateOldest);
        assert_eq!(app.items[0].path, PathBuf::from("/workspace/b/target"));
        assert_eq!(app.items[1].path, PathBuf::from("/workspace/c/target"));
        assert_eq!(app.items[2].path, PathBuf::from("/workspace/a/target"));
        assert!(app.selected.contains(&PathBuf::from("/workspace/b/target")));
    }

    #[test]
    fn delete_modal_transitions_and_cancel_confirm() {
        let mut app = seeded_app();

        // Ignored when nothing selected
        app.handle_key(key(KeyCode::Char('d')));
        assert!(matches!(app.modal, AppModal::None));

        // Select first item and open confirmation
        app.handle_key(key(KeyCode::Char(' ')));
        app.handle_key(key(KeyCode::Char('d')));
        assert!(matches!(app.modal, AppModal::ConfirmDelete));

        // Cancel with Esc
        app.handle_key(key(KeyCode::Esc));
        assert!(matches!(app.modal, AppModal::None));

        // Open again and cancel with 'n'
        app.handle_key(key(KeyCode::Char('d')));
        app.handle_key(key(KeyCode::Char('n')));
        assert!(matches!(app.modal, AppModal::None));

        // Open again and confirm with 'y'
        app.handle_key(key(KeyCode::Char('d')));
        let action = app.handle_key(key(KeyCode::Char('y')));
        assert!(matches!(app.modal, AppModal::Deleting));
        match action {
            Action::StartDelete(targets) => {
                assert_eq!(targets.len(), 1);
                assert_eq!(targets[0].path, PathBuf::from("/workspace/b/target"));
            }
            _ => panic!("expected StartDelete action"),
        }
    }

    #[test]
    fn delete_finished_removes_deleted_items_and_opens_result() {
        let mut app = seeded_app();
        let deleted = app.items[0].clone();
        app.selected.insert(deleted.path.clone());

        let report = DeleteReport {
            mode: DeleteMode::Trash,
            deleted_items: vec![deleted.clone()],
            failed_items: vec![FailedItem {
                path: PathBuf::from("/workspace/x/target"),
                reason: "Permission denied".to_string(),
            }],
            reclaimed_bytes: deleted.size_bytes,
        };
        app.handle_worker_message(WorkerMessage::DeleteFinished(report));

        assert!(matches!(app.modal, AppModal::DeleteResult(_)));
        assert_eq!(app.items.len(), 2);
        assert!(!app.items.iter().any(|i| i.path == deleted.path));
        assert!(!app.selected.contains(&deleted.path));

        // Dismiss result modal
        app.handle_key(key(KeyCode::Enter));
        assert!(matches!(app.modal, AppModal::None));
    }

    #[test]
    fn ignores_key_release_events() {
        let mut app = seeded_app();
        let release = KeyEvent::new_with_kind(
            KeyCode::Char(' '),
            KeyModifiers::NONE,
            KeyEventKind::Release,
        );
        app.handle_key(release);
        assert_eq!(app.selected_count(), 0);
    }

    #[test]
    fn formats_relative_ages() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(100_000_000);
        assert_eq!(format_age(now - Duration::from_secs(10), now), "just now");
        assert_eq!(format_age(now - Duration::from_secs(180), now), "3m ago");
        assert_eq!(format_age(now - Duration::from_secs(7_200), now), "2h ago");
        assert_eq!(
            format_age(now - Duration::from_secs(12 * 86_400), now),
            "12d ago"
        );
        assert_eq!(
            format_age(now - Duration::from_secs(65 * 86_400), now),
            "2mo ago"
        );
        assert_eq!(
            format_age(now - Duration::from_secs(400 * 86_400), now),
            "1y ago"
        );
    }
}
