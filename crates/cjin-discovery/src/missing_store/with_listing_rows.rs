use super::MissingStore;
use cjin_rows::RowSource;

impl<'a> MissingStore<'a> {
    pub fn with_listing_rows(mut self, rows: &'a (dyn RowSource + Sync)) -> Self {
        self.listing_rows = Some(rows);
        self
    }
}
