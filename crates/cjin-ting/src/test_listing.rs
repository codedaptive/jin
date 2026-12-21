use crate::TestFile;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TestListing {
    pub files: Vec<TestFile>,
    pub stale: Vec<String>,
}
