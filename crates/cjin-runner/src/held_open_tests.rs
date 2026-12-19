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
            if holders.is_empty() {
                crate::held_open(program);
            } else {
                crate::held_open_by(program, holders);
            }
        }
        assert_eq!(crate::take_held_open_line().as_deref(), Some(expected));
        assert_eq!(crate::take_held_open_line(), None);
    }
}
