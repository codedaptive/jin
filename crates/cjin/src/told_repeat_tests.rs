// codechi:test zut
use crate::told_repeat::told_repeat;
use cjin_report::Report;

#[test]
fn a_told_exit_5_line_says_repeat_once_at_its_end() {
    let told = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.";
    let told_said = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved. Repeat the same command.";
    let bound = "the bound passed; tests left: py:t (1). What finished is saved.";
    let bound_repeat = "the bound passed; tests left: py:t (1). What finished is saved. Repeat the same command.";
    let count = "2 tests are left to run; repeat: cjin prove --level zut";
    let multi = "git worktree list was stopped at the bound --within gave this invocation\nthe bound passed; tests left: py:t (1).";
    let multi_repeat = "git worktree list was stopped at the bound --within gave this invocation\nthe bound passed; tests left: py:t (1). Repeat the same command.";
    for (row, exit, stop, findings, expected_stop, expected_findings) in [
        ("told stop", 5, Some(told), vec![], Some(told_said), vec![]),
        ("bound stop", 5, Some(bound), vec![], Some(bound_repeat), vec![]),
        ("bound finding before count", 5, None, vec![bound, count], None, vec![bound_repeat, count]),
        ("stop takes precedence", 5, Some(told), vec![bound], Some(told_said), vec![bound]),
        ("last ending in multiline finding", 5, None, vec![multi], None, vec![multi_repeat]),
        ("already said", 5, Some(told_said), vec![], Some(told_said), vec![]),
        ("earlier ending untouched", 5, None, vec![told, bound], None, vec![told, bound_repeat]),
        ("exit 1", 1, Some(told), vec![bound], Some(told), vec![bound]),
        ("exit 4", 4, Some(bound), vec![told], Some(bound), vec![told]),
        ("no ending", 5, Some("other stop"), vec![count], Some("other stop"), vec![count]),
    ] {
        let mut report = Report {
            exit, stop_line: stop.map(str::to_owned), findings: findings.into_iter().map(str::to_owned).collect(),
            ..Report::default()
        };
        told_repeat(&mut report);
        assert_eq!(report.stop_line.as_deref(), expected_stop, "{row}");
        assert_eq!(report.findings, expected_findings, "{row}");
        assert_eq!(report.exit, exit, "{row}");
    }
}
