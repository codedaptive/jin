use super::{Unread, UnreadKind};
use std::fmt::{Display, Formatter, Result};

impl Display for Unread {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let what = match self.kind {
            UnreadKind::CallRecord => "a call record",
            UnreadKind::Hold => "a hold",
        };
        write!(f, "{what} Jin cannot read ({}); it holds nothing", self.reason)
    }
}
