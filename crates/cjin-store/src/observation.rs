#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    pub id: String,
    pub outcome: String,
    pub cjin: Option<String>,
}
