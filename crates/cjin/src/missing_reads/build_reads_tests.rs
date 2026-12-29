// codechi:test zut
use super::*;
use crate::store_call::StoreCall;
use cjin_cases::ToolFault;
use cjin_store::{ReadOnlyRefusal, Unusable};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use store_memory::Memory;

#[derive(Default)]
struct Counting {
    learns: AtomicUsize,
    saves: AtomicUsize,
}

impl BuildReads for Counting {
    fn programs(&self, _: &str) -> Result<BTreeSet<String>, String> {
        Ok(BTreeSet::new())
    }

    fn learn_program(&self, _: &str, _: &str) -> Result<(), String> {
        self.learns.fetch_add(1, Relaxed);
        Ok(())
    }

    fn build_reads(&self, _: &str, _: &str) -> Result<Option<Vec<Row>>, String> {
        Ok(None)
    }

    fn save_build_reads(&self, _: &str, _: &str, _: &[Row]) -> Result<(), String> {
        self.saves.fetch_add(1, Relaxed);
        Ok(())
    }

    fn build_writes(&self, _: &str) -> Result<Option<Vec<String>>, String> {
        Ok(None)
    }

    fn save_build_writes(&self, _: &str, _: &[String]) -> Result<(), String> {
        self.saves.fetch_add(1, Relaxed);
        Ok(())
    }
}

#[test]
fn read_only_writes_nothing() {
    let db = Counting::default();
    let call = StoreCall::saying(|_| {});
    let reads = MissingReads::new(&db, &call, OpenMode::ReadOnly);
    let rows = vec![Row { kind: "FILE".into(), name: "a.rs".into(), hash: "abc".into() }];
    assert_eq!(reads.learn_program("test", "compiler"), Ok(()));
    assert_eq!(reads.save_build_reads("unit", "hash", &rows), Ok(()));
    assert_eq!(reads.save_build_writes("unit", &["a.o".into()]), Ok(()));
    assert_eq!(db.learns.load(Relaxed), 0);
    assert_eq!(db.saves.load(Relaxed), 0);
    assert_eq!(reads.programs("test"), Ok(BTreeSet::from(["compiler".into()])));
    assert_eq!(reads.build_reads("unit", "hash"), Ok(Some(rows)));
    assert_eq!(reads.build_writes("unit"), Ok(Some(vec!["a.o".to_string()])));
}

#[test]
fn read_only_empty_save_wins() {
    let db = Memory::default();
    db.save_build_writes("unit", &["old".into()]).unwrap();
    let call = StoreCall::saying(|_| {});
    let reads = MissingReads::new(&db, &call, OpenMode::ReadOnly);
    assert_eq!(reads.build_writes("unit"), Ok(Some(vec!["old".to_string()])));
    assert_eq!(reads.save_build_writes("unit", &[]), Ok(()));
    assert_eq!(reads.build_writes("unit"), Ok(Some(vec![])));
    assert_eq!(db.build_writes("unit"), Ok(Some(vec!["old".to_string()])));
}

#[test]
fn build_reads_contract() {
    cjin_store_contract::build_reads_suite(|| {
        let db: &'static Memory = Box::leak(Box::new(Memory::default()));
        let call: &'static StoreCall = Box::leak(Box::new(StoreCall::saying(|_| {})));
        MissingReads::new(db, call, OpenMode::Write)
    });
}

struct Failing(String);

impl BuildReads for Failing {
    fn programs(&self, _: &str) -> Result<BTreeSet<String>, String> {
        Err(self.0.clone())
    }

    fn learn_program(&self, _: &str, _: &str) -> Result<(), String> {
        Err(self.0.clone())
    }

    fn build_reads(&self, _: &str, _: &str) -> Result<Option<Vec<Row>>, String> {
        Err(self.0.clone())
    }

    fn save_build_reads(&self, _: &str, _: &str, _: &[Row]) -> Result<(), String> {
        Err(self.0.clone())
    }

    fn build_writes(&self, _: &str) -> Result<Option<Vec<String>>, String> {
        Err(self.0.clone())
    }

    fn save_build_writes(&self, _: &str, _: &[String]) -> Result<(), String> {
        Err(self.0.clone())
    }
}

