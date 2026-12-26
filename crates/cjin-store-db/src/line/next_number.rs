pub(crate) fn next_number(line: &[u32]) -> u32 {
    line.last().map_or(1, |highest| highest + 1)
}

#[cfg(test)]
#[path = "next_number_tests.rs"]
mod tests;
