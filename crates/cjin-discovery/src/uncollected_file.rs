#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UncollectedFile {
    pub source: String,
    pub root: String,
    pub tool: String,
    pub path: String,
    pub output: String,
    pub stranded: Vec<String>,
}
