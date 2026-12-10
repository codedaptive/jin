use super::build_seconds::build_seconds;
use crate::text::RunLog;

#[test]
fn build_time_contract_reads_and_sums_cargo_build_times() {
    let cases = [
        ("new wording", "    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.52s\n", Some(0.52)),
        ("old wording", "    Finished test [unoptimized + debuginfo] target(s) in 1.25s\n", Some(1.25)),
        // Hand-written: no real minute-form capture is available.
        ("minutes", "    Finished `test` profile [unoptimized + debuginfo] target(s) in 1m 03s\n", Some(63.0)),
        (
            "colour",
            "    \x1b[1m\x1b[32mFinished\x1b[0m `test` profile [unoptimized + debuginfo] target(s) in 0.52s\n",
            Some(0.52),
        ),
        (
            "rerun",
            "    Finished test target(s) in 0.52s\nrunning 1 test\n\
test foo ... FAILED\n    Finished test target(s) in 1.25s\ntest foo ... ok\n",
            Some(1.77),
        ),
        ("failed build", "error: could not compile `example`\n", None),
        ("mid-line test output", "test foo ... Finished in 3s\n", None),
        ("mid-line note", "note: Finished x in 2s\n", None),
        ("test output", "Finished upload in 3s\n", None),
        ("empty", "", None),
    ];
    for (case, output, want) in cases {
        match (build_seconds(&RunLog::text(output)), want) {
            (Some(got), Some(want)) => assert!((got - want).abs() < 1e-9, "{case}: got {got}, want {want}"),
            (got, want) => assert_eq!(got, want, "{case}"),
        }
    }
}
