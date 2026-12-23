use std::collections::BTreeSet;

pub(crate) struct AttemptState<'a> {
    pub launched: &'a mut usize,
    pub unlistable: &'a mut bool,
    pub left_out_names: &'a mut BTreeSet<String>,
}
