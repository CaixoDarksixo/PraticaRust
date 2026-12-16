#[allow(warnings)]

use std::fmt;
use color_eyre::Result;
use crossterm::event;
use jiff::ZonedDateTime;
use jiff::civil::date;
use ratatui::DefaultTerminal;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect, Direction};
use ratatui::style::{Style, Stylize, Color};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph};
use ratatui::widgets::calendar::{CalendarEventStore, Monthly};

fn main() -> Result<()>{
    color_eyre::install()?;
    ratatui::run(|terminal| {
        loop {
            terminal.draw(render)?;
            if event::read()?.is_key_press() {
                break Ok(());
            }
        }
    })
}

fn render(frame: &mut Frame) {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .margin(0)
        .constraints(vec![
            Constraint::Percentage(34),
            Constraint::Percentage(66)
        ]).split(frame.area());

    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .margin(0)
        .constraints(vec![
            Constraint::Percentage(50),
            Constraint::Percentage(50)
        ]).split(vertical[0]);

    frame.render_widget(
        Paragraph::new("0")
        .block(Block::new().bold().fg(Color::Blue).borders(Borders::ALL)),
        horizontal[0]
    );

    frame.render_widget(
        Paragraph::new("1")
        .block(Block::new().bold().fg(Color::Green).borders(Borders::ALL)),
        vertical[1]
    );
    
    render_calendar(frame, &horizontal[1])
}


fn render_calendar(frame: &mut Frame, space: &Rect) {
    let today = ZonedDateTime::now().date();
    let calendar = Monthly::new(
        today,
        CalendarEventStore::today(Style::new().blue().bold()))
        .show_month_header(Style::new().bold())
        .show_weekdays_header(Style::new().italic())
        .block(Block::bordered().title("Tempo"));

    frame.render_widget(
        &calendar,
        *space
    );
}
