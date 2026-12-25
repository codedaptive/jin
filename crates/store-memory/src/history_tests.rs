// codechi:test zut
use crate::{CallKind, CallStart, History, Memory};

#[test]
fn a_clone_shares_the_tag_but_a_reopened_handle_does_not() {
    let store = Memory::default();
    let clone = store.clone();
    let start = CallStart {
        pid: 1, started_ms: 2, folder: "/work".into(), commit: None, kind: CallKind::Forget,
    };
    store.start_call(&start).unwrap();
    let other = store.reopen();
    assert_eq!(other.start_call(&start), Ok(()));
    assert_eq!(clone.start_call(&start), Err("start_call: this handle already carries a call".into()));
    clone.close_call(None).unwrap();
    assert_eq!(store.start_call(&start), Ok(()));
}
