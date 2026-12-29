mod composition_root;
mod module;
mod profile;
mod profile_factory;
mod profile_kind;
mod state_store;
mod tui;
mod termination;

use composition_root::CompositionRoot;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    CompositionRoot::new().run().await
}