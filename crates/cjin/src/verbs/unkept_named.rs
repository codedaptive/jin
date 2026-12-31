pub(super) fn unkept_named(refused: &cjin_discovery::Refused) -> Vec<String> {
    let roots = cjin_discovery::unkept_lines(refused).into_iter().map(str::to_owned);
    let faults = cjin_discovery::went_around_in_order(refused).into_iter()
        .flat_map(|met| [met.cause.clone(), met.fault.line()]);
    let mut lines = Vec::new();
    for line in roots.chain(faults) {
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    lines
}

#[cfg(test)]
#[path = "unkept_named_tests.rs"]
mod tests;
