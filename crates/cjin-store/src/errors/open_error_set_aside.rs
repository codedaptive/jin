use super::OpenError;
use crate::SetAside;

impl OpenError {
    pub fn set_aside(&self) -> Option<&SetAside> {
        match self {
            Self::AfterSetAside { set_aside, .. } => Some(set_aside),
            Self::WithUnread { error, .. } => error.set_aside(),
            _ => None,
        }
    }
}
