// codechi:test zut
use super::StoreCall;
use std::sync::mpsc;

#[test]
fn record_unreadable() {
    let (send, lines) = mpsc::channel();
    let call = StoreCall::saying(move |line| send.send(line.to_owned()).unwrap());
    call.record_unreadable("p:bad", "unknown outcome");
    assert_eq!(lines.try_iter().collect::<Vec<_>>(), [
        "p:bad: a stored record cannot be read (unknown outcome); nothing forgotten for it, and the next prove runs it."
    ]);
}
