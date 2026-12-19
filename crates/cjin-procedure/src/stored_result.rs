use cjin_report::Answer;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StoredResult {
    Answer(Answer),
    Missing(String),
    Nothing,
}
