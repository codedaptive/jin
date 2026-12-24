#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recorded<'a> {
    Missing,
    Uncomparable,
    Hash(&'a str),
}
