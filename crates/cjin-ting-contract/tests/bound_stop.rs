// codechi:test zit
use cjin_ting::{NotReady, StopKind, Ting, TingError};
use cjin_ting_cli::CliTing;
use std::collections::BTreeSet;
use std::time::{Duration, Instant};
use ting_fake::Stopped;

#[test]
fn bound_stop_is_shared_by_cli_and_stand_in() {
    let dir = tempfile::tempdir().unwrap();
    let cli = CliTing::new(dir.path().join("absent-ccting"), dir.path())
        .with_deadline(Some(Instant::now()));
    let fake = Stopped {
        kind: StopKind::Bound,
        text: "the call's --within bound passed; the same command asks again".into(),
    };
    let end = Instant::now() + Duration::from_secs(300);
    let left_out = BTreeSet::new();
    let names = ["example".to_string()];
    let files = ["src/example.rs".to_string()];
    for (implementation, ting) in [("cli", &cli as &dyn Ting), ("stand-in", &fake as &dyn Ting)] {
        for (method, answer) in [
            ("ready", ting.ready()),
            ("await_ready", ting.await_ready(end, &left_out)),
        ] {
            assert_eq!(answer, Err(NotReady::Stopped(StopKind::Bound,
                "the call's --within bound passed; the same command asks again".into(), None)), "{implementation}: {method}");
        }
        for (method, answer) in [
            ("check_fresh", ting.check_fresh(end, &left_out)),
            ("test_files", ting.test_files(&left_out).map(|_| ())),
            ("reach", ting.reach(&files).map(|_| ())),
            ("declared_all", ting.declared_all(&names, "", end).map(|_| ())),
            ("mentioned_all", ting.mentioned_all(&names, "", end).map(|_| ())),
            ("dependents", ting.dependents(&files, &files).map(|_| ())),
        ] {
            assert_eq!(answer, Err(TingError::NotReady(NotReady::Stopped(StopKind::Bound,
                "the call's --within bound passed; the same command asks again".into(), None))), "{implementation}: {method}");
        }
    }
}
