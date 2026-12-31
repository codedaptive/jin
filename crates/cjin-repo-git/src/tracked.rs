use crate::place::Place;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Tracked {
    pub(crate) path: String,
    pub(crate) mode: String,
    pub(crate) id: String,
    pub(crate) place: Place,
}
