use super::{action_general::ActionGeneral};
use crate::{state_store::profiles::Profiles};

#[derive(Debug, Clone)]
pub struct StateGeneral {
    pub selected_profile: Profiles,
}

impl Default for StateGeneral {
    fn default() -> Self {
        Self{
            selected_profile: Profiles::Editor,
        }
    }
}

impl StateGeneral {
    pub fn selecte_another_mode(&mut self, profile: Profiles) {
        self.selected_profile = profile;
    }
}