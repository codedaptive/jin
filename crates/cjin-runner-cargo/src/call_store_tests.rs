// codechi:test zut
use super::*;
use cjin_rows::Row;
use cjin_runner::Permit;
use cjin_store::{BuildReads, Unusable};
use std::cell::Cell;
use std::collections::BTreeSet;
use store_memory::Memory;

#[derive(Clone, Copy)]
enum Reply { Data, Empty, Plain, Unusable }

struct Store {
    memory: Memory,
    reply: Cell<Reply>,
    calls: Cell<usize>,
}

impl Store {
    fn new(reply: Reply) -> Self {
        let memory = Memory::default();
        memory.learn_program("one", "store/tool").expect("seed programs");
        if !matches!(reply, Reply::Empty) {
            memory.save_build_reads("unit", "artifact", &[Row::new("wt", "stored.rs", "stored-hash")]).expect("seed reads");
        }
        Self { memory, reply: Cell::new(reply), calls: Cell::new(0) }
    }

    fn answer<T>(&self, read: impl FnOnce(&Memory) -> Result<T, String>) -> Result<T, String> {
        self.calls.set(self.calls.get() + 1);
        match self.reply.get() {
            Reply::Plain => Err("read failed".into()),
            Reply::Unusable => Err(Unusable::new("deadline").to_string()),
            Reply::Data | Reply::Empty => read(&self.memory),
        }
    }
}

impl BuildReads for Store {
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String> {
        self.answer(|memory| memory.programs(test))
    }
    fn learn_program(&self, test: &str, program: &str) -> Result<(), String> {
        self.answer(|memory| memory.learn_program(test, program))
    }
    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String> {
        self.answer(|memory| memory.build_reads(unit, artifact))
    }
    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        self.answer(|memory| memory.save_build_reads(unit, artifact, rows))
    }
    fn build_writes(&self, unit: &str) -> Result<Option<Vec<String>>, String> {
        self.answer(|memory| memory.build_writes(unit))
    }
    fn save_build_writes(&self, unit: &str, files: &[String]) -> Result<(), String> {
        self.answer(|memory| memory.save_build_writes(unit, files))
    }
}

#[test]
fn build_reads_contract() {
    cjin_store_contract::build_reads_suite(|| Store::new(Reply::Data));
}

