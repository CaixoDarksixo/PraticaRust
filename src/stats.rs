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

impl App {
    pub fn render_stat(area: Rect, buf: &mut Buffer, stat: &Stat) {
        let line_gauge = stat.get_line_gauge().render(area, buf);
    }

    pub fn render_stats_list(&mut self, area: Rect, buf: &mut Buffer, stats: &[Stat]) {
        let size = stats.len();
        let limit: usize = (area.height as usize) / 3;
        let page_count = ((size as f32) / (limit as f32)).ceil() as usize;
        let mut page_size = vec![0usize; page_count];

        for i in 0..page_count {
            page_size[i] = limit;
            if i == (page_count - 1) {
                page_size[i] = size % limit;
            }
        }

        let inner_list = Layout::default()
                .direction(Direction::Vertical)
                .constraints(vec![
                    Constraint::Length(3);
                    limit
                ])
                .split(area); 

        if self.page >= page_count {
            self.page = page_count - 1;
        }else if self.page < 0 {
            self.page = 0;
        }

        for i in 0..page_size[self.page] {
            App.render_stat(inner_list[i], buf, &stats[i+(self.page*limit)]);
        }
    }

    pub fn page_up(&mut self) {
        if self.page > 0 {
            self.page -= 1;
        } 
    }

    pub fn page_down(&mut self) {
        self.page += 1;
    }
}
