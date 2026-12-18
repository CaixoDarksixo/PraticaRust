#[allow(unused)]

use crate::App;
use crate::stat;

use std::fmt;
use std::io::{self, Read, Write};
use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use jiff::ZonedDateTime;
use jiff::civil::{self, Date, date};
use ratatui::DefaultTerminal;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect, Direction};
use ratatui::style::{Style, Stylize, Color};
use ratatui::widgets::{Widget, Block, Padding, BorderType, Borders, Paragraph, Gauge, LineGauge};
use ratatui::widgets::calendar::{CalendarEventStore, Monthly};
use ratatui::text::{Line, Text};
use ratatui::buffer::Buffer;
use ratatui::symbols::border;

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .margin(0)
            .constraints(vec![
                Constraint::Percentage(34),
                Constraint::Percentage(66)
            ]).split(area);

        let horizontal = Layout::default()
            .direction(Direction::Horizontal)
            .margin(0)
            .constraints(vec![
                Constraint::Percentage(50),
                Constraint::Percentage(50)
            ]).split(vertical[0]);

        let p1 = Paragraph::new("0")
            .block(Block::new().bold().fg(Color::Blue).borders(Borders::ALL))
            .render(horizontal[0], buf);

        let p2 = Paragraph::new("1")
            .block(Block::new().bold().fg(Color::Green).borders(Borders::ALL))
            .render(vertical[1], buf);
        
        render_calendar(horizontal[1], buf);
        render_stat(vertical[1], buf, &self.stats.0);
         
    }
}

fn render_calendar(area: Rect, buf: &mut Buffer) {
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
            )
        .render(area, buf);
}

fn render_stat(area: Rect, buf: &mut Buffer, stat: &stat){
    let line_gauge = stat.get_line_gauge().render(area, buf);
}