enum Step {
    Seed(&'static [&'static str]),
    Save(&'static [&'static str]),
    Read(&'static str, Option<&'static [&'static str]>),
}

fn owned(files: &[&str]) -> Vec<String> {
    files.iter().copied().map(String::from).collect()
}

#[test]
fn build_writes() {
    const FILES: &[&str] = &["target/debug/libapp.rlib", "target/debug/app.d"];
    const TRACED: &[&str] = &["target/debug/libold.rlib"];
    for (case, read_only, reply, steps, calls) in [
        ("saved", false, Reply::Data, vec![Step::Save(FILES), Step::Read("unit", Some(FILES))], 1),
        ("saved empty", false, Reply::Data, vec![Step::Save(&[]), Step::Read("unit", Some(&[]))], 1),
        ("never saved is retried", false, Reply::Data,
            vec![Step::Read("unit", None), Step::Seed(FILES), Step::Read("unit", Some(FILES))], 2),
        ("read only", true, Reply::Data,
            vec![Step::Save(FILES), Step::Read("unit", Some(FILES))], 0),
        ("unusable", false, Reply::Unusable,
            vec![Step::Save(FILES), Step::Read("unit", Some(FILES)), Step::Read("other", None)], 1),
        ("plain error", false, Reply::Plain,
            vec![Step::Save(FILES), Step::Read("unit", Some(FILES)), Step::Read("other", None), Step::Read("other", None)], 1),
        ("read once per call", false, Reply::Data,
            vec![Step::Seed(TRACED), Step::Read("unit", Some(TRACED)), Step::Read("unit", Some(TRACED))], 1),
        ("a new trace replaces it", false, Reply::Data,
            vec![Step::Seed(TRACED), Step::Read("unit", Some(TRACED)), Step::Save(FILES), Step::Read("unit", Some(FILES))], 2),
    ] {
        let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
        let call = CallStore { read_only, ..CallStore::new(&permit) };
        let store = Store::new(reply);
        for step in steps {
            match step {
                Step::Seed(files) => store.memory.save_build_writes("unit", &owned(files)).expect("seed writes"),
                Step::Save(files) => call.save_build_writes(&mut Default::default(), &store, "unit", &owned(files)),
                Step::Read(unit, expected) => assert_eq!(call.build_writes(&store, unit), expected.map(owned), "{case}: {unit}"),
            }
        }
        assert_eq!(store.calls.get(), calls, "{case}: store calls");
    }
}

#[test]
fn build_reads() {
    for (case, reply, expected, calls) in [
        ("stored", Reply::Data, Some(vec![Row::new("wt", "stored.rs", "stored-hash")]), 1),
        ("absent", Reply::Empty, None, 2),
        ("error", Reply::Plain, None, 1),
    ] {
        let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
        let call = CallStore::new(&permit);
        let store = Store::new(reply);
        assert_eq!(call.build_reads(&store, "unit", "artifact"), expected, "{case}");
        assert_eq!(call.build_reads(&store, "unit", "artifact"), expected, "{case}: second read");
        assert_eq!(store.calls.get(), calls, "{case}: store reads");
    }
}

#[test]
fn stored_reads_survive_failure() {
    for (case, failure) in [("plain", Reply::Plain), ("unusable", Reply::Unusable)] {
        let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
        let call = CallStore::new(&permit);
        let store = Store::new(Reply::Data);
        let expected = Some(vec![Row::new("wt", "stored.rs", "stored-hash")]);
        assert_eq!(call.build_reads(&store, "unit", "artifact"), expected, "{case}: initial");
        store.reply.set(failure);
        assert_eq!(call.build_reads(&store, "unit", "other"), None, "{case}: failure");
        assert!(permit.shut_at().is_some(), "{case}: permit");
        assert_eq!(call.build_reads(&store, "unit", "artifact"), expected, "{case}: retained");
        assert_eq!(store.calls.get(), 2, "{case}: store reads");
    }
}

#[test]
fn hold_build_reads() {
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let call = CallStore::new(&permit);
    let store = Store::new(Reply::Data);
    call.hold_build_reads("unit", "artifact", &[Row::new("wt", "local.rs", "local-hash")],
        BTreeMap::from([("local.rs".into(), "dep".into())]));
    assert_eq!(call.held_readers("unit", "artifact"), Some(BTreeMap::from([("local.rs".into(), "dep".into())])));
    assert_eq!(call.held_readers("unit", "other"), None);
    assert_eq!(call.build_reads(&store, "unit", "artifact"),
        Some(vec![Row::new("wt", "local.rs", "local-hash")]));
    assert_eq!(store.calls.get(), 0);
}

#[test]
fn save_build_reads() {
    for (case, reply) in [("saved", Reply::Data), ("refused", Reply::Plain)] {
        let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
        let call = CallStore::new(&permit);
        let store = Store::new(reply);
        call.hold_build_reads("unit", "artifact", &[], BTreeMap::from([("local.rs".into(), "dep".into())]));
        call.save_build_reads(&mut Default::default(), &store, "unit", "artifact", &[Row::new("wt", "new.rs", "new-hash")]);
        assert_eq!(call.build_reads(&store, "unit", "artifact"),
            Some(vec![Row::new("wt", "new.rs", "new-hash")]), "{case}");
        assert_eq!(call.held_readers("unit", "artifact"), None, "{case}");
        assert_eq!(store.calls.get(), 1, "{case}: read from memory");
    }
}

#[test]
fn read_only() {
    for case in ["save_build_reads", "learn"] {
        let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
        let call = CallStore { read_only: true, ..CallStore::new(&permit) };
        let store = Store::new(Reply::Data);
        if case == "save_build_reads" {
            call.save_build_reads(&mut Default::default(), &store, "unit", "artifact", &[Row::new("wt", "local.rs", "local-hash")]);
            assert_eq!(store.calls.get(), 0, "{case}: save");
            assert_eq!(call.build_reads(&store, "unit", "artifact"),
                Some(vec![Row::new("wt", "local.rs", "local-hash")]), "{case}");
            assert_eq!(store.calls.get(), 0, "{case}: read from memory");
        } else {
            call.learn(&store, "one", &BTreeSet::from(["app/bin/tool".into()]));
            assert_eq!(store.memory.programs("one"), Ok(BTreeSet::from(["store/tool".into()])), "{case}");
            assert_eq!(store.calls.get(), 0, "{case}");
            assert_eq!(call.programs(&store, "one"), BTreeSet::from(["app/bin/tool".into(), "store/tool".into()]), "{case}");
            assert_eq!(store.calls.get(), 1, "{case}: read programs");
        }
    }
}

#[test]
fn programs_and_remember() {
    for (case, reply, test, expected) in [
        ("failed read", Reply::Plain, "one", vec!["app/bin/tool"]),
        ("different test", Reply::Plain, "two", vec![]),
        ("union", Reply::Data, "one", vec!["app/bin/tool", "store/tool"]),
    ] {
        let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
        let call = CallStore::new(&permit);
        let store = Store::new(reply);
        call.remember("one", &["app/bin/tool".into()].into_iter().collect());
        assert_eq!(call.programs(&store, test), expected.into_iter().map(String::from).collect(), "{case}");
        assert_eq!(store.calls.get(), 1, "{case}");
    }
}

#[test]
fn learn() {
    for (case, reply, expected, calls) in [
        ("saved", Reply::Data, vec!["app/bin/tool", "store/tool"], 2),
        ("refused", Reply::Plain, vec!["store/tool"], 1),
    ] {
        let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
        let call = CallStore::new(&permit);
        let store = Store::new(reply);
        call.learn(&store, "one", &["app/bin/tool".into()].into_iter().collect());
        assert_eq!(store.memory.programs("one"), Ok(expected.into_iter().map(String::from).collect()), "{case}");
        assert!(call.programs(&store, "one").contains("app/bin/tool"), "{case}");
        assert_eq!(store.calls.get(), calls, "{case}");
    }
}

#[test]
fn refusal_keeps_reads_and_stops_saves() {
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let call = CallStore::new(&permit);
    let store = Store::new(Reply::Data);
    assert_eq!(call.missing::<()>(Err("store opened read-only, write refused: save_build_reads".into())), None);
    assert_eq!(call.programs(&store, "one"), BTreeSet::from(["store/tool".into()]));
    assert_eq!(store.calls.get(), 1);
    call.save_build_reads(&mut Default::default(), &store, "unit", "artifact", &[]);
    call.save_build_writes(&mut Default::default(), &store, "unit", &["target/debug/app".into()]);
    call.learn(&store, "one", &BTreeSet::from(["app/bin/tool".into()]));
    assert_eq!(store.calls.get(), 1);
    assert!(call.failed().is_none());
}

#[test]
fn failures_stop_store_access_but_keep_call_memory() {
    for (case, reply, read_programs) in [
        ("plain build reads", Reply::Plain, false), ("plain programs", Reply::Plain, true),
        ("unusable build reads", Reply::Unusable, false), ("unusable programs", Reply::Unusable, true),
    ] {
        let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
        let call = CallStore::new(&permit);
        let store = Store::new(reply);
        if read_programs {
            assert!(call.programs(&store, "one").is_empty(), "{case}");
        } else {
            assert_eq!(call.build_reads(&store, "unit", "artifact"), None, "{case}");
        }
        assert_eq!(store.calls.get(), 1, "{case}: initial read");
        assert!(permit.shut_at().is_some(), "{case}: permit");
        call.save_build_reads(&mut Default::default(), &store, "unit", "artifact", &[Row::new("wt", "new.rs", "new-hash")]);
        call.learn(&store, "one", &["app/bin/tool".into()].into_iter().collect());
        call.save_build_writes(&mut Default::default(), &store, "unit", &["target/app".into()]);
        assert_eq!(call.build_writes(&store, "unit"), Some(vec!["target/app".into()]));
        assert_eq!(call.build_writes(&store, "other"), None);
        assert_eq!(call.build_reads(&store, "unit", "artifact"),
            Some(vec![Row::new("wt", "new.rs", "new-hash")]), "{case}");
        assert_eq!(call.build_reads(&store, "other", "artifact"), None, "{case}");
        assert_eq!(call.programs(&store, "one"), ["app/bin/tool".into()].into_iter().collect(), "{case}");
        assert_eq!(call.programs(&store, "two"), BTreeSet::new(), "{case}");
        assert_eq!(store.calls.get(), 1, "{case}: no store calls after failure");
    }
}
