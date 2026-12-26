use std::io;
use std::time::{Duration, Instant};

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Terminal,
};

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let res = run_boot_screen(&mut terminal);
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    res
}

fn run_boot_screen(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> io::Result<()> {
    let boot_lines = [
        ("RUSTEST SYSTEM INITIALIZING...", Color::Rgb(220, 120, 50)),
        ("", Color::Reset),
        ("Loading kernel................. OK", Color::Green),
        ("Restoring memory............... PARTIAL", Color::Yellow),
        ("Connecting to Rustlands........ FAILED", Color::Red),
        ("Recovering player profile...... OK", Color::Green),
        ("", Color::Reset),
        ("WARNING:", Color::Red),
        ("THE COMPILER IS FRAGMENTED.", Color::Rgb(220, 120, 50)),
        ("", Color::Reset),
        ("WELCOME BACK, INITIATE.", Color::White),
    ];

    let mut shown_lines = 0;
    let mut last_tick = Instant::now();
    let tick_rate = Duration::from_millis(250);

    loop {
        terminal.draw(|f| {
            let area = f.area();
            let bg = Block::default().style(Style::default().bg(Color::Rgb(20, 22, 26)));
            f.render_widget(bg, area);
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Percentage(20),
                    Constraint::Min(15),
                    Constraint::Percentage(20),
                ])
                .split(area);
            let lines: Vec<Line> = boot_lines
                .iter()
                .take(shown_lines)
                .map(|(text, color)| {
                    Line::from(Span::styled(
                        *text,
                        Style::default().fg(*color).add_modifier(Modifier::BOLD),
                    ))
                })
                .collect();
            let mut all_lines = lines;
            if shown_lines >= boot_lines.len() {
                all_lines.push(Line::from(""));
                all_lines.push(Line::from(Span::styled(
                    "[Press any key to continue]",
                    Style::default().fg(Color::DarkGray),
                )));
            }
            let paragraph = Paragraph::new(all_lines)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::Rgb(70, 75, 85)))
                        .title(" BOOT SEQUENCE "),
                )
                .alignment(Alignment::Left);
            f.render_widget(paragraph, chunks[1]);
        })?;
        if shown_lines < boot_lines.len() && last_tick.elapsed() >= tick_rate {
            shown_lines += 1;
            last_tick = Instant::now();
        }
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if shown_lines >= boot_lines.len()
                    || matches!(
                        key.code,
                        KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Char('q')
                    )
                {
                    break;
                }
            }
        }
    }
    Ok(())
}
