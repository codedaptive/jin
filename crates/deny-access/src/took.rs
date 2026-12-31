use std::io::ErrorKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Took {
    Denied,
    StillReads,
    ProbeFailed(ErrorKind),
    SetFailed(String),
    Link,
}
