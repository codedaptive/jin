#[test]
fn take_held_open_line_sorts_deduplicates_and_empties() {
    for program in ["sh", "git", "sh"] {
        crate::held_open(program);
    }
    assert_eq!(
        crate::take_held_open_line().as_deref(),
        Some("git, sh each exited with its output held open by a process it left; what came later was not read")
    );
    assert_eq!(crate::take_held_open_line(), None);
}
