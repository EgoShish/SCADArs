use crate::{profile_kind::ProfileKind};

pub enum ActionGeneral {
    SelectProfile(ProfileKind),
    Start,
    Exit,
}