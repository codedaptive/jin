use std::collections::HashSet;

pub(crate) fn mask_quoted_failure<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    let names: HashSet<_> = lines.iter().filter_map(|line| {
        let (name, _) = line.strip_prefix("test ")?.split_once(" ...")?;
        Some(name)
    }).collect();
    let mut quoted = false;
    lines.iter().map(|&line| {
        if line == "failures:" {
            quoted = false;
        } else if let Some(name) = line.strip_prefix("---- ").and_then(|s| s.strip_suffix(" stdout ----")) {
            quoted = names.contains(name);
        }
        if quoted { "" } else { line }
    }).collect()
}

#[cfg(test)]
#[path = "mask_quoted_failure_tests.rs"]
mod tests;
