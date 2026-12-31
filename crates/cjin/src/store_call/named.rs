#[derive(PartialEq, Eq, Hash)]
pub(crate) enum Named {
    Newest(String, String),
    Forget(String),
    Result(String),
}
