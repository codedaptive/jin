/// A test identified by declaration or path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TestFile {
    /// Repository-relative path with forward slashes.
    pub path: String,
    /// The declared word, absent for path-only matches.
    pub level: Option<String>,
}

mod new;
