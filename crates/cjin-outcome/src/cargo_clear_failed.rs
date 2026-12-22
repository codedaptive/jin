use crate::region_statuses::region_statuses;

pub fn cargo_clear_failed(output: &str, names: &[&str]) -> Vec<bool> {
    let own = crate::own_transcript::own_transcript(output);
    let lines: Vec<&str> = own.lines().collect();
    let visible = crate::mask_quoted_failure::mask_quoted_failure(&lines);
    names.iter().map(|name| {
        let failed = format!("test {name} ... FAILED");
        visible.iter().position(|line| *line == failed)
            .is_some_and(|test| region_statuses(&visible, test).all(|(_, kind)| kind == "fail"))
    }).collect()
}

#[cfg(test)]
#[path = "cargo_clear_failed_tests.rs"]
mod tests;
