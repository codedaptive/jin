use crate::process_start::process_start;
use crate::start::Start;

pub fn process_start_at(pid: u32) -> Option<u128> {
    match process_start(pid) {
        Start::At(n) => Some(n),
        Start::Gone | Start::Unknown => None,
    }
}

#[cfg(test)]
#[path = "process_start_at_tests.rs"]
mod tests;
