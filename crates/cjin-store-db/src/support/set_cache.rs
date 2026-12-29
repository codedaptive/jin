use super::input_owners::InputOwners;
use cjin_rows::Row;
use cjin_store::SharedRows;
use std::collections::HashMap;

#[derive(Default)]
pub(crate) struct SetCache {
    pub(super) sets: HashMap<String, Option<SharedRows>>,
    pub(super) rows: HashMap<usize, Option<Row>>,
    pub(super) owners: InputOwners,
}

#[cfg(test)]
#[path = "set_cache_tests.rs"]
mod tests;
