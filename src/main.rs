#[allow(unused)]
/*
 *
 * Próximos passos: Descobrir pq a proporção do gauge n está funcionando, aplicar corretamente a
 * cor e então aprender melhor a fazer layout
 *
 * 
*/
mod data;
mod widget;
use data::Stat;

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

fn main() -> io::Result<()> {
    ratatui::run(|terminal| App::default().run(terminal))
}

#[derive(Debug, Default)]
pub struct App {
    stats: [Stat; 2],
    exit: bool,
}

impl App {

    pub fn start (&mut self){
        self.stats[0] = Stat::new("Programar",Color::Rgb(85,104,167)); 
        self.stats[1] = Stat::new("Arte", Color::Rgb(40,200,70));
    }

    pub fn run (&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        self.start();

        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area()); 
    }

    
    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Left => self.decrement_xp(),
            KeyCode::Right => self.increment_xp(),
            _ => {}
        }
    }

    fn decrement_xp(&mut self){
        self.stats[0].xp -= 15;
    }

    fn increment_xp(&mut self){
        self.stats[0].xp += 15;
    }

    fn exit(&mut self) {
        self.exit = true;
    }
}
