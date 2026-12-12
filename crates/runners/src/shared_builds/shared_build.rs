use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedBuild {
    pub checks: Vec<String>,
    pub words: Vec<String>,
    pub wall: Duration,
    pub built: bool,
}
