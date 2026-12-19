use crate::select::Selection;

#[derive(Clone)]
pub(crate) enum Decision {
    Holds(String),
    Picked(Selection),
}
