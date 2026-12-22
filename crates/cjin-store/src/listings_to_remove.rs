use crate::KEPT_CODES;
use std::collections::BTreeSet;

pub fn listings_to_remove(listings: &[(String, i64)]) -> BTreeSet<String> {
    if listings.len() <= KEPT_CODES {
        return BTreeSet::new();
    }
    let mut times: Vec<_> = listings.iter().map(|(_, time)| *time).collect();
    let (_, boundary, _) = times.select_nth_unstable_by(KEPT_CODES - 1, |a, b| b.cmp(a));
    listings.iter()
        .filter(|(_, time)| *time < *boundary)
        .map(|(key, _)| key.clone())
        .collect()
}

#[cfg(test)]
#[path = "listings_to_remove_tests.rs"]
mod tests;
