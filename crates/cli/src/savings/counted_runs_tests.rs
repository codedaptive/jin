use std::collections::HashSet;

use super::{counted_runs, savings_from, RunCount};

type Key = (String, String, String);

/// One rule-2 case: its name, the call's counts, the ledger before it, the checks it should keep.
type Row<'a> = (&'a str, Vec<RunCount>, Vec<Key>, Vec<&'a str>);

fn count(check: &str, receipt: &str, chars: u64) -> RunCount {
    RunCount { check: check.into(), receipt: receipt.into(), chars, ..Default::default() }
}

fn key(session: &str, check: &str, receipt: &str) -> Key {
    (session.into(), check.into(), receipt.into())
}

/// Runs `counted_runs` with a ledger already holding `credited`; returns what it kept and every key `claim` was asked.
fn run(session: Option<&str>, counts: &[RunCount], credited: &[Key]) -> (Vec<RunCount>, Vec<Key>) {
    let mut ledger: HashSet<Key> = credited.iter().cloned().collect();
    let mut asked = Vec::new();
    let kept = counted_runs(session, counts, &mut |session, count| {
        let k = key(session, &count.check, &count.receipt);
        asked.push(k.clone());
        ledger.insert(k)
    });
    (kept, asked)
}

fn checks(kept: &[RunCount]) -> Vec<&str> {
    kept.iter().map(|c| c.check.as_str()).collect()
}

#[test]
fn rule_1_no_session_counts_nothing_and_asks_nothing() {
    let counts = [count("unit", "r1", 100), count("lint", "r2", 50)];
    for (name, session) in [("unset", None), ("empty", Some(""))] {
        let (kept, asked) = run(session, &counts, &[]);
        assert!(kept.is_empty(), "{name}");
        assert!(asked.is_empty(), "{name}");
    }
}

#[test]
fn rule_2_each_receipt_counts_once_per_session() {
    let rows: [Row; 4] = [
        ("fresh receipts all count", vec![count("unit", "r1", 1), count("lint", "r2", 1)], vec![], vec!["unit", "lint"]),
        ("the same receipt twice counts once", vec![count("unit", "r1", 1), count("unit", "r1", 1)], vec![], vec!["unit"]),
        ("a new receipt of the same check counts again", vec![count("unit", "r1", 1), count("unit", "r2", 1)], vec![], vec!["unit", "unit"]),
        ("a receipt credited earlier this session counts nothing", vec![count("unit", "r1", 1), count("lint", "r2", 1)], vec![key("s1", "unit", "r1")], vec!["lint"]),
    ];
    for (name, counts, credited, expected) in rows {
        let (kept, _) = run(Some("s1"), &counts, &credited);
        assert_eq!(checks(&kept), expected, "{name}");
    }
}

#[test]
fn rule_3_at_most_eight_counted_and_the_rest_not_claimed() {
    let ten: Vec<RunCount> = (0..10).map(|i| count(&format!("c{i}"), &format!("r{i}"), 1)).collect();
    let rows = [
        ("ten fresh: the first eight, eight asked", vec![], vec!["c0", "c1", "c2", "c3", "c4", "c5", "c6", "c7"], 8),
        (
            "two already credited: the next eight, all ten asked",
            vec![key("s1", "c0", "r0"), key("s1", "c1", "r1")],
            vec!["c2", "c3", "c4", "c5", "c6", "c7", "c8", "c9"],
            10,
        ),
    ];
    for (name, credited, expected, asked_len) in rows {
        let (kept, asked) = run(Some("s1"), &ten, &credited);
        assert_eq!(checks(&kept), expected, "{name}");
        assert_eq!(asked.len(), asked_len, "{name}");
    }
    let (_, asked) = run(Some("s1"), &ten, &[]);
    assert!(!asked.contains(&key("s1", "c8", "r8")));
    assert!(!asked.contains(&key("s1", "c9", "r9")));
}

#[test]
fn rule_4_kept_counts_are_unchanged_and_the_baseline_is_their_raw_output() {
    let counts = [
        RunCount { check: "unit".into(), chars: 4_000, started_ms: 0, wall_seconds: Some(30.0), ran: true, receipt: "r1".into() },
        RunCount { check: "lint".into(), chars: 1_200, started_ms: 0, wall_seconds: Some(7.0), ran: false, receipt: "r2".into() },
        RunCount { check: "doc".into(), chars: 300, started_ms: 10_000, wall_seconds: Some(2.0), ran: false, receipt: "r3".into() },
    ];
    let (kept, _) = run(Some("s1"), &counts, &[key("s1", "lint", "r2")]);
    assert_eq!(kept, [counts[0].clone(), counts[2].clone()]);
    assert_eq!(savings_from(&kept, 0).baseline_chars, 4_300);
}
