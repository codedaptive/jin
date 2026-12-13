#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Reached<'a> {
    Src { root: &'a str, filter: Option<String>, bin: bool },
    Test { target: &'a str, root: &'a str, filter: Option<String> },
}
