pub(super) fn program_owner(program: &str) -> Option<&str> {
    program.rsplitn(3, '/').nth(2)
}

#[cfg(test)]
#[path = "program_owner_tests.rs"]
mod tests;
