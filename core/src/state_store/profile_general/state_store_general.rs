use tokio::{
    sync::{
        broadcast,
        mpsc::{self, UnboundedReceiver, UnboundedSender},
    },
};

use crate::{Interrupted, Terminator};

use super::{action_general::ActionGeneral, StateGeneral};

pub struct StateStoreGeneral {
    state_tx: Option<UnboundedSender<State>>,
    interrupt_rx: Option<broadcast::Receiver<Interrupted>>,
    composition_tx: Option<mpsc::Receiver<ActionCompositionRoot>>
    action_rx: Option<UnboundedReceiver<Self::Action>>,
    terminator: Option<Terminator>,
}

impl StateStoreGeneral {
    pub fn new() -> Self {
        Self {
            state_tx: None,
            interrupt_rx: None,
            composition_tx: None,
            action_rx: None,
            terminator: None,
        }
    }
}

impl StateStore for StateStoreGeneral {
    type State = StateGeneral;
    type Action = ActionGeneral;

    fn get(&mut self) -> UnboundedReceiver<Self::State> {
        // метод не совсем подходит под простой get для чтения так как внутри создается канал на State нужно как то обозвать по другому метод или переопределить его
        let (state_tx, state_rx) = mpsc::unbounded_channel::<StateGeneral>();
        self.state_tx = Some(state_tx);
        return state_rx;
    }
    fn init(&mut self, mut interrupt_rx: broadcast::Receiver<Interrupted>,
                       mut composition_tx: mpsc::Receiver<ActionCompositionRoot>,
                       mut action_rx: UnboundedReceiver<Self::Action>,
                       mut terminator: Terminator) -> Result<(), String> {
        // инициируем каналы
        self.interrupt_rx = Some(interrupt_rx);
        self.composition_tx = Some(composition_tx);
        self.action_rx = Some(action_rx);
        self.terminator = Some(terminator);
        
        Ok(()) // Возвращаем успех
    }
    fn start(&mut self) {
        self.main_loop();
        // смысл метода - включить цикл
    }

    fn stop(self) -> Result<(), String> {
        // нежно как то остановить цикл плавно закрыть все каналы и почистить все поля
    }
}

impl StateStoreGeneral {
    pub async fn main_loop(&mut self) -> anyhow::Result<Interrupted> {
        // Мы принимаем сообщения от tui и следим за termination теперь внутри цикла можно использовать поля структуры так как все сохранено
        // возможно нужно будет добавить cancellation_token чтобы останавливать только цикл профиля без выхода из приложения при смене профиля.
        let result = loop {
            tokio::select! {
                Some(action) = action_rx.recv() => {
                    match action {
                        ActionGeneral::SelectProfile(profile) => {
                            state.select_profile(profile);
                        }

                        ActionGeneral::Start => {
                            
                        }

                        ActionGeneral::Exit => {
                            terminator.terminate(Interrupted::UserInt)?;

                            break Interrupted::UserInt;
                        }
                    }
                }

                Ok(interrupted) = interrupt_rx.recv() => {
                    break interrupted;
                }
            }
            self.state_tx.send(state.clone())?;
        };
        Ok(result)
    }
}