use crate::Observation;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Counted<'a> {
    Kept {
        kept: Vec<&'a Observation>,
        unread: Vec<(String, String)>,
    },
    Missing(Vec<(String, String)>),
    Skipped(&'a Observation),
}
