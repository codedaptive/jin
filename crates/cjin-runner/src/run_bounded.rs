use crate::Ended;
use std::process::Command;

pub fn run_bounded(command: &mut Command) -> Result<Ended, String> {
    let (limit, bounded) = crate::build_limit();
    crate::run_bounded_within(command, limit, bounded)
}
