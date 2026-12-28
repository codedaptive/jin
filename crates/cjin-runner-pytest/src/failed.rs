#[derive(Debug, PartialEq)]
pub(crate) enum Failed {
    Exit,
    Incomplete(String),
}
