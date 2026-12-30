#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedRun {
    pub id: String,
    pub result_ids: Vec<String>,
}
