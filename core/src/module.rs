use anyhow::Result;
use async_trait::async_trait;
use tokio_util::sync::CancellationToken;
use crate::composition_root::RootCommand;

#[derive(Clone)]
pub struct ModuleContext {
    pub cancel: CancellationToken,
}

#[async_trait]
pub trait Module: Send + 'static {
    /// Имя модуля для диагностики и логирования.
    fn name(&self) -> &'static str;

    /// Запускает основной цикл работы модуля.
    async fn run(self: Box<Self>, ctx: ModuleContext) -> Result<()>;
}