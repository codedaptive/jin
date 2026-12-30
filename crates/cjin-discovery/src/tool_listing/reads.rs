use super::ToolListing;
use cjin_rows::Row;
use cjin_runner::{Discovery, ListingError};

impl ToolListing {
    pub(crate) fn reads<'a>(&'a self, listed: &'a Result<Discovery, Box<ListingError>>) -> &'a [Row] {
        match listed.as_ref().map_err(|error| &**error) {
            Ok(found) => &found.rows,
            Err(ListingError::Failed { reads, .. }) => reads,
            Err(_) => &self.unfiled_reads,
        }
    }
}
