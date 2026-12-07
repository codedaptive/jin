//! clean_plain: `ccjin clean`'s plain answer.

/// One `removed <path>` line per path in `removed`, in order, then the report line and `next: ccjin run`. The report
/// counts the logs (a path under `.jin/logs/`) and the moved results files (every other path) older than
/// `older_than_ms`, and says receipts are kept. The last line never suggests a shorter age: agents follow it.
pub fn clean_plain(removed: &[String], older_than_ms: u64) -> String {
    let age = age_word(older_than_ms);
    let mut out: String = removed.iter().map(|path| format!("removed {path}\n")).collect();
    if removed.is_empty() {
        out += &format!("ccjin clean: nothing in the store was older than {age}; receipts are kept\n");
    } else {
        let logs = removed.iter().filter(|path| path.starts_with(".jin/logs/")).count();
        let moved = removed.len() - logs;
        out += &format!(
            "ccjin clean: removed {} and {} older than {age}; receipts are kept\n",
            counted(logs, "log", "logs"),
            counted(moved, "moved results file", "moved results files"),
        );
    }
    out + "next: ccjin run\n"
}

/// `n` and the noun, singular for exactly one.
fn counted(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// `ms` in the largest of d, h, m and s that divides it whole, as `--older-than` takes it: `30d`, `90m`, `45s`.
fn age_word(ms: u64) -> String {
    let units = [(86_400_000, "d"), (3_600_000, "h"), (60_000, "m"), (1_000, "s")];
    match units.iter().find(|(unit_ms, _)| ms.is_multiple_of(*unit_ms)) {
        Some((unit_ms, unit)) => format!("{}{unit}", ms / unit_ms),
        None => format!("{ms}ms"),
    }
}
