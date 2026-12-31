// codechi:test zut
use super::*;
use std::sync::mpsc;

#[test]
fn missing() {
    for (why, reason) in [
        (format!("4:reading: {}", Unusable::new("budget")), "budget"),
        ("4:locked".into(), "locked"),
        ("path 4:gone".into(), "path 4:gone"),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(crate::store_call::CallKind::RunsTests, move |line| send.send(line.to_owned()).unwrap());
        call.missing(&why);
        call.missing("later");
        call.missing("last");
        assert!(call.unusable());
        let messages: Vec<_> = lines.try_iter().collect();
        assert_eq!(messages.len(), 1, "{why}");
        assert!(messages[0].contains(&format!("({reason})")), "{why}");
    }
}
