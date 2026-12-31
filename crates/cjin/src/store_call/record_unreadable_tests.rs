// codechi:test zut
use crate::store_call::StoreCall;
use std::sync::mpsc;

#[test]
fn record_unreadable() {
    let (send, lines) = mpsc::channel();
    let call = StoreCall::saying(move |line| send.send(line.to_owned()).unwrap());
    call.record_unreadable("p:gone", "its inputs cannot be read", &[]);
    assert!(!call.unusable());
    assert_eq!(lines.try_iter().collect::<Vec<_>>(), ["p:gone: a stored record cannot be read (its inputs cannot be read); nothing forgotten for it, and the next prove runs it."]);
}
