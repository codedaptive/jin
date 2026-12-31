use super::{Unread, UnreadKind};
use std::fmt::{Display, Formatter, Result};

impl Display for Unread {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let what = match &self.kind {
            UnreadKind::CallRecord => "a call record",
            UnreadKind::EnvDigestRewritten { variable } => {
                return write!(f, "{}: {variable}: {}", self.name, self.reason);
            }
            UnreadKind::Hold => "a hold",
            UnreadKind::InputRecord => {
                return write!(f, "{}: an input Jin cannot read ({})", self.name, self.reason);
            }
            UnreadKind::Receipt => {
                return write!(f, "{}: a receipt Jin cannot read ({}); it is missing", self.name, self.reason);
            }
            UnreadKind::ResultRecord { meaning, .. } | UnreadKind::StoredRecord { meaning } => {
                return write!(f, "{}: a stored record cannot be read ({}); {meaning}", self.name, self.reason);
            }
        };
        write!(f, "{what} Jin cannot read ({}); it holds nothing", self.reason)
    }
}
