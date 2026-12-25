use crate::Live;

type Tools = Vec<(String, String)>;
type Versions = Vec<((String, String), Tools)>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prune {
    pub versions: Versions,
    pub live: Option<Live>,
}
