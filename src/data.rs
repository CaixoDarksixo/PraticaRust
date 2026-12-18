use jiff::civil::Date;
use ratatui::style::{Style, Color};
use ratatui::widgets::LineGauge;
use ratatui::{Frame, symbols};

pub struct event {
    data: Date,
    titulo: String,
    desc: String,
}

pub struct stat {
    nome: String,
    level: i32,
    xp: i32,
    max_xp: i32,
    color: Color,
}

impl stat {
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
            .label(self.nome.clone() + " |" + &self.level.to_string() + "|")
            .ratio(ratio)
            .filled_symbol(symbols::line::THICK_HORIZONTAL)
            .unfilled_symbol(symbols::line::THICK_HORIZONTAL);
        line_gauge
    }
}
