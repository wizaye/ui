use crate::Result;
use std::{
    env,
    io::{self, IsTerminal, Write},
    path::Path,
};

const CHOICES: [(&str, &str); 5] = [
    (
        "single-window",
        "Project dashboard with a sidebar and checklist",
    ),
    (
        "multi-window",
        "Dashboard with detachable, synchronized projects",
    ),
    ("tui", "Terminal task board with keyboard navigation"),
    ("minimal", "One window and a blank canvas"),
    ("counter", "Interactive buttons and a click counter"),
];

fn paint(text: &str, color: &str) -> String {
    if interactive() {
        format!("\x1b[{color}m{text}\x1b[0m")
    } else {
        text.to_owned()
    }
}

fn prompt(label: &str) -> Result<String> {
    print!("  {}  {label} ", paint("◆", "95"));
    io::stdout().flush()?;
    let mut answer = String::new();
    if io::stdin().read_line(&mut answer)? == 0 {
        return Err("cancelled before creating a project".into());
    }
    Ok(answer.trim().to_owned())
}

fn plain_picker() -> Result<(String, &'static str)> {
    println!("\n  {}   Create an app\n", paint("◈  GPUI UI", "1;95"));
    let name = prompt("Project name (my-app)")?;
    println!();
    for (i, (template, description)) in CHOICES.iter().enumerate() {
        println!(
            "  {}  {:<16} {}",
            paint(&(i + 1).to_string(), "95"),
            template,
            paint(description, "90")
        );
    }
    println!();
    loop {
        let choice = prompt("Template (1)")?;
        if let Some((template, _)) = CHOICES.iter().enumerate().find_map(|(i, entry)| {
            (choice == entry.0 || choice == (i + 1).to_string() || (choice.is_empty() && i == 0))
                .then_some(entry)
        }) {
            return Ok((
                if name.is_empty() {
                    "my-app".into()
                } else {
                    name
                },
                template,
            ));
        }
        println!("     Choose a number from 1 to 5 or enter a template name.");
    }
}

pub fn created(root: &Path, name: &str, template: &str) {
    let path = root.display().to_string();
    println!(
        "\n  {}   {}  ·  {template}",
        paint("◈  GPUI UI", "1;95"),
        paint(name, "1")
    );
    println!("  {}", "─".repeat(44));
    let files = if template == "tui" {
        "Wrote src/main.rs with Ratatui and Crossterm"
    } else {
        "Wrote src/main.rs and src/view.rs"
    };
    for line in ["Created Cargo package", files] {
        println!("  {}  {line}", paint("✓", "92"));
    }
    if template.ends_with("-window") {
        println!(
            "  {}  Installed Workspace, Project Summary and Task List",
            paint("✓", "92")
        );
    }
    if template == "multi-window" {
        println!(
            "  {}  Added window management in src/windows.rs",
            paint("✓", "92")
        );
    }
    println!("\n  {}\n", paint("Run your app", "1"));
    let dir = if path == name {
        path
    } else {
        format!("{path:?}")
    };
    println!(
        "    {}\n    {}\n",
        paint(&format!("cd {dir}"), "96"),
        paint("cargo run", "96")
    );
    if template == "multi-window" {
        println!("  Select a project and click Open window to detach it.\n");
    }
}

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, List, ListItem, ListState, Paragraph},
};
use std::{sync::mpsc, thread, time::Duration};

const BANNER: [&str; 3] = [
    "╭──╮ ╭──╮ ╷  ╷ ╶┬╴   ╷  ╷ ╶┬╴",
    "│ ╶╮ ├──╯ │  │  │    │  │  │ ",
    "╰──╯ ╵    ╰──╯ ╶┴╴   ╰──╯ ╶┴╴",
];

fn interactive() -> bool {
    io::stdout().is_terminal()
        && env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
        && env::var("TERM").as_deref() != Ok("dumb")
}

pub fn header() {
    if interactive() {
        println!();
        for (row, color) in BANNER.iter().zip(["1;96", "1;94", "1;95"]) {
            println!("  {}", paint(row, color));
        }
        println!();
    }
}

pub fn choose() -> Result<Option<(String, &'static str)>> {
    if !interactive() || !io::stdin().is_terminal() {
        return plain_picker().map(Some);
    }
    let mut terminal = ratatui::try_init()?;
    let answer = wizard(&mut terminal);
    ratatui::try_restore()?;
    answer
}

