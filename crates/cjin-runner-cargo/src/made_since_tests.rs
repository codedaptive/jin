// codechi:test zut
use super::made_since::made_since;
use cjin_execution::Written;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

#[test]
fn made_since_keeps_only_builds_that_ended_at_or_after_the_start() {
    let at = |seconds| SystemTime::UNIX_EPOCH + Duration::from_secs(seconds);
    let written = Written { changed: at(50), identity: (1, 2), size: 3, mode: 0o100644 };
    for (case, ended, kept) in [
        ("ended before the start", 99, false),
        ("ended exactly at the start", 100, true),
        ("ended after the start", 101, true),
    ] {
        let made = BTreeMap::from([(PathBuf::from("/w/target/out"), (at(ended), written))]);
        let expected = if kept { BTreeMap::from([(PathBuf::from("/w/target/out"), written)]) } else { BTreeMap::new() };
        assert_eq!(made_since(&made, at(100)), expected, "{case}");
    }
}
