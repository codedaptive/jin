use super::{stats_from, Stats, StatsTotals};

const RUN: &str = r#"{"time":"1970-01-01T00:00:01Z","top":"/work/zeta","folder":"/work/zeta","checks":[{"id":"a","receipt":"r","answered":false,"verdict":"proven","started_ms":0,"wall_seconds":2}]}"#;
const ANSWER: &str = r#"{"time":"1970-01-01T00:00:02Z","top":"/work/zeta","folder":"/work/zeta","checks":[{"id":"a","receipt":"r","answered":true,"verdict":"proven","started_ms":0,"wall_seconds":2}]}"#;
const SESSION_A: &str = r#"{"time":"1970-01-01T00:00:02Z","top":null,"folder":"/work","session":"one","checks":[{"id":"a","receipt":"r","answered":true,"verdict":"proven","started_ms":0,"wall_seconds":2}]}"#;
const SESSION_B: &str = r#"{"time":"1970-01-01T00:00:02Z","top":null,"folder":"/work","session":"two","checks":[{"id":"a","receipt":"r","answered":true,"verdict":"proven","started_ms":0,"wall_seconds":2}]}"#;
const TWO: &str = r#"{"time":"1970-01-01T00:00:02Z","top":null,"folder":"/work","checks":[{"id":"a","receipt":"r","answered":true,"verdict":"proven","started_ms":0,"wall_seconds":2},{"id":"b","receipt":"r","answered":true,"verdict":"proven","started_ms":1000,"wall_seconds":2}]}"#;
const A: &str = r#"{"time":"1970-01-01T00:00:02Z","top":null,"folder":"/work","checks":[{"id":"a","receipt":"r","answered":true,"verdict":"proven","started_ms":0,"wall_seconds":2}]}"#;
const B: &str = r#"{"time":"1970-01-01T00:00:02Z","top":null,"folder":"/work","checks":[{"id":"b","receipt":"r","answered":true,"verdict":"proven","started_ms":1000,"wall_seconds":2}]}"#;
const UNMEASURED: &str = r#"{"time":"1970-01-01T00:00:02Z","top":null,"folder":"/work","checks":[{"id":"a","receipt":"r","answered":true,"verdict":"proven","started_ms":null,"wall_seconds":null}]}"#;
const NULL_RECEIPT: &str = r#"{"time":"1970-01-01T00:00:02Z","top":null,"folder":"/work","checks":[{"id":"a","receipt":null,"answered":true,"verdict":"broken","started_ms":0,"wall_seconds":2}]}"#;
const SMALL_A: &str = r#"{"time":"1970-01-01T00:00:02Z","top":null,"folder":"/work","checks":[{"id":"a","receipt":"r","answered":true,"verdict":"proven","started_ms":0,"wall_seconds":0.4}]}"#;
const SMALL_B: &str = r#"{"time":"1970-01-01T00:00:02Z","top":null,"folder":"/work","checks":[{"id":"b","receipt":"r","answered":true,"verdict":"proven","started_ms":0,"wall_seconds":0.4}]}"#;
const ALPHA: &str = r#"{"time":"1970-01-01T00:00:02Z","top":"/other/alpha","folder":"/other/alpha","checks":[]}"#;
const BAD_TIME: &str = r#"{"time":"bad","top":null,"folder":"/work","checks":[{"id":"a","receipt":"r","answered":true,"verdict":"proven","started_ms":0,"wall_seconds":2}]}"#;

fn totals(calls: u64, run: u64, answered: u64, share: u64, unmeasured: u64, running: u64, saved: u64) -> StatsTotals {
    StatsTotals { calls, checks_run: run, checks_answered: answered, share_answered: share, answered_unmeasured: unmeasured, seconds_running: running, seconds_saved: saved }
}

#[test]
fn wo_cli_67_stats_from() {
    let rows = [
        ("empty", String::new(), 0, Stats::default()),
        ("item 35", [RUN, ANSWER, ANSWER].join("\n"), 0, Stats { recorded: true, total: totals(3, 1, 1, 50, 0, 2, 2), repositories: vec![("zeta".into(), totals(3, 1, 1, 50, 0, 2, 2))] }),
        ("sessions", [SESSION_A, SESSION_B].join("\n"), 0, Stats { recorded: true, total: totals(2, 0, 2, 100, 0, 0, 4), repositories: vec![] }),
        ("same receipt different checks, union", TWO.into(), 0, Stats { recorded: true, total: totals(1, 0, 2, 100, 0, 0, 3), repositories: vec![] }),
        ("different calls sum", [A, B].join("\n"), 0, Stats { recorded: true, total: totals(2, 0, 2, 100, 0, 0, 4), repositories: vec![] }),
        ("unmeasured", UNMEASURED.into(), 0, Stats { recorded: true, total: totals(1, 0, 1, 100, 1, 0, 0), repositories: vec![] }),
        ("window run", [RUN.to_owned(), RUN.replace("00:00:01", "00:00:02")].join("\n"), 2, Stats { recorded: true, total: totals(1, 1, 0, 0, 0, 2, 0), repositories: vec![("zeta".into(), totals(1, 1, 0, 0, 0, 2, 0))] }),
        ("outside then inside answer", [A.replace("00:00:02", "00:00:01"), A.into()].join("\n"), 2, Stats { recorded: true, total: totals(1, 0, 0, 0, 0, 0, 0), repositories: vec![] }),
        ("first answer inside", A.into(), 2, Stats { recorded: true, total: totals(1, 0, 1, 100, 0, 0, 2), repositories: vec![] }),
        ("bad lines do not seed", ["junk", BAD_TIME, A].join("\n"), 0, Stats { recorded: true, total: totals(1, 0, 1, 100, 0, 0, 2), repositories: vec![] }),
        ("null receipt", NULL_RECEIPT.into(), 0, Stats { recorded: true, total: totals(1, 0, 0, 0, 0, 0, 0), repositories: vec![] }),
        ("repositories sorted and null", [RUN, ALPHA, NULL_RECEIPT].join("\n"), 0, Stats { recorded: true, total: totals(3, 1, 0, 0, 0, 2, 0), repositories: vec![("alpha".into(), totals(1, 0, 0, 0, 0, 0, 0)), ("zeta".into(), totals(1, 1, 0, 0, 0, 2, 0))] }),
        ("round once", [SMALL_A, SMALL_B].join("\n"), 0, Stats { recorded: true, total: totals(2, 0, 2, 100, 0, 0, 1), repositories: vec![] }),
    ];
    for (name, text, since, expected) in rows {
        assert_eq!(stats_from(&text, since, u64::MAX), expected, "{name}");
    }
    let rows = [
        ("a line at until is outside", 2, Stats { recorded: true, total: totals(0, 0, 0, 0, 0, 0, 0), repositories: vec![] }),
        ("a line one second before until is inside", 3, Stats { recorded: true, total: totals(1, 0, 1, 100, 0, 0, 2), repositories: vec![] }),
    ];
    for (name, until, expected) in rows {
        assert_eq!(stats_from(A, 0, until), expected, "{name}");
    }
}
