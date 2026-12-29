//use super::{action_general::ActionGeneral};
use crate::profile_kind::ProfileKind;

#[derive(Debug, Clone)]
pub struct StateGeneral {
    pub selected_profile: ProfileKind,
}

impl Default for StateGeneral {
    fn default() -> Self {
        Self{
            selected_profile: ProfileKind::Editor,
        }
    }
}

impl StateGeneral {
    pub fn selecte_another_mode(&mut self, profile: ProfileKind) {
        self.selected_profile = profile;
    }
}