fn cases() -> [(Failing, StoreCall, bool, bool, &'static str); 4] {
    let already = StoreCall::saying(|_| {});
    already.missing("earlier");
    [
        (Failing(ReadOnlyRefusal::new("save_runs").into()), StoreCall::saying(|_| {}), false, true, "store opened read-only, write refused: save_runs"),
        (Failing("plain".into()), StoreCall::saying(|_| {}), false, false, "plain"),
        (Failing(Unusable::new("late").into()), StoreCall::saying(|_| {}), true, false, "store unusable for this call: late"),
        (Failing("must not call".into()), already, true, false, "4:store not ready, nothing run: earlier\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"),
    ]
}

fn reached_cargo(call: &StoreCall, error: Result<(), String>, fresh: bool, refused: bool, expected: &str) {
    let error = error.unwrap_err();
    assert_eq!(error, expected);
    assert_eq!(ReadOnlyRefusal::of(&error).is_some(), refused, "{error}");
    assert_eq!(call.unusable(), fresh, "{error}");
    let saved = refused.then(|| ToolFault::read_only_refusal("save_runs"));
    assert_eq!(call.refusal(), saved, "{error}");
}

#[test]
fn programs() {
    let db = Memory::default();
    db.learn_program("test", "old").unwrap();
    let call = StoreCall::saying(|_| {});
    let reads = MissingReads::new(&db, &call, OpenMode::Write);
    assert_eq!(reads.programs("test").unwrap(), BTreeSet::from(["old".into()]));
    for (db, call, fresh, refused, error) in cases() {
        let reads = MissingReads::new(&db, &call, OpenMode::Write);
        reached_cargo(&call, reads.programs("test").map(drop), fresh, refused, error);
    }
}

#[test]
fn learn_program() {
    let db = Memory::default();
    let call = StoreCall::saying(|_| {});
    MissingReads::new(&db, &call, OpenMode::Write).learn_program("test", "old").unwrap();
    assert!(db.programs("test").unwrap().contains("old"));
    for (db, call, fresh, refused, error) in cases() {
        let reads = MissingReads::new(&db, &call, OpenMode::Write);
        reached_cargo(&call, reads.learn_program("test", "new"), fresh, refused, error);
    }
}

#[test]
fn build_reads() {
    let db = Memory::default();
    let call = StoreCall::saying(|_| {});
    assert_eq!(MissingReads::new(&db, &call, OpenMode::Write).build_reads("unit", "hash"), Ok(None));
    for (db, call, fresh, refused, error) in cases() {
        let reads = MissingReads::new(&db, &call, OpenMode::Write);
        reached_cargo(&call, reads.build_reads("unit", "hash").map(drop), fresh, refused, error);
    }
}

#[test]
fn save_build_reads() {
    let rows = vec![Row { kind: "FILE".into(), name: "a.rs".into(), hash: "abc".into() }];
    let db = Memory::default();
    let call = StoreCall::saying(|_| {});
    MissingReads::new(&db, &call, OpenMode::Write).save_build_reads("unit", "hash", &rows).unwrap();
    assert_eq!(db.build_reads("unit", "hash"), Ok(Some(rows.clone())));
    for (db, call, fresh, refused, error) in cases() {
        let reads = MissingReads::new(&db, &call, OpenMode::Write);
        reached_cargo(&call, reads.save_build_reads("unit", "hash", &rows), fresh, refused, error);
    }
}

#[test]
fn build_writes() {
    for mode in [OpenMode::Write, OpenMode::ReadOnly] {
        let db = Memory::default();
        let call = StoreCall::saying(|_| {});
        assert_eq!(MissingReads::new(&db, &call, mode).build_writes("unit"), Ok(None));
    }
    for (db, call, fresh, refused, error) in cases() {
        let reads = MissingReads::new(&db, &call, OpenMode::Write);
        reached_cargo(&call, reads.build_writes("unit").map(drop), fresh, refused, error);
    }
}

#[test]
fn save_build_writes() {
    let files = vec!["a.o".to_string()];
    let db = Memory::default();
    let call = StoreCall::saying(|_| {});
    MissingReads::new(&db, &call, OpenMode::Write).save_build_writes("unit", &files).unwrap();
    assert_eq!(db.build_writes("unit"), Ok(Some(files.clone())));
    for (db, call, fresh, refused, error) in cases() {
        let reads = MissingReads::new(&db, &call, OpenMode::Write);
        reached_cargo(&call, reads.save_build_writes("unit", &files), fresh, refused, error);
    }
}
