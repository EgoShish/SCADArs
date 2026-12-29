use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph, Wrap},
};
use super::ComponentRender;

pub struct KeyHelp {
    pub key: &'static str,
    pub desc: &'static str,
}

pub struct UsageWidget {
    pub title: &'static str,
    pub items: Vec<KeyHelp>,
}

impl UsageWidget {
    pub fn new(items: Vec<KeyHelp>) -> Self {
        Self {
            title: " Управление ",
            items,
        }
    }
}

impl ComponentRender<Rect> for UsageWidget {
    fn render(&self, frame: &mut Frame, area: Rect) {
        let lines: Vec<Line> = self
            .items
            .iter()
            .map(|item| {
                Line::from(vec![
                    Span::styled(format!(" {:<8} ", item.key), Style::default().fg(Color::Yellow).bold()),
                    Span::styled(item.desc, Style::default().fg(Color::DarkGray)),
                ])
            })
            .collect();

        let paragraph = Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(self.title)
                    .border_style(Style::default().fg(Color::DarkGray)),
            );

        frame.render_widget(paragraph, area);
    }
}