#[derive(Clone, Copy)]
pub struct UnsettledListingNote<'a> {
    pub identity: &'a [String],
    pub message: &'a str,
}
