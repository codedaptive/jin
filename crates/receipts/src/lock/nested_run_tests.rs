use super::NestedRun;

#[test]
fn names_the_enclosing_run_and_the_alternatives() {
    assert_eq!(NestedRun { holder: 123 }.to_string(), "started inside the ccjin run with pid 123 in the same folder: run the inner command directly or in another checkout");
}
