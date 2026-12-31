use std::collections::HashMap;

pub(crate) fn same_start(
    pids: &[u32], starts: &mut HashMap<u32, u128>, start: &dyn Fn(u32) -> Option<u128>,
) -> Vec<u32> {
    pids.iter().copied().filter(|&pid| {
        start(pid).is_some_and(|now| *starts.entry(pid).or_insert(now) == now)
    }).collect()
}

#[cfg(test)]
#[path = "same_start_tests.rs"]
mod tests;
