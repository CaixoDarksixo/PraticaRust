#[allow(unused)]
/*
 *
 * Próximos passos: Resolver o enigma de como lidar com a troca de paǵinas, basicamente, o real
 * desafio é a modificação de uma variável do struct app, já que variáveis globais não são uma
 * opção 
 *
 * Adendo: Resumi o problema a ownership, a função que chama o método (que edita os valor da 
 * página) n tem permissão para editar, temos que pensar numa solução para isso.
 *
 * (note o uso inconsciente do plural, Peter Sloterdijk gênio)  
*/
mod data;
mod widget;
mod stats;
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
    pub stats: [Stat; 10],
    pub page: usize,
    pub exit: bool,
}

impl App {

    pub fn start (&mut self){
        self.stats[0] = Stat::new("Programação",Color::Rgb(85,104,167)); 
        self.stats[1] = Stat::new("Desenho", Color::Rgb(90,150,70));
        self.stats[2] = Stat::new("Jardinagem", Color::Rgb(40,200,70));
        self.stats[3] = Stat::new("Leitura", Color::Rgb(200,180,70));
        self.stats[4] = Stat::new("Pintura", Color::Rgb(40,100,200));
        self.stats[5] = Stat::new("Programação",Color::Rgb(85,104,167)); 
        self.stats[6] = Stat::new("Desenho", Color::Rgb(90,150,70));
        self.stats[7] = Stat::new("Jardinagem", Color::Rgb(40,200,70));
        self.stats[8] = Stat::new("Leitura", Color::Rgb(200,180,70));
        self.stats[9] = Stat::new("Pintura", Color::Rgb(40,100,200));

        self.page = 0;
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
            KeyCode::Up => self.page_up(),
            KeyCode::Down => self.page_down(),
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
