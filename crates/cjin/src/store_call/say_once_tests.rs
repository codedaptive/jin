// codechi:test zut
use super::*;
use std::sync::mpsc;

#[test]
fn say_once() {
    let (send, lines) = mpsc::channel();
    let call = StoreCall::saying(move |line| send.send(line.to_owned()).unwrap());
    for line in ["a", "b", "a", "b", "c"] {
        call.say_once(line.to_string());
    }
    assert!(!call.unusable());
    assert_eq!(lines.try_iter().collect::<Vec<_>>(), ["a", "b", "c"]);
}
