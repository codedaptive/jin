use cjin_ting::Declaration;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) type Placed = BTreeMap<(String, BTreeSet<String>), BTreeMap<String, Vec<Declaration>>>;
