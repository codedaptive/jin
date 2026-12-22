// codechi:test zut
use super::*;
use cjin_rows::Row;
use cjin_store::{BuildReads, Unusable};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
enum Reply { Data, Empty, Plain, Unusable }

struct Store {
    reply: Cell<Reply>,
    calls: Cell<usize>,
    learned: RefCell<Vec<(String, String)>>,
}

impl Store {
    fn new(reply: Reply) -> Self {
        Self { reply: Cell::new(reply), calls: Cell::new(0), learned: RefCell::new(vec![]) }
    }

    fn answer<T>(&self, value: T) -> Result<T, String> {
        self.calls.set(self.calls.get() + 1);
        match self.reply.get() {
            Reply::Plain => Err("read failed".into()),
            Reply::Unusable => Err(Unusable::new("deadline").to_string()),
            _ => Ok(value),
        }
    }
}

impl BuildReads for Store {
    fn programs(&self, _: &str) -> Result<BTreeSet<String>, String> {
        self.answer(["store/tool".into()].into_iter().collect())
    }
    fn learn_program(&self, test: &str, program: &str) -> Result<(), String> {
        self.answer(())?;
        self.learned.borrow_mut().push((test.into(), program.into()));
        Ok(())
    }
    fn build_reads(&self, _: &str, _: &str) -> Result<Option<Vec<Row>>, String> {
        self.answer(match self.reply.get() {
            Reply::Empty => None,
            _ => Some(vec![Row::new("wt", "stored.rs", "stored-hash")]),
        })
    }
    fn save_build_reads(&self, _: &str, _: &str, _: &[Row]) -> Result<(), String> {
        self.answer(())
    }
}

#[test]
fn missing() {
    let refusal = format!("store: {}", cjin_store::ReadOnlyRefusal::new("save_build_reads"));
    for (case, input, expected, held, unusable, calls) in [
        ("value", Ok(7), Some(7), None, false, 2),
        ("plain error", Err("read failed".into()), None, None, false, 2),
        ("refusal", Err(refusal.clone()), None, Some(refusal), false, 2),
        ("unusable", Err(Unusable::new("deadline").to_string()), None, None, true, 0),
    ] {
        let call = CallStore::default();
        let store = Store::new(Reply::Data);
        assert_eq!(call.missing(input), expected, "{case}");
        assert_eq!(call.unusable.load(Ordering::Acquire), unusable, "{case}");
        call.programs(&store, "test");
        call.save_build_reads(&store, "unit", "artifact", &[]);
        assert_eq!(call.refusal(), held, "{case}");
        assert_eq!(store.calls.get(), calls, "{case}");
    }
}

#[test]
fn build_reads() {
    for (case, reply, expected, calls) in [
        ("stored", Reply::Data, Some(vec![Row::new("wt", "stored.rs", "stored-hash")]), 1),
        ("absent", Reply::Empty, None, 2),
        ("error", Reply::Plain, None, 2),
    ] {
        let call = CallStore::default();
        let store = Store::new(reply);
        assert_eq!(call.build_reads(&store, "unit", "artifact"), expected, "{case}");
        assert_eq!(call.build_reads(&store, "unit", "artifact"), expected, "{case}: second read");
        assert_eq!(store.calls.get(), calls, "{case}: store reads");
    }
}

#[test]
fn stored_reads_survive_failure() {
    for (case, failure) in [("plain", Reply::Plain), ("unusable", Reply::Unusable)] {
        let call = CallStore::default();
        let store = Store::new(Reply::Data);
        let expected = Some(vec![Row::new("wt", "stored.rs", "stored-hash")]);
        assert_eq!(call.build_reads(&store, "unit", "artifact"), expected, "{case}: initial");
        store.reply.set(failure);
        assert_eq!(call.build_reads(&store, "unit", "other"), None, "{case}: failure");
        assert_eq!(call.build_reads(&store, "unit", "artifact"), expected, "{case}: retained");
        assert_eq!(store.calls.get(), 2, "{case}: store reads");
    }
}

#[test]
fn hold_build_reads() {
    let call = CallStore::default();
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
        let call = CallStore::default();
        let store = Store::new(reply);
        call.hold_build_reads("unit", "artifact", &[], BTreeMap::from([("local.rs".into(), "dep".into())]));
        call.save_build_reads(&store, "unit", "artifact", &[Row::new("wt", "new.rs", "new-hash")]);
        assert_eq!(call.build_reads(&store, "unit", "artifact"),
            Some(vec![Row::new("wt", "new.rs", "new-hash")]), "{case}");
        assert_eq!(call.held_readers("unit", "artifact"), None, "{case}");
        assert_eq!(store.calls.get(), 1, "{case}: read from memory");
    }
}

#[test]
fn read_only() {
    for case in ["save_build_reads", "learn"] {
        let call = CallStore { read_only: true, ..Default::default() };
        let store = Store::new(Reply::Data);
        if case == "save_build_reads" {
            call.save_build_reads(&store, "unit", "artifact", &[Row::new("wt", "local.rs", "local-hash")]);
            assert_eq!(store.calls.get(), 0, "{case}: save");
            assert_eq!(call.build_reads(&store, "unit", "artifact"),
                Some(vec![Row::new("wt", "local.rs", "local-hash")]), "{case}");
            assert_eq!(store.calls.get(), 0, "{case}: read from memory");
        } else {
            call.learn(&store, "one", &BTreeSet::from(["app/bin/tool".into()]));
            assert!(store.learned.borrow().is_empty(), "{case}");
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
        let call = CallStore::default();
        let store = Store::new(reply);
        call.remember("one", &["app/bin/tool".into()].into_iter().collect());
        assert_eq!(call.programs(&store, test), expected.into_iter().map(String::from).collect(), "{case}");
        assert_eq!(store.calls.get(), 1, "{case}");
    }
}

#[test]
fn learn() {
    for (case, reply, expected) in [
        ("saved", Reply::Data, vec![("one".to_string(), "app/bin/tool".to_string())]),
        ("refused", Reply::Plain, vec![]),
    ] {
        let call = CallStore::default();
        let store = Store::new(reply);
        call.learn(&store, "one", &["app/bin/tool".into()].into_iter().collect());
        assert_eq!(*store.learned.borrow(), expected, "{case}");
        assert!(call.programs(&store, "one").contains("app/bin/tool"), "{case}");
    }
}

#[test]
fn unusable_stops_store_access_but_keeps_call_memory() {
    for (case, read_programs) in [("build reads", false), ("programs", true)] {
        let call = CallStore::default();
        let store = Store::new(Reply::Unusable);
        if read_programs {
            assert!(call.programs(&store, "one").is_empty(), "{case}");
        } else {
            assert_eq!(call.build_reads(&store, "unit", "artifact"), None, "{case}");
        }
        assert_eq!(store.calls.get(), 1, "{case}: initial read");
        call.save_build_reads(&store, "unit", "artifact", &[Row::new("wt", "new.rs", "new-hash")]);
        call.learn(&store, "one", &["app/bin/tool".into()].into_iter().collect());
        assert_eq!(call.build_reads(&store, "unit", "artifact"),
            Some(vec![Row::new("wt", "new.rs", "new-hash")]), "{case}");
        assert_eq!(call.build_reads(&store, "other", "artifact"), None, "{case}");
        assert_eq!(call.programs(&store, "one"), ["app/bin/tool".into()].into_iter().collect(), "{case}");
        assert_eq!(call.programs(&store, "two"), BTreeSet::new(), "{case}");
        assert_eq!(store.calls.get(), 1, "{case}: no store calls after deadline");
    }
}
