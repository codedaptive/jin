use crate::bounded_rows::BoundedRows;
use crate::scope::Scope;
use crate::World;
use cjin_discovery::MissingStore;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct Walk<'a> {
    pub(crate) world: &'a World<'a>,
    pub(crate) scope: Scope,
    pub(crate) base: std::time::Instant,
    pub(crate) bounded: &'a BoundedRows<'a>,
    pub(crate) store: &'a MissingStore<'a>,
    pub(crate) unsettled: BTreeSet<String>,
    pub(crate) nodes: Vec<String>,
    pub(crate) failures: BTreeMap<String, Vec<(String, String)>>,
    pub(crate) unkept: BTreeMap<String, Vec<String>>,
}
