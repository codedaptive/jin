use super::tokens_saved_from;

const ZETA: &str = r#"{"time":"1970-01-01T00:00:02Z","top":"/work/zeta","folder":"/work/zeta/sub","verb":"run","output_tokens":20,"baseline_tokens":100}"#;
const ALPHA: &str = r#"{"time":"1970-01-01T00:00:02Z","top":"/other/alpha","folder":"/other/alpha","verb":"run","output_tokens":5,"baseline_tokens":50}"#;
const LARGER_OUTPUT: &str = r#"{"time":"1970-01-01T00:00:02Z","top":"/work/zeta","folder":"/work/zeta","verb":"run","output_tokens":50,"baseline_tokens":10}"#;
const NULL_TOP: &str = r#"{"time":"1970-01-01T00:00:02Z","top":null,"folder":"/work","verb":"run","output_tokens":10,"baseline_tokens":40}"#;
const NO_TOP: &str = r#"{"time":"1970-01-01T00:00:02Z","folder":"/work","verb":"run","output_tokens":3,"baseline_tokens":10}"#;
const NO_OUTPUT: &str = r#"{"time":"1970-01-01T00:00:02Z","top":"/work/zeta","folder":"/work/zeta","verb":"run","baseline_tokens":30}"#;
const NO_BASELINE: &str = r#"{"time":"1970-01-01T00:00:02Z","top":"/work/zeta","folder":"/work/zeta","verb":"run","output_tokens":30}"#;
const BAD_TIME: &str = r#"{"time":"bad","top":"/work/zeta","folder":"/work/zeta","verb":"run","output_tokens":0,"baseline_tokens":9}"#;

/// What `tokens_saved_from` returns: whether a line read, the total, and the total per repository.
type Saved = (bool, u64, Vec<(String, u64)>);

#[test]
fn wo_cli_144_tokens_saved_from() {
    let early = ZETA.replace("00:00:02", "00:00:01");
    let rows: [(&str, String, u64, Saved); 10] = [
        ("empty", String::new(), 0, (false, 0, vec![])),
        ("unreadable lines only", ["junk", BAD_TIME].join("\n"), 0, (false, 0, vec![])),
        ("one line", ZETA.into(), 0, (true, 80, vec![("zeta".into(), 80)])),
        ("sorted by name, summed", [ZETA, ALPHA, ZETA].join("\n"), 0, (true, 205, vec![("alpha".into(), 45), ("zeta".into(), 160)])),
        ("output larger saves 0", LARGER_OUTPUT.into(), 0, (true, 0, vec![("zeta".into(), 0)])),
        ("null and missing top: total only", [NULL_TOP, NO_TOP].join("\n"), 0, (true, 37, vec![])),
        ("missing numbers count 0", [NO_OUTPUT, NO_BASELINE].join("\n"), 0, (true, 30, vec![("zeta".into(), 30)])),
        ("outside the window", early.clone(), 2, (true, 0, vec![])),
        ("at the window's start", ZETA.into(), 2, (true, 80, vec![("zeta".into(), 80)])),
        ("bad lines skipped", ["junk", BAD_TIME, &early, ALPHA].join("\n"), 2, (true, 45, vec![("alpha".into(), 45)])),
    ];
    for (name, log, since, expected) in rows {
        assert_eq!(tokens_saved_from(&log, since, u64::MAX), expected, "{name}");
    }
}
