// codechi:test zut
use crate::{first_no, GateNo, StopKind};
use std::time::{Duration, Instant};

#[test]
fn first_no_orders_store_and_ends() {
    let base = Instant::now();
    let at = |ms| base + Duration::from_millis(ms);
    for (store, deadline, told, now, expected) in [
        (None, None, None, 10, None),
        (Some(2), None, None, 10, Some(GateNo::Store)),
        (None, Some(5), None, 10, Some(GateNo::End(StopKind::Bound))),
        (None, Some(8), Some(4), 10, Some(GateNo::End(StopKind::Refused))),
        (Some(4), Some(5), None, 10, Some(GateNo::Store)),
        (Some(5), Some(5), None, 10, Some(GateNo::End(StopKind::Bound))),
        (Some(6), Some(5), None, 10, Some(GateNo::End(StopKind::Bound))),
        (Some(6), Some(8), Some(4), 10, Some(GateNo::End(StopKind::Refused))),
    ] {
        assert_eq!(first_no(store.map(at), deadline.map(at), told.map(at), at(now)), expected,
            "store={store:?} deadline={deadline:?} told={told:?}");
    }
}
