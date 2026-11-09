trait StateStore {
    type State;
    type Action;
    // Поделиться слушающим каналом на StateStore
    fn get(&self) -> UnboundedReceiver<State>;
    // Инициализация всех полей структуры StateStore
    fn init(&mut self, mut interrupt_rx: broadcast::Receiver<Interrupted>,
                       mut composition_tx: mpsc::Reciever<ActionCompositionRoot> 
                       mut action_rx: UnboundedReceiver<Action>, 
                       mut terminator: Terminator) -> Result<(), String>;
    // Запуск цикла main_loop
    fn start(&mut self);
    // Остановка и удаление StateStore
    fn stop(self) -> Result<(), String>;
}