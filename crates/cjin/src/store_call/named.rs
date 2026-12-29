#[derive(PartialEq, Eq, Hash)]
pub(super) enum Named {
    Newest(String, String),
    Forget(String),
    Result(String),
}
