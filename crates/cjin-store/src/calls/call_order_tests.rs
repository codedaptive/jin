// codechi:test zut
use crate::{call_order, CallKind, CallStart};

#[test]
fn call_order_is_start_then_pid_then_id() {
    let start = CallStart { pid: 42, started_ms: 1_700, folder: "/work".into(), commit: None, kind: CallKind::Prove };
    assert_eq!(call_order(&start, 7), (1_700, 42, 7));
}
