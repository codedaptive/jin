use super::{may_be_parent::may_be_parent, parent_pid, process_started};

pub(crate) fn is_ancestor(pid: u32) -> bool {
    let mut current = std::process::id();
    if pid == 0 || pid == current {
        return false;
    }
    let mut seen = std::collections::HashSet::new();
    for _ in 0..1024 {
        if current <= 1 || !seen.insert(current) {
            return false;
        }
        let Some(parent) = parent_pid(current) else {
            return false;
        };
        if !may_be_parent(process_started(parent), process_started(current)) {
            return false;
        }
        if parent == pid {
            return true;
        }
        current = parent;
    }
    false
}
