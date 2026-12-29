// codechi:test zut
use crate::store_call::StoreCall;
use cjin_store::Unusable;
use std::sync::mpsc;

#[test]
fn missing() {
    for (why, expected) in [
        (format!("4:reading: {}", Unusable::new("budget")), "Jin cannot use its store for this call (budget); this call saves nothing to it."),
        ("4:locked".into(), "Jin cannot use its store for this call (locked); this call saves nothing to it."),
        ("path 4:gone".into(), "Jin cannot use its store for this call (path 4:gone); this call saves nothing to it."),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(move |line| send.send(line.to_owned()).unwrap());
        call.missing(&why);
        call.missing("later");
        call.missing("last");
        assert!(call.unusable());
        assert_eq!(lines.try_iter().collect::<Vec<_>>(), [expected], "{why}");
    }
}
