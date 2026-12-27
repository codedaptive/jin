// codechi:test zut
use crate::CliTing;
use cjin_ting::{NotReady, StopKind, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn stale_left_out_preserves_a_bound_stop() {
    let now = Instant::now();
    let ting = CliTing::new("ccting", "/r").with_deadline(Some(now - Duration::from_secs(2)));
    assert_eq!(
        ting.stale_left_out(1, now - Duration::from_secs(1), &BTreeSet::new()),
        Err(TingError::NotReady(NotReady::Stopped(
            StopKind::Bound,
            "the call's --within bound passed; the same command asks again".into(),
            None,
        )))
    );
}
