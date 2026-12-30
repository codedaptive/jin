#[test]
fn take_held_open_line_sorts_deduplicates_and_empties() {
    let sleep = [procio::Holder { pid: 7, program: "sleep".into() }];
    let other = [procio::Holder { pid: 3, program: "cat".into() }];
    let none: &[procio::Holder] = &[];
    for (calls, expected) in [
        (
            [("sh", none), ("git", none), ("sh", none)],
            "git, sh each exited with its output held open by a process it left; what came later was not read",
        ),
        (
            [("sh", &sleep[..]), ("git", none), ("sh", &sleep[..])],
            "git, sh each exited with its output held open by a process it left (sleep, pid 7); what came later was not read",
        ),
        (
            [("sh", &sleep[..]), ("sh", &other[..]), ("sh", none)],
            "sh exited with its output held open by processes it left (cat, pid 3; sleep, pid 7); what came later was not read",
        ),
    ] {
        for (program, holders) in calls {
            crate::held_open_by(program, holders);
        }
        assert_eq!(crate::take_held_open_line().as_deref(), Some(expected));
        assert_eq!(crate::take_held_open_line(), None);
    }
    let drained = crate::Drained { stdout: vec![], stderr: vec![], held: true, holders: vec![] };
    let seen = std::time::Instant::now();
    let ended = crate::Ended::from_drained(
        "x", (crate::WaitEnd::Deadline, true, None, seen), drained, std::time::Duration::from_secs(5), true, seen,
    );
    assert!(!ended.held);
    assert_eq!(crate::take_held_open_line(), None);
}
