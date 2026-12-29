// codechi:test zut
use crate::store_call::StoreCall;
use cjin_store::{ReadOnlyRefusal, Unusable};
use std::sync::mpsc;

#[test]
fn or_missing() {
    use Expected::*;
    enum Expected { Value(Result<i32, String>), Fault(&'static str) }
    for (already, input, expected, notices) in [
        (false, Ok(7), Value(Ok(7)), 0),
        (false, Err("other".into()), Value(Err("other".into())), 0),
        (false, Err(Unusable::new("broken").into()), Value(Err("4:store not ready, nothing run: broken\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first".into())), 1),
        (true, Ok(8), Value(Err("4:store not ready, nothing run: earlier\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first".into())), 1),
        (false, Err(ReadOnlyRefusal::new("save_inventory").into()), Fault("save_inventory"), 0),
        (false, Err(Unusable::new(ReadOnlyRefusal::new("x").to_string()).into()), Fault("x"), 0),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(move |_| send.send(()).unwrap());
        if already {
            call.missing("earlier");
        }
        let result = call.or_missing(|| {
            assert!(!already);
            input
        });
        match expected {
            Value(value) => {
                assert_eq!(result, value);
                assert_eq!(call.refusal(), None);
            }
            Fault(name) => {
                let fault = result.unwrap_err();
                assert!(fault.contains("tool fault: internal"), "{fault}");
                assert!(fault.contains(&format!("({name})")));
                assert_eq!(call.refusal(), Some(fault));
            }
        }
        assert_eq!(lines.try_iter().count(), notices);
        assert_eq!(call.unusable(), notices != 0);
    }
}
