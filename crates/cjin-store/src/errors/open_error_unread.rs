use super::OpenError;
use crate::Unread;

impl OpenError {
    pub fn unread_calls(&self) -> &[Unread] {
        match self {
            Self::WithUnread { unread, .. } => unread,
            _ => &[],
        }
    }
}
