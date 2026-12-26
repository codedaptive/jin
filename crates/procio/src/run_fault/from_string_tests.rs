use crate::RunFault;

#[test]
fn stop_text_is_only_a_failure() {
    let text = "x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.".to_owned();
    assert_eq!(RunFault::from(text.clone()), RunFault::Failed(text));
}
