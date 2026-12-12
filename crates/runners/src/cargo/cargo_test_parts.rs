#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CargoTestParts {
    pub(crate) prefix: Vec<String>,
    pub(crate) shared: Vec<String>,
    pub(crate) packages: Vec<String>,
    pub(crate) targets: Vec<Vec<String>>,
}
