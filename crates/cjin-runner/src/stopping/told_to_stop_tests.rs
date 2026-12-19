use crate::told_to_stop;

#[test]
fn told_to_stop_names_the_run_and_the_next_call() {
    let what = "p:example";
    let message = told_to_stop(what);
    assert!(message.contains(what), "{message}");
    assert!(message.contains("next call"), "{message}");
    assert!(message.contains("again"), "{message}");
}
