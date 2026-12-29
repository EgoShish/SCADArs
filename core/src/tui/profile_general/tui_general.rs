use std::{
    io::{self, Stdout},
    time::Duration,
};

use anyhow::{Context, Result};
use async_trait::async_trait;
use crossterm::{
    cursor::Show,
    event::{DisableMouseCapture, EnableMouseCapture, Event, EventStream},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::prelude::*;
use tokio::sync::{mpsc::UnboundedSender, watch};
use tokio_stream::StreamExt;

use crate::module::{Module, ModuleContext};
use crate::state_store::profile_general::{action_general::ActionGeneral, state_general::StateGeneral};
use crate::tui::components::{ComponentPage, ComponentRender};
use super::pages::general_page::GeneralPage;

const RENDERING_TICK_RATE: Duration = Duration::from_millis(250);

pub struct TuiGeneral {
    state_rx: watch::Receiver<StateGeneral>,
    action_tx: UnboundedSender<ActionGeneral>,
}

impl TuiGeneral {
    pub fn new(
        state_rx: watch::Receiver<StateGeneral>,
        action_tx: UnboundedSender<ActionGeneral>,
    ) -> Self {
        Self { state_rx, action_tx }
    }
}

/// Восстанавливает терминал при ЛЮБОМ выходе из run:
/// штатном break, ошибке ?, отмене CancellationToken или даже panic.
struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(
            io::stdout(),
            LeaveAlternateScreen,
            DisableMouseCapture,
            Show
        );
    }
}

#[async_trait]
impl Module for TuiGeneral {
    fn name(&self) -> &'static str {
        "tui_general"
    }

    async fn run(mut self: Box<Self>, ctx: ModuleContext) -> Result<()> {
        // 1. Инициализируем терминал и ставим guard для гарантированного сброса
        let mut terminal = setup_terminal()?;
        let _guard = TerminalGuard;

        // 2. Первое состояние у watch::Receiver есть всегда и сразу!
        let initial_state = self.state_rx.borrow().clone();
        let mut page = GeneralPage::new(&initial_state, self.action_tx.clone());

        // 3. Потоки событий ввода (клавиатура/мышь) и таймер перерисовки
        let mut events = EventStream::new();
        let mut ticker = tokio::time::interval(RENDERING_TICK_RATE);

        loop {
            tokio::select! {
                // Сигнал на остановку модуля (смена профиля или выход)
                _ = ctx.cancel.cancelled() => break,

                // Таймер тика (принудительный рендеринг каждые 250мс)
                _ = ticker.tick() => (),

                // Обработка событий crossterm (клавиатура и мышь)
                maybe_event = events.next() => match maybe_event {
                    Some(Ok(Event::Key(key))) => {
                        page.handle_key_event(key);
                    }
                    Some(Ok(Event::Mouse(mouse))) => {
                        page.handle_mouse_event(mouse);
                    }
                    None => break, // поток ввода закрылся
                    _ => (),
                },

                // Обновление состояния из StateStore
                changed = self.state_rx.changed() => {
                    if changed.is_err() {
                        // Store завершился и закрыл канал
                        break;
                    }
                    let state = self.state_rx.borrow().clone();
                    page.update(&state);
                }
            }

            // Отрисовка текущего кадра
            if let Err(err) = terminal
                .draw(|frame| page.render(frame, ()))
                .context("could not render to the terminal")
            {
                return Err(err);
            }
        }

        // При выходе из области видимости TerminalGuard автоматически вызовет drop()
        // и вернет терминал в исходный режим.
        Ok(())
    }
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<Stdout>>> {
    let mut stdout = io::stdout();
    enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    Ok(Terminal::new(CrosstermBackend::new(stdout))?)
}