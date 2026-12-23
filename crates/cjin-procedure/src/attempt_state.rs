use std::collections::BTreeSet;

pub(crate) struct AttemptState<'a> {
    pub proved: &'a mut crate::Proved,
    pub unlistable: &'a mut bool,
    pub left_out_names: &'a mut BTreeSet<String>,
}
