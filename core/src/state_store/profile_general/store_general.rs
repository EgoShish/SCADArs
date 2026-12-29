use anyhow::Result;
use async_trait::async_trait;
use tokio::sync::mpsc;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::watch;

use crate::composition_root::RootCommand;
use crate::module::{Module, ModuleContext};
use super::{action_general::ActionGeneral, state_general::StateGeneral};

pub struct StoreGeneral {
    state: StateGeneral,
    action_rx: UnboundedReceiver<ActionGeneral>,
    state_tx: watch::Sender<StateGeneral>,
    root_tx: mpsc::Sender<RootCommand>,
}

impl StoreGeneral {
    pub fn new(
        state: StateGeneral,
        action_rx: UnboundedReceiver<ActionGeneral>,
        state_tx: watch::Sender<StateGeneral>,
        root_tx: mpsc::Sender<RootCommand>,
    ) -> Self {
        Self { state, action_rx, state_tx, root_tx }
    }
}

#[async_trait]
impl Module for StoreGeneral {
    fn name(&self) -> &'static str { "store_general" }

    async fn run(mut self: Box<Self>, ctx: ModuleContext) -> Result<()> {
        self.state_tx.send(self.state.clone())?;

        loop {
            tokio::select! {
                _ = ctx.cancel.cancelled() => break,

                maybe_action = self.action_rx.recv() => {
                    let Some(action) = maybe_action else { break }; // TUI закрылся

                    match action {
                        ActionGeneral::SelectProfile(p) => {
                            self.state.selected_profile = p;
                        }
                        ActionGeneral::Start => {
                        self.root_tx
                                .send(RootCommand::SwitchTo(self.state.selected_profile))
                                .await?;
                        }
                        ActionGeneral::Exit => {
                            self.root_tx.send(RootCommand::Exit).await?;
                        }
                    }

                    self.state_tx.send(self.state.clone())?;
                }
            }
        }
        Ok(())
    }
}