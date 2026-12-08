use std::ffi::OsString;

use procio::Cmd;

use super::vitest_probe_plan::vitest_probe_plan;
use crate::runner::ProbePlan::{self, Ask, Unreadable};

#[test]
fn vitest_is_unreadable_where_jin_cannot_tell_which_vitest_runs() {
    let rows: [(&str, &str, &[&str], ProbePlan); 8] = [
        ("node vitest bin", "vitest", &["node", "node_modules/.bin/vitest", "run"], Ask),
        ("node flag, vitest bin", "vitest", &["node", "--no-warnings", "node_modules/.bin/vitest", "run"], Ask),
        ("npx", "vitest", &["npx", "vitest", "run"], Ask),
        ("yarn", "vitest", &["yarn", "vitest", "run"], Ask),
        ("the node tool", "node", &["node", "scripts/test.js", "run"], Ask),
        ("node another script", "vitest", &["node", "scripts/test.js", "run"], Unreadable),
        ("sh -c", "vitest", &["sh", "-c", "vitest run"], Unreadable),
        ("make", "vitest", &["make", "test"], Unreadable),
    ];
    let mut failures = Vec::new();
    for (label, tool, words, expected) in rows {
        let base = Cmd { args: words[1..].iter().map(OsString::from).collect(), ..Cmd::new(words[0]) };
        let plan = vitest_probe_plan(tool, &base, &|_| None);
        if plan != expected {
            failures.push(format!("{label}: {plan:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
