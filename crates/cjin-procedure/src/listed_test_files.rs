mod lookup;
mod place;
#[cfg(test)]
mod place_tests;
mod possible;
#[cfg(test)]
mod possible_tests;

use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(crate) struct ListedTestFiles {
    pub holders: BTreeMap<String, String>,
    pub candidates: BTreeSet<String>,
    pub members: BTreeSet<String>,
    pub products: BTreeSet<String>,
    pub answered: BTreeSet<String>,
}
