use super::Cargo;

impl<'a> Cargo<'a> {
    pub fn listing_only(mut self) -> Self {
        self.listing_only = true;
        self.reads = None;
        self
    }
}
