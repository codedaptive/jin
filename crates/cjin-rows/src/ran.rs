#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ran<'a> {
    Test { id: &'a str, tests_left: &'a [String] },
    Listing { root: &'a str, tests_left: &'a [String] },
}
