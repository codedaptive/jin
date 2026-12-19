pub(crate) enum Cause<'a> {
    Listing(&'a str),
    Run(&'a str),
}
