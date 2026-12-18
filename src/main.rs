#[allow(warnings)]

/*
 *
 * Próximos passos: Descobrir pq a proporção do gauge n está funcionando, aplicar corretamente a
 * cor e então aprender melhor a fazer layout
 *
 * 
*/
pub mod data;
use data::stat;

use std::fmt;
use color_eyre::Result;
use crossterm::event;
use jiff::ZonedDateTime;
use jiff::civil::{self, Date, date};
use ratatui::DefaultTerminal;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect, Direction};
use ratatui::style::{Style, Stylize, Color};
use ratatui::widgets::{Block, Padding, BorderType, Borders, Paragraph, Gauge, LineGauge};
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

    let mut stats: (stat, stat) = (
        stat::new("Programar",Color::Blue), 
        stat::new("Arte", Color::Green));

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
    
    render_calendar(frame, &horizontal[1]);
    render_stat(frame, &vertical[1], &stats.0);

}


fn render_calendar(frame: &mut Frame, space: &Rect) {
    let today = ZonedDateTime::now().date();
    let calendar = Monthly::new
        (
        today,
        CalendarEventStore::today(Style::new().white().bold().italic())
        )
        .show_month_header(Style::new().bold().fg(Color::White))
        .show_weekdays_header(Style::new().italic())
        .block(Block::bordered()
            .title("Tempo")
            .fg(Color::LightBlue)
            .bg(Color::Rgb(0,0,25))
            .padding(Padding::new(10,0,0,0))
            .border_type(BorderType::Rounded)
            );

    frame.render_widget(
        &calendar,
        *space
    );
}

fn render_stat(frame: &mut Frame, area: &Rect, stat: &stat){
    let line_gauge = stat.get_line_gauge();
    frame.render_widget(line_gauge, *area);
}
