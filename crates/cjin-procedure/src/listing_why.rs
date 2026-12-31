#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListingWhy {
    Clean,
    Failed(String),
}
