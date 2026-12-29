use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, MouseEvent, KeyModifiers};
use ratatui::{prelude::*, widgets::*};
use tokio::sync::mpsc::UnboundedSender;

use crate::state_store::profile_general::{action_general::ActionGeneral, state_general::StateGeneral};
use crate::tui::components::{
    button::{Button, ButtonAction, ButtonRenderProps},
    usage::{KeyHelp, UsageWidget},
    ComponentPage, ComponentRender, ComponentWidget,
};
use super::components::profile_kind_list::ProfileKindList;

pub struct GeneralPage {
    action_tx: UnboundedSender<ActionGeneral>,
    list: ProfileKindList,
    btn_start: Button,
    btn_exit: Button,
    usage: UsageWidget,
}

impl ComponentPage<StateGeneral, ActionGeneral> for GeneralPage {
    fn new(state: &StateGeneral, action_tx: UnboundedSender<ActionGeneral>) -> Self {
        let btn_start = Button::new("Запустить");

        let btn_exit = Button::new("Выход");

        let usage = UsageWidget::new(vec![
            KeyHelp { key: "↑ / ↓", desc: "Выбор профиля" },
            KeyHelp { key: "Enter", desc: "Запустить" },
            KeyHelp { key: "Мышь",  desc: "Наведение и клик" },
            KeyHelp { key: "Ctrl+C", desc: "Экстренный выход" },
        ]);

        Self {
            action_tx,
            list: ProfileKindList::new(state.selected_profile),
            btn_start,
            btn_exit,
            usage,
        }
    }
    
    fn update(&mut self, state: &StateGeneral) {
        self.list.set_selected(state.selected_profile);
    }

    fn handle_key_event(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }

        // 1. ПЕРЕХВАТ Ctrl+C:
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            let _ = self.action_tx.send(ActionGeneral::Exit);
            return;
        }

        match key.code {
            // Запуск выбранного профиля
            KeyCode::Enter => {
                let _ = self.action_tx.send(ActionGeneral::Start);
            }

            // Навигация по списку профилей (стрелочки или W/S)
            KeyCode::Up | KeyCode::Down | KeyCode::Char('w') | KeyCode::Char('s') => {
                self.list.handle_key_event(key);
                let _ = self.action_tx.send(
                    ActionGeneral::SelectProfile(self.list.selected())
                );
            }

            _ => {}
        }
    }

    fn handle_mouse_event(&mut self, mouse: MouseEvent) {
        match self.btn_start.handle_mouse_event(mouse) {
            Some(ButtonAction::Clicked) => {
                let _ = self.action_tx.send(ActionGeneral::Start);
            }
            _ => {}
        }

        match self.btn_exit.handle_mouse_event(mouse) {
            Some(ButtonAction::Clicked) => {
                let _ = self.action_tx.send(ActionGeneral::Exit);
            }
            _ => {}
        }
    }

}

impl ComponentRender<()> for GeneralPage {
    fn render(&self, frame: &mut Frame, _props: ()) {
        let size = frame.size();

        // Основная раскладка по вертикали:
        // [ Верхний отступ ]
        // [ Меню со списком профилей ]
        // [ Отступ ]
        // [ Ряд кнопок ]
        // [ Нижняя статусная панель с Usage справа ]
        let main_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(2),      // Отступ сверху
                Constraint::Length(8),      // Список профилей
                Constraint::Length(1),      // Пробел
                Constraint::Length(3),      // Кнопки [ Запустить ] [ Выход ]
                Constraint::Min(2),         // Свободное пространство
                Constraint::Length(6),      // Подвал с Usage
            ])
            .split(size);

        // Центрируем блок списка профилей по горизонтали
        let center_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(25),
                Constraint::Percentage(50), // 50% экрана по центру
                Constraint::Percentage(25),
            ])
            .split(main_chunks[1]);

        let menu_area = center_chunks[1];

        // Центрируем ряд кнопок
        let button_row_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(28),
                Constraint::Length(18),     // Кнопка Запустить
                Constraint::Length(4),      // Отступ между кнопками
                Constraint::Length(18),     // Кнопка Выход
                Constraint::Percentage(28),
            ])
            .split(main_chunks[3]);

        let btn_start_area = button_row_chunks[1];
        let btn_exit_area = button_row_chunks[3];

        // Нижний подвал: пустота слева + колонка Usage справа внизу
        let bottom_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Min(10),        // Пространство слева
                Constraint::Length(36),     // Колонка Usage (36 символов)
                Constraint::Length(2),      // Отступ от правого края
            ])
            .split(main_chunks[5]);

        let usage_area = bottom_chunks[1];

        // 1. Рисуем список профилей
        self.list.render(frame, menu_area);

        // 2. Рисуем кнопки с подсветкой при наведении
        self.btn_start.render(
            frame,
            ButtonRenderProps {
                area: btn_start_area,
                focus_color: Color::Green,
            },
        );

        self.btn_exit.render(
            frame,
            ButtonRenderProps {
                area: btn_exit_area,
                focus_color: Color::Red,
            },
        );

        // 3. Рисуем плашку подсказок в правом нижнем углу
        self.usage.render(frame, usage_area);
    }
}