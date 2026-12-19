#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnseenProgram {
    pub program: String,
    pub reason: procio::UnseenWhy,
    pub met: Met,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Met {
    Building { workspace: String },
    Listing { root: String },
    Running { test: String },
}

impl UnseenProgram {
    pub fn new(unseen: &procio::Unseen, met: Met) -> Self {
        Self {
            program: unseen.program.display().to_string(),
            reason: unseen.why.clone(),
            met,
        }
    }
}
