use cjin_rows::Row;
use cjin_store::BuildReads;
use std::collections::BTreeSet;

pub fn build_reads_suite<S: BuildReads>(fresh: impl Fn() -> S) {
    read_back(&fresh());
    replaced_whole(&fresh());
    none(&fresh());
    reads_none(&fresh());
    reads_back(&fresh());
    reads_replaced_whole(&fresh());
    programs_learned(&fresh());
}

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

fn rows(names: &[&str]) -> Vec<Row> {
    names.iter().map(|name| Row::new("file", *name, format!("hash-{name}"))).collect()
}

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|item| item.to_string()).collect()
}

fn read_back(store: &impl BuildReads) {
    store.save_build_writes("unit", &list(&["b", "a"])).expect("read back: save");
    assert_eq!(store.build_writes("unit"), Ok(Some(list(&["b", "a"]))), "read back: unit reads the saved files in order");
}

fn replaced_whole(store: &impl BuildReads) {
    store.save_build_writes("unit", &list(&["a", "b"])).expect("replaced whole: save");
    store.save_build_writes("other", &list(&["other-file"])).expect("replaced whole: save");
    store.save_build_writes("unit", &list(&["c"])).expect("replaced whole: save");
    assert_eq!(store.build_writes("unit"), Ok(Some(list(&["c"]))), "replaced whole: unit reads only the second save");
    assert_eq!(store.build_writes("other"), Ok(Some(list(&["other-file"]))), "replaced whole: other is untouched by unit's save");
    store.save_build_writes("unit", &[]).expect("replaced whole: save");
    assert_eq!(store.build_writes("unit"), Ok(Some(Vec::new())), "replaced whole: unit reads empty after an empty save");
    assert_eq!(store.build_writes("other"), Ok(Some(list(&["other-file"]))), "replaced whole: other is untouched by unit's empty save");
}

fn none(store: &impl BuildReads) {
    assert_eq!(store.build_writes("never-saved"), Ok(None), "none: a never-saved unit reads none");
}

fn reads_none(store: &impl BuildReads) {
    assert_eq!(store.build_reads("never-saved", "artifact"), Ok(None), "reads none: a never-saved key reads none");
}

fn reads_back(store: &impl BuildReads) {
    store.save_build_reads("unit", "artifact", &rows(&["b", "a"])).expect("reads back: save");
    let read = store.build_reads("unit", "artifact").map(|found| found.map(|mut found| { found.sort(); found }));
    assert_eq!(read, Ok(Some(rows(&["a", "b"]))), "reads back: the key reads the saved rows as a set");
}

fn reads_replaced_whole(store: &impl BuildReads) {
    store.save_build_reads("unit", "artifact", &rows(&["a", "b"])).expect("reads replaced whole: save");
    store.save_build_reads("unit", "other-artifact", &rows(&["c"])).expect("reads replaced whole: save");
    store.save_build_reads("other", "artifact", &rows(&["d"])).expect("reads replaced whole: save");
    store.save_build_reads("unit", "artifact", &rows(&["e"])).expect("reads replaced whole: save");
    assert_eq!(store.build_reads("unit", "artifact"), Ok(Some(rows(&["e"]))), "reads replaced whole: the key reads only the second save");
    assert_eq!(store.build_reads("unit", "other-artifact"), Ok(Some(rows(&["c"]))), "reads replaced whole: another artifact of the unit is untouched");
    assert_eq!(store.build_reads("other", "artifact"), Ok(Some(rows(&["d"]))), "reads replaced whole: the artifact of another unit is untouched");
    assert_eq!(store.build_reads("unit", "never-saved"), Ok(None), "reads replaced whole: an artifact the unit never saved reads none");
    assert_eq!(store.build_reads("never-saved", "artifact"), Ok(None), "reads replaced whole: a unit that never saved the artifact reads none");
    store.save_build_reads("unit", "artifact", &[]).expect("reads replaced whole: empty save");
    assert_eq!(store.build_reads("unit", "artifact"), Ok(Some(Vec::new())), "reads replaced whole: an empty save reads back empty, not none");
    assert_eq!(store.build_reads("unit", "other-artifact"), Ok(Some(rows(&["c"]))), "reads replaced whole: an empty save leaves another artifact untouched");
}

fn programs_learned(store: &impl BuildReads) {
    assert_eq!(store.programs("never-learned"), Ok(BTreeSet::new()), "programs learned: a never-learned test has no programs");
    store.learn_program("test", "b").expect("programs learned: learn");
    store.learn_program("test", "a").expect("programs learned: learn");
    store.learn_program("test", "a").expect("programs learned: learn again");
    assert_eq!(store.programs("test"), Ok(set(&["a", "b"])), "programs learned: the test has each learned program once");
    store.learn_program("other", "c").expect("programs learned: learn");
    assert_eq!(store.programs("test"), Ok(set(&["a", "b"])), "programs learned: another test's program does not reach the test");
    assert_eq!(store.programs("other"), Ok(set(&["c"])), "programs learned: the other test has its own program");
}
