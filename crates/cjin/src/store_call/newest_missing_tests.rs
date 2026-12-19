// codechi:test zut
use super::*;
use std::sync::mpsc;

#[test]
fn newest_missing() {
    let (send, lines) = mpsc::channel();
    let call = StoreCall::saying(crate::store_call::CallKind::RunsTests, move |line| send.send(line.to_owned()).unwrap());
    call.newest_missing("p:gone", "its inputs cannot be read");
    assert!(!call.unusable());
    let messages: Vec<_> = lines.try_iter().collect();
    assert_eq!(messages, ["the newest result of p:gone is one Jin cannot read or use (its inputs cannot be read): its result is missing, and an older result never stands in for it."]);
}
