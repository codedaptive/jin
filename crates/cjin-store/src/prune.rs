use crate::Live;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prune {
    pub versions: Vec<(String, Vec<(String, String)>)>,
    pub live: Option<Live>,
}
