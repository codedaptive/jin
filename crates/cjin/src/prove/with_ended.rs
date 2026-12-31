use super::bound::Bound;

impl Bound {
    pub(super) fn with_ended(mut self, ended: fn() -> u64) -> Bound {
        self.ended = ended;
        self
    }
}
