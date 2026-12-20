pub fn same_build(recorded: Option<&str>, running: Option<&str>) -> bool {
    recorded.is_some() && recorded == running
}

#[cfg(test)]
#[path = "same_build_tests.rs"]
mod tests;
