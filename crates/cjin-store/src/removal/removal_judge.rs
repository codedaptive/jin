use crate::RunnerKinds;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub struct RemovalJudge<'a> {
    pub kinds: &'a RunnerKinds,
    pub current: &'a BTreeMap<(String, String), i64>,
}
