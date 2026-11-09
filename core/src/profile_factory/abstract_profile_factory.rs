trait AbstractProfileFactory {
    fn create_StateStore(&mut self) -> Box<dyn StateStore>;
    fn create_TUImanager(&mut self) -> Box<dyn TUImanager>;
}