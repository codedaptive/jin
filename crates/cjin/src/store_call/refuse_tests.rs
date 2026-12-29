// codechi:test zut
use crate::store_call::StoreCall;
use cjin_cases::ToolFault;
use cjin_store::{ReadOnlyRefusal, Unusable};

#[test]
fn refuse() {
    let saved = "4:a write reached a store Jin opened read-only and the store refused it (save_runs).\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    let call = StoreCall::saying(|_| panic!());
    for text in [
        "plain".to_owned(),
        Unusable::new("broken").to_string(),
        cjin_cases::ToolFault::internal().error("git failed"),
        cjin_cases::ToolFault::store_not_ready().error("store not ready, nothing run: late"),
    ] {
        assert_eq!(call.refuse(&text), None, "{text}");
        assert_eq!(call.refusal(), None, "{text}");
    }
    let first = call.refuse(&ReadOnlyRefusal::new("save_inventory").to_string()).unwrap();
    assert_eq!(first, "4:a write reached a store Jin opened read-only and the store refused it (save_inventory).\ntool fault: internal; slower path: the tests run by their own tool, without Jin");
    assert_eq!(call.refuse(&ReadOnlyRefusal::new("learn_program").to_string()), Some(first.clone()));
    assert_eq!(call.refuse(&ToolFault::read_only_refusal("save_runs")), Some(first));
    for text in [ToolFault::read_only_refusal("save_runs"), ReadOnlyRefusal::new("save_runs").to_string()] {
        let call = StoreCall::saying(|_| panic!());
        assert_eq!(call.refuse(&text).as_deref(), Some(saved), "{text}");
        assert_eq!(call.refusal().as_deref(), Some(saved), "{text}");
    }
}
