use crate::region_statuses::region_statuses;

pub fn cargo_clear_failed(output: &str, names: &[&str]) -> Vec<bool> {
    let own = crate::own_transcript::own_transcript(output);
    let lines: Vec<&str> = own.lines().collect();
    names.iter().map(|name| {
        let failed = format!("test {name} ... FAILED");
        lines.iter().position(|line| *line == failed)
            .is_some_and(|test| region_statuses(&lines, test).all(|(_, kind)| kind == "fail"))
    }).collect()
}
