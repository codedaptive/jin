#[test]
fn note_held_records_exited_process_holders() {
    let mut failures = 0;
    for (held, exited, holders, expected) in [
        (
            true,
            true,
            vec![cjin_runner::Holder { pid: 41, program: "sleep".into() }],
            Some("swift exited with its output held open by a process it left (sleep, pid 41); what came later was not read"),
        ),
        (
            true,
            true,
            vec![
                cjin_runner::Holder { pid: 41, program: "sleep".into() },
                cjin_runner::Holder { pid: 3, program: "cat".into() },
            ],
            Some("swift exited with its output held open by processes it left (cat, pid 3; sleep, pid 41); what came later was not read"),
        ),
        (
            true,
            false,
            vec![cjin_runner::Holder { pid: 41, program: "sleep".into() }],
            None,
        ),
        (
            false,
            true,
            vec![cjin_runner::Holder { pid: 41, program: "sleep".into() }],
            None,
        ),
    ] {
        let drained = cjin_runner::Drained { stdout: vec![], stderr: vec![], held, holders };
        crate::note_held::note_held("swift", exited, &drained);
        let actual = cjin_runner::take_held_open_line();
        if std::panic::catch_unwind(|| assert_eq!(actual.as_deref(), expected)).is_err() {
            failures += 1;
        }
    }
    assert_eq!(failures, 0, "table rows failed");
}
