use super::init_listed::Unplaced;
use std::collections::BTreeSet;

pub(crate) type Listed = (BTreeSet<String>, Vec<String>, Unplaced);
