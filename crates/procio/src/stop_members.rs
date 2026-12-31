use crate::process_row::ProcessRow;
use crate::tree_of::tree_of;

pub(crate) fn stop_members(
    rows: &[ProcessRow],
    root: u32,
    recorded_after_reap: Option<&[u32]>,
    known: Vec<u32>,
) -> Vec<u32> {
    let mut members = match recorded_after_reap {
        Some(recorded) => recorded.to_vec(),
        None => {
            let mut rows = rows.to_vec();
            for row in rows.iter_mut().filter(|row| known.contains(&row.pid)) {
                row.pgid = root;
            }
            let mut tree = tree_of(&rows, root);
            tree.retain(|&pid| rows.iter().any(|row| row.pid == pid && !row.zombie));
            tree
        }
    };
    for pid in known {
        if pid > 1 && pid != root && !members.contains(&pid) {
            members.push(pid);
        }
    }
    members
}

#[cfg(test)]
#[path = "stop_members_tests.rs"]
mod tests;
