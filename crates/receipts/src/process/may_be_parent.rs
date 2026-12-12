pub(super) fn may_be_parent(parent_started: Option<u64>, child_started: Option<u64>) -> bool {
    !matches!((parent_started, child_started), (Some(parent), Some(child)) if parent > child)
}
