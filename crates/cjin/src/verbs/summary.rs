//! The repository summary `cjin show` ends with (spec section 11).

use crate::rows::WT;
use crate::store::all_registrations;
use ccsrv_db::Db;

/// The median number of worktree files per test (newest registration of each), and the five broadest tests.
pub fn summary(db: &Db) -> Result<Vec<String>, String> {
    let regs = all_registrations(db)?;
    let groups = crate::store::all_groups(db)?;
    let mut sizes: Vec<(usize, &String)> = regs
        .by_test
        .iter()
        .filter_map(|(test, keys)| keys.values().map(|rows| crate::rows::expand_groups(rows, &groups).iter().filter(|r| r.kind == WT).count()).max().map(|n| (n, test)))
        .collect();
    if sizes.is_empty() {
        return Ok(vec!["No test is recorded.".into()]);
    }
    sizes.sort();
    let median = sizes[sizes.len() / 2].0;
    let mut out = vec![format!("{} tests; a test reads a median of {median} worktree files.", sizes.len())];
    out.push("Broadest tests:".into());
    out.extend(sizes.iter().rev().take(5).map(|(n, t)| format!("  {n} files: {t}")));
    Ok(out)
}
