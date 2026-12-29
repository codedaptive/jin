// codechi:test zut
use super::close_finding;
use cjin_report::Report;

#[test]
fn close_finding_stands_before_the_line_that_ends_the_call() {
    let close = "call not closed: locked";
    let record = "a call record Jin cannot read (its folder cannot be read); it holds nothing";
    let not_kept = "store not ready, results not kept: x";
    let nothing_run = "store not ready, nothing run: x";
    let stop = "Jin was told to stop; it ended 1 run and launched nothing more.";
    let core_stop = "Jin was told to stop; 1 run ended. Run the same command again to do the work.";
    let bound = "the bound passed; tests left: py:t (1).";
    let passed = "the time left did not fit the tests left; tests left: py:t (1).";
    let mut failed = Vec::new();
    for (name, before, lines, after) in [
        ("no close", vec!["a", not_kept], vec![], vec!["a", not_kept]),
        ("no cause line", vec!["a", "b"], vec![close], vec!["a", "b", close]),
        ("results not kept", vec!["a", not_kept], vec![close], vec!["a", close, not_kept]),
        ("nothing run", vec!["a", nothing_run], vec![close], vec!["a", close, nothing_run]),
        ("a line after the cause", vec!["a", not_kept, "b"], vec![close], vec!["a", close, not_kept, "b"]),
        ("told to stop", vec!["a", stop], vec![close], vec!["a", close, stop]),
        ("core told", vec!["a", core_stop], vec![close], vec!["a", close, core_stop]),
        ("core bound", vec!["a", bound], vec![close], vec!["a", close, bound]),
        ("passed over", vec!["a", passed], vec![close], vec!["a", close, passed]),
        ("told to stop before results not kept", vec!["a", stop, not_kept], vec![close], vec!["a", close, stop, not_kept]),
        ("results not kept before told to stop", vec!["a", not_kept, stop], vec![close], vec!["a", close, not_kept, stop]),
        ("existing close", vec!["call not closed: a"], vec!["call not closed: b"], vec!["call not closed: a"]),
        ("existing close with another line", vec!["call not closed: a", stop], vec!["call not closed: b", record], vec!["call not closed: a", record, stop]),
        ("two lines", vec!["a", stop], vec![close, record], vec!["a", close, record, stop]),
        ("two records alike", vec!["a", not_kept], vec![close, record, record], vec!["a", close, record, record, not_kept]),
    ] {
        let checked = std::panic::catch_unwind(|| {
            let mut report = Report { findings: before.into_iter().map(str::to_owned).collect(), ..Report::default() };
            close_finding(&mut report, lines.into_iter().map(str::to_owned).collect());
            assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), after, "{name}");
        });
        if checked.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn close_lines_precede_held_endings_without_moving_later_findings() {
    let stop = "Jin was told to stop; it ended 1 run and launched nothing more.";
    let bound = "the bound passed; tests left: py:t (1).";
    let close = "call not closed: locked";
    let mut report = Report { findings: vec!["a".into()], ..Report::default() };
    report.hold_ending(stop.into());
    report.findings.push("b".into());
    report.hold_ending(bound.into());
    close_finding(&mut report, vec![close.into()]);
    close_finding(&mut report, vec!["call not closed: busy".into(), "record".into()]);
    assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), ["a", close, "record", stop, "b", bound]);
}
