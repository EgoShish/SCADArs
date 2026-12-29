use std::cell::Cell;
use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph},
};

use super::{ComponentRender, ComponentWidget};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonAction {
    None,
    Hovered,
    Clicked,
}

pub struct Button {
    pub label: String,
    pub is_focused: bool,
    area: Cell<Rect>,
}

impl Button {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            is_focused: false,
            area: Cell::new(Rect::default()),
        }
    }
    pub fn set_focused(&mut self, focused: bool) {
        self.is_focused = focused;
    }
    pub fn contains(&self, x: u16, y: u16) -> bool {
        let area = self.area.get();
        x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
    }
}

impl ComponentWidget<ButtonAction> for Button {
    fn name(&self) -> &str {
        &self.label
    }

    fn handle_mouse_event(&mut self, mouse: MouseEvent) -> Option<ButtonAction> {
        if !self.contains(mouse.column, mouse.row) {
            if self.is_focused {
                self.is_focused = false;
            }
            return None;
        }
        
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                self.is_focused = true;
                Some(ButtonAction::Clicked)
            }
            MouseEventKind::Moved => {
                self.is_focused = true;
                Some(ButtonAction::Hovered)
            }
            _ => None,
        }
    }
}

pub struct ButtonRenderProps {
    pub area: Rect,
    /// Опциональный цвет акцента при фокусе (по умолчанию Yellow)
    pub focus_color: Color,
}

impl ComponentRender<ButtonRenderProps> for Button {
    fn render(&self, frame: &mut Frame, props: ButtonRenderProps) {
        // Запоминаем текущую область для проверки координат мыши
        self.area.set(props.area);

        let (border_style, text_style, title_prefix) = if self.is_focused {
            (
                Style::default().fg(props.focus_color).add_modifier(Modifier::BOLD),
                Style::default().fg(props.focus_color).add_modifier(Modifier::BOLD),
                "> ",
            )
        } else {
            (
                Style::default().fg(Color::DarkGray),
                Style::default().fg(Color::White),
                "  ",
            )
        };

        let button_text = Line::from(vec![
            Span::styled(title_prefix, text_style),
            Span::styled(&self.label, text_style),
        ]);

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(border_style);

        let paragraph = Paragraph::new(button_text)
            .alignment(Alignment::Center)
            .block(block);

        frame.render_widget(paragraph, props.area);
    }
}