// codechi:test zut
use super::{sweep_builds::sweep_builds, State};

#[test]
fn sweep_builds_keeps_the_cutoff_and_newer() {
    let mut state = State::default();
    for (time, kept) in [
        ("2026-12-14T23:59:59Z", false),
        ("2026-12-15T00:00:00Z", true),
        ("2026-12-22T10:00:00Z", true),
    ] {
        let key = ("unit".into(), time.into());
        state.builds.insert(key.clone(), (vec![], time.into()));
        sweep_builds(&mut state, "2026-12-15T00:00:00Z");
        assert_eq!(state.builds.contains_key(&key), kept, "{time}");
    }
}
