use super::init_listed::Unplaced;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) type Listed = (BTreeSet<String>, Vec<String>, Unplaced, BTreeMap<String, BTreeSet<String>>, BTreeSet<String>);
