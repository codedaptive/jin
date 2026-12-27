// codechi:test zut
use crate::told_repeat::told_repeat;
use cjin_report::Report;

#[test]
fn a_told_exit_5_line_says_repeat_once_at_its_end() {
    let told = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.";
    let told_said = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved. Repeat the same command.";
    let bound = "the bound passed; tests left: py:t (1). What finished is saved.";
    let bound_repeat = "the bound passed; tests left: py:t (1). What finished is saved. Repeat the same command.";
    let passed = "the time left did not fit the tests left; tests left: py:t (1). What finished is saved.";
    let passed_repeat = "the time left did not fit the tests left; tests left: py:t (1). What finished is saved. Repeat the same command.";
    let count = "2 tests are left to run; repeat: cjin prove --level zut";
    let multi = "git worktree list was stopped at the bound --within gave this invocation\nthe bound passed; tests left: py:t (1).";
    let multi_repeat = "git worktree list was stopped at the bound --within gave this invocation\nthe bound passed; tests left: py:t (1). Repeat the same command.";
    for (row, exit, stop, findings, expected_stop, expected_findings) in [
        ("told stop", 5, Some(told), vec![], Some(told_said), vec![]),
        ("bound stop", 5, Some(bound), vec![], Some(bound_repeat), vec![]),
        ("bound finding before count", 5, None, vec![bound, count], None, vec![bound_repeat, count]),
        ("passed over finding before count", 5, None, vec![passed, count], None, vec![passed_repeat, count]),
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

#[test]
fn a_told_finding_beside_an_unkept_receipt_says_repeat_once() {
    let told = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept.";
    let receipt = "zone:a zut: the store refused its receipt: py:t no longer holds.";
    let expected = "zone:a zut: the store refused its receipt: py:t no longer holds. Repeat the same command.";
    let rows = [
        ("told finding and receipt", 5, vec![told, receipt], Some(receipt)),
        ("refused receipt", 5, vec![receipt], Some(receipt)),
    ];
    let mut failures = Vec::new();
    for (row, exit, findings, unkept_line) in rows {
        let result = std::panic::catch_unwind(|| {
            let mut report = Report {
                exit,
                findings: findings.iter().map(|line| (*line).to_owned()).collect(),
                unkept_line: unkept_line.map(str::to_owned),
                ..Report::default()
            };
            told_repeat(&mut report);
            assert_eq!(report.findings, findings, "{row}");
            let stopped = report.work_stopped();
            assert_eq!(stopped.as_deref(), Some(expected), "{row}");
            let count: usize = report.findings.iter().chain(stopped.iter())
                .map(|line| line.matches("Repeat the same command.").count()).sum();
            assert_eq!(count, 1, "{row}");
        });
        if result.is_err() {
            failures.push(row);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
