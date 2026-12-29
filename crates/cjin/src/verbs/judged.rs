use cjin_store::Observation;

#[derive(Default)]
pub(super) struct Judged<'a> {
    pub(super) pooled: Vec<&'a Observation>,
    pub(super) held: Vec<String>,
    pub(super) reasons: String,
    pub(super) ids: Vec<String>,
}
