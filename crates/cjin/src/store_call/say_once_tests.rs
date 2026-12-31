// codechi:test zut
use crate::store_call::{Named, StoreCall};
use std::sync::mpsc;

#[test]
fn say_once() {
    let (send, lines) = mpsc::channel();
    let call = StoreCall::saying(move |line| send.send(line.to_owned()).unwrap());
    for (named, line) in [
        (Named::Forget("a".into()), "a"),
        (Named::Forget("b".into()), "b"),
        (Named::Forget("a".into()), "a again"),
        (Named::Newest("a".into(), "why".into()), "newest a"),
        (Named::Result("a".into()), "result a"),
        (Named::Forget("c".into()), "a"),
    ] {
        call.say_once(named, line.to_string());
    }
    assert!(!call.unusable());
    assert_eq!(lines.try_iter().collect::<Vec<_>>(), ["a", "b", "newest a", "result a", "a"]);

    call.record_unreadable("p:first", "first reason", &[]);
    call.record_unreadable("p:first", "different reason", &[]);
    call.record_unreadable("p:other", "first reason", &[]);
    assert_eq!(lines.try_iter().collect::<Vec<_>>(), [
        "p:first: a stored record cannot be read (first reason); nothing forgotten for it, and the next prove runs it.",
        "p:other: a stored record cannot be read (first reason); nothing forgotten for it, and the next prove runs it.",
    ]);
}
