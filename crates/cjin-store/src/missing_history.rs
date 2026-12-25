use crate::Observation;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingHistory {
    pub unread: Vec<(String, String)>,
    pub readable: Vec<Observation>,
}
