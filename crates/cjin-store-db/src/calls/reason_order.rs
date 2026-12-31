use std::collections::BTreeSet;

const REASONS: [&str; 18] = [
    "it has no id",
    "it has no process id",
    "its process id cannot be read",
    "it has no start time",
    "its start time cannot be read",
    "it has no folder",
    "its folder cannot be read",
    "it has no kind",
    "its kind cannot be read",
    "it has no last write time",
    "its last write time cannot be read",
    "its commit cannot be read",
    "its holder cannot be read",
    "its call cannot be read",
    "what it holds cannot be read",
    "its id cannot be read",
    "its time cannot be read",
    "its listing cannot be read",
];

pub(super) fn reason_order(joined: &str) -> String {
    let ranked: BTreeSet<(usize, &str)> = joined
        .split("; ")
        .map(|reason| (REASONS.iter().position(|known| *known == reason).unwrap_or(REASONS.len()), reason))
        .collect();
    ranked.into_iter().map(|(_, reason)| reason).collect::<Vec<_>>().join("; ")
}

#[cfg(test)]
#[path = "reason_order_tests.rs"]
mod tests;
