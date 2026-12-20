#[allow(unused)]

use crate::App;
use crate::Stat;

use std::fmt;
use std::io::{self, Read, Write};
use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use jiff::ZonedDateTime;
use jiff::civil::{self, Date, date};
use ratatui::DefaultTerminal;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect, Direction, Spacing};
use ratatui::style::{Style, Stylize, Color};
use ratatui::widgets::{Widget, 
    Block, 
    Padding, 
    BorderType, 
    Borders, 
    Paragraph, 
    Gauge, 
    LineGauge};
use ratatui::widgets::calendar::{CalendarEventStore, Monthly};
use ratatui::text::{Line, Text};
use ratatui::buffer::Buffer;
use ratatui::symbols::{border, Marker};
use ratatui::widgets::canvas::{Canvas, Circle};

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let outer_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints(vec![
                Constraint::Max(14),
                Constraint::Fill(1),
            ])
            .split(area);

        let inner_layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(vec![
                Constraint::Max(52),
                Constraint::Fill(1)
            ])
            .split(outer_layout[0]);

        render_calendar(inner_layout[1] ,buf);

        let inner_list = Layout::default()
            .direction(Direction::Vertical)
            .constraints(vec![
                Constraint::Length(3);
                self.stats.len()    
            ])
            .split(outer_layout[1]);
        
        render_stat(inner_list[0], buf, &self.stats[1]);
        render_stat(inner_list[1], buf, &self.stats[0]);
        
        render_canvas(inner_layout[0], buf);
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
            .padding(Padding::new(0,0,0,0))
            .border_type(BorderType::Rounded)
            )
        .render(area, buf);
}

fn render_stat(area: Rect, buf: &mut Buffer, stat: &Stat) {
    let line_gauge = stat.get_line_gauge().render(area, buf);
}

fn render_canvas(area: Rect, buf: &mut Buffer) {
   let art = Paragraph::new(
"        ▒ ░   ▓▒░    ░
     ░▓▒░░░░▒▓▓░░░░▒▓  ░ ░
 ░░   ▒▓▓▒▒▓▓▓▓▓▒▒▓▓▒   ░
     ░▒▒▓▓███████▓▓▒░░      ▓██           █ █ █
  ░ ▒░▓▓██▀▀▓█▓▀▀██▓▓░▒ ░   █ ▒ ▓██▓ █    █ █ █
 ▒░▒░▓▓▓██▓▓▓█▓▓▓██▓▓▓░▒░▒   █  █  █ █    █ █ █
  ░ ▒░▓▓███▓▓▓▓▓███▓▓░▒ ░   ▒ █ █  █ █    ▓ ▓ █
     ░░▒▓▓███▄███▓▓▒░░      ██▓ ▓██▓ ▓███ ▒▓▒ █
 ░░   ░▓▓▒▒▓▓▓▓▓▒▒▓▓▒ ░ ░
      ▓▒▒░░░▓▓▒░░░▒▒▓    ░
   ░░   ░  ░░▓░    ░░")
    .style(Color::Rgb(255,194,34))
    .bg(Color::Rgb(79,99,170))
    .block(Block::bordered()
            .title("SolUI")
            .fg(Color::Rgb(255,194,34))
            .padding(Padding::new(0,0,0,0))
            .border_type(BorderType::Double)
            ) 
    .render(area, buf);
}
