use super::Newest;

impl Newest {
    pub fn key(&self) -> &str {
        match self {
            Newest::Usable(key) | Newest::Unusable(key) => key,
        }
    }
}

#[cfg(test)]
#[path = "newest_key_tests.rs"]
mod tests;
