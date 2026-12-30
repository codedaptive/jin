use super::{apply_builds::apply_builds, PendingBuilds, State};
use cjin_rows::{Row, WT};
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn settled_builds_keep_the_measured_second_and_report_only_changes() {
    let key = (String::from("unit"), String::from("artifact"));
    let builds = PendingBuilds {
        ended_at: UNIX_EPOCH + Duration::from_millis(42_999),
        reads: vec![("unit".into(), "artifact".into(), vec![Row::new(WT, "file", "new")])],
        writes: vec![("unit".into(), vec!["out".into()])],
    };
    let end = "1970-01-01T00:00:42Z";
    for (case, hash, stamp, file, changed) in [
        ("timestamp alone", "new", "2999-01-01T00:00:00Z", "out", true),
        ("reads alone", "old", end, "out", true),
        ("writes alone", "new", end, "old", true),
        ("both", "old", end, "old", true),
        ("neither", "new", end, "out", false),
    ] {
        let mut state = State::default();
        state.builds.insert(key.clone(), (vec![Row::new(WT, "file", hash)], stamp.into()));
        state.build_writes.insert("unit".into(), vec![file.into()]);
        assert_eq!(apply_builds(&mut state, &builds), changed, "{case}");
        assert_eq!(state.builds[&key], (vec![Row::new(WT, "file", "new")], end.into()), "{case}");
        assert_eq!(state.build_writes["unit"], ["out"], "{case}");
    }
}
