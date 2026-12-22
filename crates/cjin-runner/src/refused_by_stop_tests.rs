// codechi:test zut
#[test]
fn refusal_names_the_unstarted_command_and_next_call() {
    let message = crate::refused_by_stop("git status");
    assert_eq!(message, "git status was not started, because Jin was told to stop; it runs again on the next call.");
    assert!(crate::ended_by_stop(&message));
}
