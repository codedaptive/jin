use crate::Fault;

#[test]
fn fault_names_the_reason_and_the_slower_path() {
    let fault = Fault { reason: "no-runner".into(), slower_path: "add a runner".into() };
    assert_eq!(fault.to_string(), "tool fault: no-runner; slower path: add a runner");
}
