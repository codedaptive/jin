// codechi:test zut
use super::*;
use cjin_store::Unusable;

#[test]
fn refuse() {
    let call = StoreCall::saying(|_| panic!());
    for text in [
        "plain".to_owned(),
        Unusable::new("broken").to_string(),
        cjin_cases::ToolFault::internal().error("git failed"),
        crate::store_not_ready::store_not_ready("store not ready, nothing run: late"),
    ] {
        assert_eq!(call.refuse(&text), None, "{text}");
        assert_eq!(call.refusal(), None, "{text}");
    }
    let first = call.refuse(&ReadOnlyRefusal::new("save_inventory").to_string()).unwrap();
    assert!(first.contains("tool fault: internal"));
    assert!(first.contains("save_inventory"));
    assert!(!first.contains(ReadOnlyRefusal::TAG));
    assert_eq!(call.refuse(&ReadOnlyRefusal::new("learn_program").to_string()), Some(first));
}
