use cjin_cases::READ_ONLY_REFUSAL;
use cjin_store::ReadOnlyRefusal;

pub(crate) fn read_only_refused(text: &str) -> bool {
    let start = format!("{READ_ONLY_REFUSAL} (");
    ReadOnlyRefusal::of(text).is_some()
        || text.lines().any(|line| {
            let line = line.strip_prefix("4:").or_else(|| line.strip_prefix("1:")).unwrap_or(line);
            line.strip_prefix("finding: ").unwrap_or(line).starts_with(&start)
        })
}

#[cfg(test)]
#[path = "read_only_refused_tests.rs"]
mod tests;
