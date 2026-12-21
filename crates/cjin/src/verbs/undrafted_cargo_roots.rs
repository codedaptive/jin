use cjin_cases::RunnerConfig;
use std::collections::BTreeSet;

pub(crate) fn undrafted_cargo_roots(runners: &[RunnerConfig], left_out: &[String]) -> BTreeSet<String> {
    runners.iter().filter(|r| r.kind == "cargo")
        .flat_map(|r| r.roots.iter().map(move |root| format!("{}:{}", r.name, root.path)))
        .filter(|named| left_out.contains(named))
        .collect()
}
