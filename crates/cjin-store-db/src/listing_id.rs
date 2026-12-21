pub(super) fn listing_id(source: &str, key: &str) -> String {
    format!("{}:{source}{key}", source.len())
}

#[cfg(test)]
mod tests {
    use super::listing_id;

    #[test]
    fn distinct_listings_cannot_share_a_hold() {
        for separator in ["", "\n", ":"] {
            assert_ne!(listing_id("a", &format!("b{separator}c")), listing_id(&format!("a{separator}b"), "c"));
        }
    }
}
