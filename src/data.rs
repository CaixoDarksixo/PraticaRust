#[allow(unused)]

use jiff::civil::Date;
use ratatui::style::{Style, Stylize, Color};
use ratatui::widgets::{LineGauge, BorderType, Block};
use ratatui::{Frame, symbols};

pub enum Comandos {
    Close,
    XpADD { stat: Stat, xp: i32 },
}

pub struct Event {
    data: Date,
    titulo: String,
    desc: Option<String>,
    // Some("") ou None
    // match { None => ##, Some(n) => Some(n+" !")};
}

#[derive(Debug, Default)]
pub struct Stat {
    pub nome: String,
    pub level: i32,
    pub xp: i32,
    pub max_xp: i32,
    pub color: Color,
}

impl Stat {
    pub fn new(
        nome: &str,
        color: Color
    ) -> Self {
        Self {nome: nome.to_string(), level: 1, xp: 200, max_xp: 600, color}
    }
    
    pub fn restore(
        nome: &str,
        level: i32,
        xp: i32,
        max_xp: i32,
        color: Color   
    ) -> Self {
        Self {nome: nome.to_string(), level, xp, max_xp, color}
    }

    pub fn get_line_gauge(&self) -> LineGauge {
        let ratio = f64::from(self.xp) / f64::from(self.max_xp);

        let line_gauge = LineGauge::default()
            .filled_style(Style::new().green().bg(self.color).fg(self.color))
            .unfilled_style(Style::new().black().on_black())
            .ratio(ratio)
            .filled_symbol("$")
            .unfilled_symbol(symbols::line::DOUBLE_HORIZONTAL)
            .block(Block::bordered()
                .title(" ".to_owned() + &self.nome.clone() + " {"+ &self.level.to_string() + "} ")
                .fg(self.color)
                .bg(Color::Black)
                .border_type(BorderType::Rounded)
                );
        line_gauge
    }
}
