use crate::{state_store::profiles::Profiles};

pub enum ActionGeneral {
    SelectProfile(Profiles),
    Start,
    Exit,
}