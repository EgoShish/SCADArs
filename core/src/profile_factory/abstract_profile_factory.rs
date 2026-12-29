use tokio::sync::mpsc;

use crate::profile::Profile;
use crate::profile_kind::ProfileKind;
use crate::composition_root::RootCommand;

use super::factory::{GeneralFactory};

pub trait ProfileFactory {
    // Создаёт модули, связывает их типизированными каналами и возвращает готовый профиль. 
    // Ничего не запускает.
    fn build(&self, root_tx: mpsc::Sender<RootCommand>) -> anyhow::Result<Profile>;
}

pub fn factory_for(profile: ProfileKind) -> Box<dyn ProfileFactory> {
    match profile {
        ProfileKind::General => Box::new(GeneralFactory),
        ProfileKind::Editor => Box::new(GeneralFactory),
        ProfileKind::Hmi => Box::new(GeneralFactory),
        ProfileKind::Server => Box::new(GeneralFactory),
    }
}