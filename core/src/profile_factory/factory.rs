struct FactoryGeneral {
    // пока не знаю
}

struct FactoryEditor {
    // пока не знаю
}

impl FactoryGeneral for AbstractProfileFactory {
    pub fn create_StateStore(&mut self) -> Box<dyn StateStore> {
        return StateStoreGeneral::new();
    }
    pub fn create_TUImanager(&mut self) -> Box<dyn TUImanager> {
        return TUImanagerGeneral::new();
    }
}

impl FactoryEditor for AbstractProfileFactory {
    pub fn create_StateStore(&mut self) -> Box<dyn StateStore> {
        return StateStoreEditor::new();
    }
    pub fn create_TUImanager(&mut self) -> Box<dyn TUImanager> {
        return TUImanagerEditor::new();
    }
}