#[derive(PartialEq)]
pub(crate) enum Class<'a> {
    Whole,
    Reach(&'a str),
}
