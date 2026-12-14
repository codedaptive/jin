use ccsrv_db::OpenMode;
use cjin_store::*;
use cjin_store_db::open_store;
use store_memory::Memory;
mod support;
use support::{both, run};
#[test]
fn concurrent_observations_survive() {
    let dir = tempfile::tempdir().unwrap();
    std::env::set_var("CJIN_STATE_DIR", dir.path());
    let memory = Memory::default();
    concurrent(|| memory.clone());
    concurrent(|| open_store("proof", OpenMode::Write).unwrap());
}
fn concurrent<S: Store>(connect: impl Fn() -> S + Sync) {
    let barrier = std::sync::Barrier::new(2);
    let first = connect();
    let (connect, barrier) = (&connect, &barrier);
    let ids = std::thread::scope(|scope| {
        ["pass", "fail"]
            .map(|outcome| {
                scope.spawn(move || {
                    let client = connect();
                    barrier.wait();
                    client.save_run(&run("k", outcome, &[])).unwrap()
                })
            })
            .map(|t| t.join().unwrap())
    });
    assert_ne!(ids[0], ids[1]);
    let obs = first.all_observations().unwrap();
    let kept = &obs[&("a".into(), "k".into())];
    assert_eq!(kept.len(), 2);
    for (id, result) in ids.iter().zip(["pass", "fail"]) {
        assert!(kept.iter().any(|o| &o.id == id && o.outcome == result));
    }
    assert_eq!(first.registrations_index().unwrap()["a"].len(), 1);
}

#[test]
fn forget_only_selected_keys() {
    both(|db| {
        for (key, outcome) in [("k", "pass"), ("k", "error"), ("other", "fail")] {
            db.save_run(&run(key, outcome, &[])).unwrap();
        }
        assert_eq!(db.forget_test("a", &["k".into()]).unwrap(), 2);
        let kept = db.all_observations().unwrap();
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[&("a".into(), "other".into())][0].outcome, "fail");
        assert_eq!(db.registrations_index().unwrap()["a"].len(), 2);
    })
}
#[test]
fn claims_exclude_live_owners_only() {
    both(|db| {
        db.claim_batch("record", 1, &|_| true).unwrap();
        db.release_batch("record", 2).unwrap();
        assert!(db.claim_batch("record", 2, &|_| true).is_err());
        db.claim_batch("tool-changed", 2, &|_| true).unwrap();
        db.claim_batch("record", 2, &|_| false).unwrap();
        db.release_batch("record", 2).unwrap();
        db.claim_batch("record", 1, &|_| true).unwrap();
    })
}

#[test]
fn only_the_previous_proof_supplies_faults_and_none_are_evidence() {
    both(|db| {
        let first = [("a".into(), "missing".into()), ("b".into(), "lost".into())].into();
        let next = [("a".into(), "unseen".into())].into();
        assert!(db.replace_faults(&first).unwrap().is_empty());
        assert_eq!(db.replace_faults(&next).unwrap(), first);
        assert_eq!(db.replace_faults(&Faults::new()).unwrap(), next);
        assert!(db.replace_faults(&first).unwrap().is_empty());
        assert!(db.registrations_index().unwrap().is_empty());
        assert!(db.all_observations().unwrap().is_empty());
        assert!(db.findings().unwrap().is_empty());
    });
}
