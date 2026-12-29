#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Newest {
    Usable(String),
    Unusable(String),
}

impl Newest {
    pub fn usable(&self) -> Option<&str> {
        match self {
            Newest::Usable(key) => Some(key),
            Newest::Unusable(_) => None,
        }
    }
}

#[cfg(test)]
#[path = "newest_tests.rs"]
mod tests;
