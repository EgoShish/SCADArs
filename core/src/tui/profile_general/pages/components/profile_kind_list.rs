// core/src/tui/profile_general/components/profile_kind_list.rs

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, List, ListItem, ListState},
};

use crate::profile_kind::ProfileKind;
use crate::tui::components::{ComponentRender, ComponentWidget};

pub struct ProfileKindList {
    items: Vec<ProfileKind>,
    selected_index: usize,
}

impl ProfileKindList {
    pub fn new(selected: ProfileKind) -> Self {
        // Задаем список отображаемых профилей (General сам себя в списке не показывает!)
        let items = vec![
            ProfileKind::Editor,
            ProfileKind::Hmi,
            ProfileKind::Server,
        ];

        // Находим стартовый индекс в списке
        let selected_index = items
            .iter()
            .position(|&p| p == selected)
            .unwrap_or(0);

        Self {
            items,
            selected_index,
        }
    }

    pub fn selected(&self) -> ProfileKind {
        self.items[self.selected_index]
    }

    pub fn set_selected(&mut self, kind: ProfileKind) {
        if let Some(idx) = self.items.iter().position(|&p| p == kind) {
            self.selected_index = idx;
        }
    }

    pub fn next(&mut self) {
        if self.items.is_empty() { return; }
        self.selected_index = (self.selected_index + 1) % self.items.len();
    }

    pub fn prev(&mut self) {
        if self.items.is_empty() { return; }
        if self.selected_index == 0 {
            self.selected_index = self.items.len() - 1;
        } else {
            self.selected_index -= 1;
        }
    }
}

impl ComponentWidget for ProfileKindList {
    fn name(&self) -> &str { "ProfileKindList" }

    fn handle_key_event(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }

        match key.code {
            KeyCode::Up | KeyCode::Char('w') => self.prev(),
            KeyCode::Down | KeyCode::Char('s') => self.next(),
            _ => {}
        }
    }
}

impl ComponentRender<Rect> for ProfileKindList {
    fn render(&self, frame: &mut Frame, area: Rect) {
        let list_items: Vec<ListItem> = self
            .items
            .iter()
            .map(|kind| {
                let (title, is_ready) = match kind {
                    ProfileKind::Editor => ("Editor (Редактор схем)", true),
                    ProfileKind::Hmi => ("HMI (Панель оператора) - скоро", false),
                    ProfileKind::Server => ("Server (Ядро SCADA) - скоро", false),
                    _ => ("Неизвестный профиль", false),
                };

                let style = if is_ready {
                    Style::default().fg(Color::White)
                } else {
                    Style::default().fg(Color::DarkGray)
                };

                ListItem::new(Line::from(vec![
                    Span::styled(format!("  {}  ", title), style),
                ]))
            })
            .collect();

        let list = List::new(list_items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Доступные профили ")
                    .border_style(Style::default().fg(Color::Cyan)),
            )
            .highlight_symbol("▶ ")
            .highlight_style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            );

        // Ratatui требует &mut ListState для отрисовки курсора
        let mut state = ListState::default();
        state.select(Some(self.selected_index));

        frame.render_stateful_widget(list, area, &mut state);
    }
}
