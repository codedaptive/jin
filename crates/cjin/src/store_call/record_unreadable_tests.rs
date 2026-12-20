// codechi:test zut
use super::StoreCall;
use std::sync::mpsc;

#[test]
fn record_unreadable() {
    let (send, lines) = mpsc::channel();
    let call = StoreCall::saying(move |line| send.send(line.to_owned()).unwrap());
    call.record_unreadable("p:bad", "observation r1 for test p:bad, key k: unknown outcome bogus");
    assert_eq!(lines.try_iter().collect::<Vec<_>>(), [
        "p:bad: a stored record cannot be read (observation r1 for test p:bad, key k: unknown outcome bogus); nothing forgotten for it, and the next prove runs it."
    ]);
}
