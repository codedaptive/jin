use cjin_runner::ListingError;

#[derive(Clone, Debug)]
pub(crate) enum BuildError {
    Listing(ListingError),
    Changed(String),
}

mod from_listing;
mod from_str;
mod from_string;
mod into_listing;
mod into_run;
