use anyhow::{Context, Result, anyhow, bail};

enum ActionCompositionRoot {
    SwitchTo(Profiles),
    Exit,
}

struct AppProfile {
    pub state_store: Box<dyn StateStore>,
    pub tui_manager: Box<dyn TUImanager>,
    pub egui_manager: Box<dyn EGUImanager>,

    composition_rx: Option<mpsc::Receiver<ActionCompositionRoot>>,
    cancel_token: CancellationToken,
}

impl AppProfile {
    pub fn new(state_store: Box<dyn StateStore>, 
               tui_manager: Box<dyn TUImanager>, 
               egui_manager: Box<dyn EGUImanager>) -> Self {
        Self {
            state_store,
            tui_manager,
            egui_manager,
            composition_rx: None,
            cancel_token: CancellationToken::new(),
        }
    }
}

struct CompositionRoot { 
    // в будущем стоит добавить termination для graceful shutdown как раз мы в init создаем нужные экземпляры
    // получается что самим выключением занимается state_store любого профиля а все остальные модули включая композицию слушают
    active_profile: Option<AppProfile>,
    swap_profile: Option<AppProfile>,

    // вот про него и речь
    interrupt_rx: Option<broadcast::Receiver<Interrupted>>,
}

impl CompositionRoot {
    fn new() -> Self {
        Self {
            active_profile: None,
            swap_profile: None,
            interrupt_rx: None,
        }
    }

    fn create_profile(&mut self, profile: Profiles) -> Result<()> {
        // Не допускаем создание второго pending-профиля.
        if self.swap_profile.is_some() {
            bail!("Another profile is already being prepared");
        }

        let factory: Box<dyn AbstractProfileFactory> = match profile {
            Profiles::General => Box::new(FactoryGeneral::new()),
            Profiles::Editor => Box::new(FactoryEditor::new()),
            Profiles::Hmi => Box::new(FactoryHmi::new()),
            Profiles::Server => Box::new(FactoryServer::new()),
        };

        let state_store = factory.create_state_store();
        let tui_manager = factory.create_tui_manager();
        let egui_manager = factory.create_egui_manager();

        self.swap_profile = Some(
            AppProfile::new(state_store, tui_manager, egui_manager)
        );

        Ok(())
    }

    fn init() -> Result<()> {
        // не допускаем инициализацию пустого профиля
        let swap = self.swap_profile
        .as_mut()
        .ok_or_else(|| anyhow!("Swap profile does not exist"))?;

        // получаем необходимые каналы
        let (composition_tx, composition_rx) = mpsc::channel::<ActionCompositionRoot>(16);
        let (terminator, mut interrupt_rx) = create_termination();
        let tui_rx = swap.tui_manager.get();
        let state_rx = swap.state_store.get();

        // связываем и инициализируем
        swap.state_store.init(
            terminator, composition_tx, tui_rx, interrupt_rx.resubscribe(), swap.cancel_token.clone()
        ).context("Failed to initialize StateStore")?;
        swap.tui_manager.init(
            state_rx, interrupt_rx.resubscribe(), swap.cancel_token.clone()
        ).context("Failed to initialize TUI")?;
        swap.egui_manager.init(
            state_rx, interrupt_rx.resubscribe(), swap.cancel_token.clone()
        ).context("Failed to initialize EGUI")?;

        swap.composition_rx = Some(composition_rx);
        Ok(())
    }

    fn start_active() {
        let active = self.active_profile
        .as_mut()
        .ok_or_else(|| anyhow!("Active profile does not exist"))?;

        active.state_store.start().context("Failed to start StateStore")?;
        active.tui_manager.start().context("Failed to start TUI")?;
        active.egui_manager.start().context("Failed to start EGUI")?;

        Ok(())
    }

    fn main_loop(&mut self) {
        tokio::select! {
            Some(action) = profile_rx.recv() => match action {
                ActionCompositionRoot::SwitchTo(profile) => {
                    // даем команду на создание нового профиля
                    self.create_profile(profile);
                    // при успешном создании инициализируем новый профиль не мешая старому работать
                    self.init();
                    // при успешной инициализации останавливаем модули
                    self.stop_active();
                    // сразу после остановки меняем активный профиль на только что подготовленный
                    self.swap();
                    // запускаем их
                    self.start_active();
                }
            }
        }
    }

    async fn stop_active(&mut self) -> Result<()> {
        let Some(active) = self.active_profile.as_mut() else {
            return Ok(());
        };

        // Сначала останавливаем интерфейсы, затем источник данных.
        active.cancel_token.cancel();

        active.egui_manager.stop().await.context("Failed to stop EGUI")?;
        active.tui_manager.stop().await.context("Failed to stop TUI")?;
        active.state_store.stop().await.context("Failed to stop StateStore")?;

        Ok(())
    }

    fn swap(&mut self) -> Result<()> {
        // не допускаем инициализацию пустого профиля
        let new_profile = self.swap_profile
            .take()
            .ok_or_else(|| anyhow!("Swap profile does not exist"))?;

        let old_profile = self.active_profile.replace(new_profile);

        // Старый профиль уже остановлен.
        drop(old_profile);

        Ok(())
    }

    async fn switch_profile(&mut self, profile: Profiles) -> Result<()> {
        // 1. Создаём новый профиль.
        self.create_profile(profile)?;

        // 2. Инициализируем новый профиль.
        if let Err(error) = self.init() {
            // Не оставляем частично инициализированные модули.
            if let Some(swap) = self.swap_profile.as_mut() {
                let _ = swap.stop().await;
            }

            self.swap_profile = None;

            return Err(error.context("Profile initialization failed"));
        }

        // 3. Останавливаем старый профиль.
        if let Err(error) = self.stop_active().await {
            if let Some(swap) = self.pending_profile.as_mut() {
                let _ = pending.stop().await;
            }

            self.pending_profile = None;

            return Err(error.context("Failed to stop active profile"));
        }

        // 4. Меняем профили местами.
        self.swap()?;

        // 5. Запускаем новый профиль.
        if let Err(error) = self.start_active() {
            return Err(error.context("Failed to start new profile"));
        }

        Ok(())
    }
}