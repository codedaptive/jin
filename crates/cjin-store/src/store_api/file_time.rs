#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileTime<'a> {
    pub source: &'a str,
    pub file: &'a str,
    pub duration_ms: i64,
}
