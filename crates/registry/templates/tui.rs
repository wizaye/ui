use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    layout::{Constraint, Layout},
    style::{Color, Stylize},
    text::Line,
    widgets::{Block, Gauge, List, ListItem, ListState, Paragraph},
};
use std::io;

fn main() -> io::Result<()> {
    ratatui::run(|terminal| {
        let mut tasks = [
            ("Review the prototype", true),
            ("Record the walkthrough", false),
            ("Publish release notes", false),
            ("Invite early users", false),
        ];
        let mut state = ListState::default().with_selected(Some(0));
        let accent = Color::Rgb(155, 136, 255);
        loop {
            terminal.draw(|frame| {
                let [top, progress, body, keys] = Layout::vertical([
                    Constraint::Length(2),
                    Constraint::Length(1),
                    Constraint::Min(1),
                    Constraint::Length(1),
                ])
                .margin(1)
                .areas(frame.area());
                frame.render_widget(
                    Paragraph::new(Line::from(vec![
                        " ◈ ORBIT  ".bold().fg(accent),
                        " /  Product launch".bold(),
                    ])),
                    top,
                );
                let done = tasks.iter().filter(|(_, done)| *done).count();
                frame.render_widget(
                    Gauge::default()
                        .ratio(done as f64 / tasks.len() as f64)
                        .gauge_style(accent)
                        .label(format!("{done} / {} complete", tasks.len())),
                    progress,
                );
                let rows = tasks.iter().map(|(name, done)| {
                    ListItem::new(Line::from(vec![
                        if *done {
                            " ✓  ".green()
                        } else {
                            " ○  ".dark_gray()
                        },
                        (*name).into(),
                    ]))
                });
                let list = List::new(rows)
                    .block(Block::bordered().title(" Tasks ").border_style(accent))
                    .highlight_symbol(" ▸ ")
                    .highlight_style(Color::Cyan);
                frame.render_stateful_widget(list, body, &mut state);
                frame.render_widget(
                    Paragraph::new("↑↓ Move   Space Toggle   Q Quit").cyan(),
                    keys,
                );
            })?;
            let Event::Key(key) = event::read()? else {
                continue;
            };
            if key.kind == KeyEventKind::Release {
                continue;
            }
            if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
                break;
            }
            let index = state.selected().unwrap_or_default();
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => break,
                KeyCode::Up | KeyCode::Char('k') => {
                    state.select(Some((index + tasks.len() - 1) % tasks.len()))
                }
                KeyCode::Down | KeyCode::Char('j') => state.select(Some((index + 1) % tasks.len())),
                KeyCode::Enter | KeyCode::Char(' ') => tasks[index].1 = !tasks[index].1,
                _ => {}
            }
        }
        Ok(())
    })
}
