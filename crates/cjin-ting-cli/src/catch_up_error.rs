use cjin_ting::TingError;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum CatchUpError {
    Behind(String),
    NotAsked,
    Unchanged(TingError),
}
