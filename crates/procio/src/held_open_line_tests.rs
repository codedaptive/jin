#[test]
fn held_open_line_without_holders() {
    assert_eq!(
        crate::held_open_line(["sh"]).as_deref(),
        Some("sh exited with its output held open by a process it left; what came later was not read")
    );
}
