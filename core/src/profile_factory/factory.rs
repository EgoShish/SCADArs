use tokio::sync::mpsc;
use tokio::sync::watch; 

use crate::module::Module;
use crate::profile::Profile;
use crate::profile_kind::ProfileKind;
use crate::composition_root::RootCommand;

use super::abstract_profile_factory::ProfileFactory;

use crate::state_store::profile_general::{
    action_general::ActionGeneral, 
    state_general::StateGeneral,
    store_general::StoreGeneral,
};
use crate::tui::profile_general::{
    tui_general::TuiGeneral,
};
/*
use crate::state_store::profile_editor::{
    action_editor::ActionEditor, 
    state_editor::StateEditor,
    store_editor::StoreEditor,
};
*/

pub struct GeneralFactory;

impl ProfileFactory for GeneralFactory {
    fn build(&self, root_tx: mpsc::Sender<RootCommand>) -> anyhow::Result<Profile> {
        // создаем каналы и связываем
        let state = StateGeneral::default();
        let (action_tx, action_rx) = mpsc::unbounded_channel::<ActionGeneral>();
        let (state_tx, state_rx) = watch::channel(state.clone());

        let modules: Vec<Box<dyn Module>> = vec![
            Box::new(StoreGeneral::new(state, action_rx, state_tx, root_tx)),
            Box::new(TuiGeneral::new(state_rx.clone(), action_tx.clone())),
        ];

        Ok(Profile::new(ProfileKind::General, modules))
    }
}
/*
pub struct EditorFactory;

impl ProfileFactory for EditorFactory {
    fn build(&self, root_tx: mpsc::Sender<RootCommand>) -> anyhow::Result<Profile> {
        // создаем каналы и связываем
        let (action_tx, action_rx) = mpsc::unbounded_channel::<ActionEditor>();
        let (state_tx, state_rx) = watch::channel(StateEditor::default());

        let modules: Vec<Box<dyn Module>> = vec![
            Box::new(StoreEditor::new(action_rx, state_tx, root_tx)),
            Box::new(TuiEditor::new(state_rx.clone(), action_tx.clone())),
        ];

        Ok(Profile::new(ProfileKind::Editor, modules))
    }
}
*/
// pub struct ServerFactory;
// pub struct HmiFactory;