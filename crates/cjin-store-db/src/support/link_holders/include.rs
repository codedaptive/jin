use super::IndexedDigests;

impl IndexedDigests {
    pub(super) fn include(&mut self, digest: &str, position: i64) {
        if self.damaged.contains_key(&position) {
            self.damaged_by_digest.entry(digest.into()).or_default().push(position);
        }
        self.digests.insert(digest.into());
    }
}