fn wizard(terminal: &mut ratatui::DefaultTerminal) -> Result<Option<(String, &'static str)>> {
    let mut name = String::new();
    let mut selected = 0;
    let mut picking = false;
    let mut error = "";
    loop {
        terminal.draw(|frame| {
            let area = frame.area();
            let w = area.width.min(76);
            let h = area.height.min(22);
            let bounds = Rect::new((area.width - w) / 2, (area.height - h) / 2, w, h);
            let [head, title, input, options, description, footer] = Layout::vertical([
                Constraint::Length(if h >= 19 { 4 } else { 1 }),
                Constraint::Length(1),
                Constraint::Length(3),
                Constraint::Min(1),
                Constraint::Length(if h >= 16 { 2 } else { 1 }),
                Constraint::Length(1),
            ])
            .horizontal_margin(1)
            .areas(bounds);
            let accent = Color::Rgb(171, 145, 255);
            let cyan = Color::Rgb(81, 220, 226);
            if h >= 19 {
                let lines: Vec<_> = BANNER
                    .iter()
                    .zip([cyan, Color::LightBlue, accent])
                    .map(|(row, c)| Line::from((*row).bold().fg(c)))
                    .collect();
                frame.render_widget(Paragraph::new(lines), head);
            } else {
                frame.render_widget(Paragraph::new("◈ GPUI UI").bold().fg(cyan), head);
            }
            frame.render_widget(
                Paragraph::new(Line::from(vec![
                    if picking {
                        " 2 / 2 ".black().bg(accent)
                    } else {
                        " 1 / 2 ".black().bg(cyan)
                    },
                    "  Create a project".bold(),
                ])),
                title,
            );
            let border = |caption, color| {
                Block::bordered()
                    .border_type(BorderType::Rounded)
                    .border_style(color)
                    .title(caption)
            };
            let value = if name.is_empty() {
                "my-app".dark_gray()
            } else {
                name.as_str().bold()
            };
            frame.render_widget(
                Paragraph::new(value).block(border(
                    " Project name ",
                    if picking { Color::DarkGray } else { cyan },
                )),
                input,
            );
            if !picking && input.width > 2 {
                frame.set_cursor_position((
                    input.x + 1 + (name.len() as u16).min(input.width - 3),
                    input.y + 1,
                ));
            }
            let rows = CHOICES.iter().enumerate().map(|(i, (key, desc))| {
                let mut line = vec![
                    format!(" {}  ", i + 1).fg(accent),
                    format!("{key:<16}").bold(),
                ];
                if w >= 73 {
                    line.push((*desc).into());
                }
                ListItem::new(Line::from(line))
            });
            let list = List::new(rows)
                .block(border(
                    " Starter ",
                    if picking { accent } else { Color::DarkGray },
                ))
                .highlight_symbol(" ▸ ")
                .highlight_style(Style::new().bg(Color::Rgb(48, 39, 79)).fg(Color::White));
            frame.render_stateful_widget(
                list,
                options,
                &mut ListState::default().with_selected(Some(selected)),
            );
            let hint = if !error.is_empty() {
                error.red()
            } else if w < 73 {
                CHOICES[selected].1.fg(cyan)
            } else {
                format!(
                    "  gpui-ui new {} --template {}",
                    if name.is_empty() { "my-app" } else { &name },
                    CHOICES[selected].0
                )
                .fg(cyan)
            };
            frame.render_widget(Paragraph::new(hint), description);
            let keys = if picking {
                "↑↓ Select   Enter Create   Tab Edit name   Esc Cancel"
            } else {
                "Enter Choose starter   Esc Cancel"
            };
            frame.render_widget(Paragraph::new(keys).fg(accent), footer);
        })?;
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        if key.code == KeyCode::Esc
            || (key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
        {
            return Ok(None);
        }
        error = "";
        match key.code {
            KeyCode::Enter if picking => {
                return Ok(Some((
                    if name.is_empty() {
                        "my-app".to_owned()
                    } else {
                        name
                    },
                    CHOICES[selected].0,
                )));
            }
            KeyCode::Tab | KeyCode::BackTab | KeyCode::Enter => picking = !picking,
            KeyCode::Up if picking => selected = (selected + CHOICES.len() - 1) % CHOICES.len(),
            KeyCode::Down if picking => selected = (selected + 1) % CHOICES.len(),
            KeyCode::Char(c @ '1'..='5') if picking => selected = (c as usize) - ('1' as usize),
            KeyCode::Backspace if !picking => {
                name.pop();
            }
            KeyCode::Char(c) if !picking => {
                if (c.is_ascii_alphabetic()
                    || (!name.is_empty() && (c.is_ascii_digit() || c == '-' || c == '_')))
                    && name.len() < 64
                {
                    name.push(c);
                } else {
                    error = "Start with a letter. Use letters, numbers, - or _ (64 max).";
                }
            }
            _ => {}
        }
    }
}

/// Animate only while real filesystem work is outstanding. Dropping the
/// sender also clears the status line on early returns and errors.
pub struct Progress {
    sender: Option<mpsc::Sender<&'static str>>,
    renderer: Option<thread::JoinHandle<()>>,
}

impl Progress {
    pub fn start(mut label: &'static str) -> Self {
        if !interactive() || !io::stderr().is_terminal() {
            return Self {
                sender: None,
                renderer: None,
            };
        }
        let (sender, events) = mpsc::channel();
        let renderer = thread::spawn(move || {
            for frame in "⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏".chars().cycle() {
                eprint!("\r\x1b[2K  \x1b[96m{frame}\x1b[0m  {label}");
                match events.recv_timeout(Duration::from_millis(80)) {
                    Ok(next) => label = next,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
            eprint!("\r\x1b[2K");
        });
        Self {
            sender: Some(sender),
            renderer: Some(renderer),
        }
    }
    pub fn stage(&mut self, label: &'static str) {
        if let Some(sender) = &self.sender {
            let _ = sender.send(label);
        }
    }
}
impl Drop for Progress {
    fn drop(&mut self) {
        self.sender.take();
        if let Some(renderer) = self.renderer.take() {
            let _ = renderer.join();
        }
    }
}

pub fn group(label: &str, names: &[&str]) {
    if !interactive() {
        println!("{label}: {}", names.join(", "));
        return;
    }
    println!(
        "  {}  {}",
        paint(label, "1;96"),
        paint(&names.len().to_string(), "90")
    );
    let width = names.iter().map(|s| s.len()).max().unwrap_or(0) + 3;
    let columns =
        usize::from(crossterm::terminal::size().unwrap_or((80, 24)).0).saturating_sub(4) / width;
    for row in names.chunks(columns.max(1)) {
        print!("    ");
        for name in row {
            print!("{name:width$}");
        }
        println!();
    }
    println!();
}

pub fn success(message: impl std::fmt::Display) {
    if interactive() {
        print!("  {}  ", paint("✓", "92"));
    }
    println!("{message}");
}
