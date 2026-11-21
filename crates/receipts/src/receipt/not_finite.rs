use std::fmt;

/// A number in a receipt that is NaN or infinite, by its name. serde_json writes such a value as `null`, and
/// `null` does not read back as a number, so a receipt holding one would be written and then refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotFinite {
    pub name: String,
}

impl fmt::Display for NotFinite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} is not a finite number", self.name)
    }
}
