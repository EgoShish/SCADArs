use std::time::Duration;
use anyhow::Result;

use tokio::sync::mpsc;

use crate::profile::ProfileHandle;
use crate::profile_factory::abstract_profile_factory::factory_for;
use crate::profile_kind::ProfileKind;
use crate::termination;

const STOP_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug)]
pub enum RootCommand {
    SwitchTo(ProfileKind),
    Exit,
}

pub struct CompositionRoot {
    root_tx: mpsc::Sender<RootCommand>,
    root_rx: mpsc::Receiver<RootCommand>,
    active: Option<ProfileHandle>,
}

impl CompositionRoot {
    pub fn new() -> Self {
        let (root_tx, root_rx) = mpsc::channel(16);
        Self { root_tx, root_rx, active: None }
    }

    // Главный цикл приложения
    pub async fn run(mut self) -> anyhow::Result<()> {
        // Стартуем с General профиля
        let general = factory_for(ProfileKind::General).build(self.root_tx.clone())?;
        self.active = Some(general.spawn());

        // Создаем переменную с ожиданием ОС сигнала
        let os_signal = termination::wait_for_os_signal();
        tokio::pin!(os_signal);

        let run_result: Result<()> = async {
            loop {
                tokio::select! {
                    // Принимаем сигналы от Store текущего профиля
                    command = self.root_rx.recv() => {
                        match command {
                            Some(RootCommand::SwitchTo(target)) => {
                                self.switch(target).await?;
                            }

                            Some(RootCommand::Exit) | None => {
                                break;
                            }
                        }
                    }

                    // Ожидаем сигнал завершения ОС.
                    signal = &mut os_signal => {
                        let reason = signal?;

                        eprintln!(
                            "Received termination signal: {:?}",
                            reason
                        );

                        break;
                    }
                }
            }
            Ok(())
        }.await;

        // В любом случае останавливаем модули профиля
        self.stop_active().await;

        // Возвращаем ошибку основного цикла или остановки.
        run_result?;

        Ok(())
    }

    async fn switch(&mut self, target: ProfileKind) -> anyhow::Result<()> {
        // 1. Сначала СОБИРАЕМ новый. Если не вышло — старый продолжает работать.
        let new_profile = factory_for(target).build(self.root_tx.clone())?;

        // 2. Останавливаем старый.
        self.stop_active().await;

        // 3. Запускаем новый.
        self.active = Some(new_profile.spawn());
        Ok(())
    }

    async fn stop_active(&mut self) {
        let Some(handle) = self.active.take() else { return };

        handle.cancel.cancel();

        let mut join = handle.join;
        if tokio::time::timeout(STOP_TIMEOUT, &mut join).await.is_err() {
            // Профиль завис. Прерываем принудительно, drop освободит ресурсы.
            join.abort();
        }
    }
}
