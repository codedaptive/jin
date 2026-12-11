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
const SAVE_ZETA: &str = r#"{"time":"1970-01-01T00:00:02Z","top":"/work/zeta","folder":"/work/zeta","verb":"run","output_tokens":20,"baseline_tokens":100}"#;
const SAVE_ALPHA: &str = r#"{"time":"1970-01-01T00:00:02Z","top":"/other/alpha","folder":"/other/alpha","verb":"run","output_tokens":5,"baseline_tokens":50}"#;
const SAVE_NULL: &str = r#"{"time":"1970-01-01T00:00:02Z","top":null,"folder":"/work","verb":"run","output_tokens":10,"baseline_tokens":40}"#;
const BAD_TIME: &str = r#"{"time":"bad","top":null,"folder":"/work","checks":[{"id":"a","receipt":"r","answered":true,"verdict":"proven","started_ms":0,"wall_seconds":2}]}"#;

fn totals(calls: u64, run: u64, answered: u64, share: u64, unmeasured: u64, running: u64, saved: u64) -> StatsTotals {
    StatsTotals { calls, checks_run: run, checks_answered: answered, share_answered: share, answered_unmeasured: unmeasured, seconds_running: running, seconds_saved: saved, tokens_saved: 0 }
}

fn tokens(tokens_saved: u64, totals: StatsTotals) -> StatsTotals {
    StatsTotals { tokens_saved, ..totals }
}

#[test]
fn wo_cli_67_stats_from() {
    let rows = [
        ("empty", String::new(), "".into(), 0, Stats::default()),
        ("item 35", [RUN, ANSWER, ANSWER].join("\n"), "".into(), 0, Stats { recorded: true, total: totals(3, 1, 1, 50, 0, 2, 2), repositories: vec![("zeta".into(), totals(3, 1, 1, 50, 0, 2, 2))] }),
        ("sessions", [SESSION_A, SESSION_B].join("\n"), "".into(), 0, Stats { recorded: true, total: totals(2, 0, 2, 100, 0, 0, 4), repositories: vec![] }),
        ("same receipt different checks, union", TWO.into(), "".into(), 0, Stats { recorded: true, total: totals(1, 0, 2, 100, 0, 0, 3), repositories: vec![] }),
        ("different calls sum", [A, B].join("\n"), "".into(), 0, Stats { recorded: true, total: totals(2, 0, 2, 100, 0, 0, 4), repositories: vec![] }),
        ("unmeasured", UNMEASURED.into(), "".into(), 0, Stats { recorded: true, total: totals(1, 0, 1, 100, 1, 0, 0), repositories: vec![] }),
        ("window run", [RUN.to_owned(), RUN.replace("00:00:01", "00:00:02")].join("\n"), "".into(), 2, Stats { recorded: true, total: totals(1, 1, 0, 0, 0, 2, 0), repositories: vec![("zeta".into(), totals(1, 1, 0, 0, 0, 2, 0))] }),
        ("outside then inside answer", [A.replace("00:00:02", "00:00:01"), A.into()].join("\n"), "".into(), 2, Stats { recorded: true, total: totals(1, 0, 0, 0, 0, 0, 0), repositories: vec![] }),
        ("first answer inside", A.into(), "".into(), 2, Stats { recorded: true, total: totals(1, 0, 1, 100, 0, 0, 2), repositories: vec![] }),
        ("bad lines do not seed", ["junk", BAD_TIME, A].join("\n"), "".into(), 0, Stats { recorded: true, total: totals(1, 0, 1, 100, 0, 0, 2), repositories: vec![] }),
        ("null receipt", NULL_RECEIPT.into(), "".into(), 0, Stats { recorded: true, total: totals(1, 0, 0, 0, 0, 0, 0), repositories: vec![] }),
        ("repositories sorted and null", [RUN, ALPHA, NULL_RECEIPT].join("\n"), "".into(), 0, Stats { recorded: true, total: totals(3, 1, 0, 0, 0, 2, 0), repositories: vec![("alpha".into(), totals(1, 0, 0, 0, 0, 0, 0)), ("zeta".into(), totals(1, 1, 0, 0, 0, 2, 0))] }),
        ("round once", [SMALL_A, SMALL_B].join("\n"), "".into(), 0, Stats { recorded: true, total: totals(2, 0, 2, 100, 0, 0, 1), repositories: vec![] }),
        ("tokens beside runs", RUN.into(), [SAVE_ZETA, SAVE_ALPHA, SAVE_NULL].join("\n"), 0, Stats { recorded: true, total: tokens(155, totals(1, 1, 0, 0, 0, 2, 0)), repositories: vec![("alpha".into(), tokens(45, StatsTotals::default())), ("zeta".into(), tokens(80, totals(1, 1, 0, 0, 0, 2, 0)))] }),
        ("savings only", String::new(), SAVE_NULL.into(), 0, Stats { recorded: true, total: tokens(30, StatsTotals::default()), repositories: vec![] }),
        ("savings outside the window", String::new(), SAVE_ZETA.replace("00:00:02", "00:00:01"), 2, Stats { recorded: true, total: StatsTotals::default(), repositories: vec![] }),
        ("savings unreadable", String::new(), "junk".into(), 0, Stats::default()),
    ];
    for (name, runs, savings, since, expected) in rows {
        assert_eq!(stats_from(&runs, &savings, since, u64::MAX), expected, "{name}");
    }
    let rows = [
        ("a line at until is outside", 2, Stats { recorded: true, total: totals(0, 0, 0, 0, 0, 0, 0), repositories: vec![] }),
        ("a line one second before until is inside", 3, Stats { recorded: true, total: totals(1, 0, 1, 100, 0, 0, 2), repositories: vec![] }),
    ];
    for (name, until, expected) in rows {
        assert_eq!(stats_from(A, "", 0, until), expected, "{name}");
    }
}
