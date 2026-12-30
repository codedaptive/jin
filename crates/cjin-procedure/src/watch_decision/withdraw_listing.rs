use super::WatchDecision;

impl WatchDecision {
    pub fn withdraw_listing(&self, id: &str) -> bool {
        self.told || self.lost_listings.contains(id) || self.listings.contains_key(id)
    }
}

#[cfg(test)]
#[path = "withdraw_listing_tests.rs"]
mod tests;
