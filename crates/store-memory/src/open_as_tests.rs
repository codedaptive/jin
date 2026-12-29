// codechi:test zit
use super::Memory;
use cjin_store::{CallKind, CallStart, Deadline, FirstCommit, History, OpenError, Store, Unusable};
use std::{path::PathBuf, sync::mpsc, time::Duration};

const A: &str = "aaaaaaaaaaaa1111111111111111111111111111";
const B: &str = "bbbbbbbbbbbb2222222222222222222222222222";
const C: &str = "cccccccccccc3333333333333333333333333333";
const SHORT: &str = "aaaaaaaaaaaa";

#[test]
fn adopt() {
    let store = Memory::default();
    assert_eq!(store.clone().open_as(SHORT, B).err(), None, "first adopter records B");
    assert_eq!(store.adopt(SHORT, C), Err(OpenError::NotThisRepository {
        path: PathBuf::from(SHORT), recorded: B.into(), asked: C.into(),
    }), "adoption after another recorded");
    assert_eq!(store.first_commit(), Ok(FirstCommit::Id(B.into())), "first commit stays B");
}

fn during_prune<T>(store: &Memory, action: impl FnOnce() -> T) -> T {
    let pruning = store.clone();
    let (ready, started) = mpsc::channel();
    let (release, done) = mpsc::channel();
    let worker = std::thread::spawn(move || pruning.access_pruning(|_| {
        ready.send(()).unwrap();
        done.recv().unwrap();
        Ok(())
    }));
    started.recv().unwrap();
    let result = action();
    release.send(()).unwrap();
    worker.join().unwrap().unwrap();
    result
}

#[test]
fn open_as() {
    for (label, name, asked, expected) in [
        ("refused", SHORT, B, Some(OpenError::NotThisRepository {
            path: PathBuf::from(SHORT), recorded: A.into(), asked: B.into(),
        })),
        ("matching", A, A, None),
    ] {
        let store = Memory::default().with_first_commit(A);
        store.start_call(&CallStart {
            pid: 1, started_ms: 2, folder: "/work".into(), commit: None, kind: CallKind::Prove,
        }).unwrap();
        let store = store.with_deadline(Deadline::new(Duration::from_millis(50)));
        let error = during_prune(&store, || store.open_as(name, asked).err());
        assert_eq!(error, expected, "{label}: open result");
        assert_eq!(store.findings(), Ok(vec![]), "{label}: findings");
        assert!(store.0.lock().unwrap().calls.is_empty(), "{label}: no call recorded");
        assert_eq!(store.first_commit(), Ok(FirstCommit::Id(A.into())), "{label}: first commit");
    }

    let store = Memory::default().with_first_commit(A).with_deadline(Deadline::new(Duration::ZERO));
    for (label, name, asked, expected) in [
        ("spent budget matching", A, A, None),
        ("spent budget refused", SHORT, B, Some(OpenError::NotThisRepository {
            path: PathBuf::from(SHORT), recorded: A.into(), asked: B.into(),
        })),
    ] {
        assert_eq!(store.open_as(name, asked).err(), expected, "{label}: open result");
        assert!(!store.read_budget_passed(), "{label}: no budget error latched");
        assert_eq!(store.0.lock().unwrap().first_commit, FirstCommit::Id(A.into()), "{label}: first commit");
    }

    let held = Unusable::new("broken");
    let store = Memory::default().with_first_commit(A);
    store.2.mark(held.clone());
    for (label, name, asked) in [("held matching", A, A), ("held refused", SHORT, B)] {
        assert_eq!(store.open_as(name, asked).err(), Some(OpenError::Unreadable(held.to_string())), "{label}: open result");
        assert!(store.0.lock().unwrap().calls.is_empty(), "{label}: no call recorded");
        assert_eq!(store.0.lock().unwrap().first_commit, FirstCommit::Id(A.into()), "{label}: first commit");
    }
}
