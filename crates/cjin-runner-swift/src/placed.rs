use cjin_ting::{Declaration, NotReady};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) type Placed = BTreeMap<(String, BTreeSet<String>), BTreeMap<String, Result<Vec<Declaration>, NotReady>>>;
