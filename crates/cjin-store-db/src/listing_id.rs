pub(super) fn listing_id(source: &str, key: &str) -> String {
    format!("{}:{source}{key}", source.len())
}

#[cfg(test)]
#[path = "listing_id_tests.rs"]
mod tests;
