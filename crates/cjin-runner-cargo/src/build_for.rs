#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum BuildFor<'a> {
    Run,
    Prebuild,
    Listing(&'a str),
}
