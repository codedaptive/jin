// codechi:test zut
use crate::not_ready::not_ready;
use cjin_ting::{NotReady, NotYetWhy, TingError};
use std::time::Duration;

#[test]
fn errors_to_readiness_reasons() {
    for (error, expected) in [
        (TingError::NotFound, NotReady::Missing),
        (TingError::NoIndex("/r".into()), NotReady::NoIndex),
        (TingError::TooOld("1.0.0".into()), NotReady::TooOld("1.0.0".into())),
        (TingError::NotYet { folder: "/r".into(), why: NotYetWhy::Silent }, NotReady::Silent(7)),
        (TingError::NotYet { folder: "/r".into(), why: NotYetWhy::Building }, NotReady::NotYet(NotYetWhy::Building)),
        (TingError::NotReady(NotReady::Stale("a.rs".into())), NotReady::Stale("a.rs".into())),
        (TingError::Other("busy".into()), NotReady::Failed("busy".into())),
    ] {
        assert_eq!(not_ready(error, Duration::from_secs(7)), expected);
    }
}
