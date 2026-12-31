use crate::listing_cut::ListingCut;

impl ListingCut {
    pub(crate) fn walk_rank(&self, source: &str) -> usize {
        self.visited.iter().position(|root| root == source).unwrap_or(self.visited.len())
    }
}
