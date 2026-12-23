use super::ReadOnlyRefusal;
use std::fmt;

impl fmt::Display for ReadOnlyRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", Self::TAG, self.call)
    }
}
