use cjin_store::BuildWrites;

pub fn build_writes_suite<S: BuildWrites>(fresh: impl Fn() -> S) {
    read_back(&fresh());
    replaced_whole(&fresh());
    none(&fresh());
}

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

fn read_back(store: &impl BuildWrites) {
    store.save_build_writes("unit", &list(&["b", "a"])).expect("read back: save");
    assert_eq!(store.build_writes("unit"), Ok(list(&["b", "a"])), "read back: unit reads the saved files in order");
}

fn replaced_whole(store: &impl BuildWrites) {
    store.save_build_writes("unit", &list(&["a", "b"])).expect("replaced whole: save");
    store.save_build_writes("other", &list(&["other-file"])).expect("replaced whole: save");
    store.save_build_writes("unit", &list(&["c"])).expect("replaced whole: save");
    assert_eq!(store.build_writes("unit"), Ok(list(&["c"])), "replaced whole: unit reads only the second save");
    assert_eq!(store.build_writes("other"), Ok(list(&["other-file"])), "replaced whole: other is untouched by unit's save");
    store.save_build_writes("unit", &[]).expect("replaced whole: save");
    assert_eq!(store.build_writes("unit"), Ok(Vec::new()), "replaced whole: unit reads empty after an empty save");
    assert_eq!(store.build_writes("other"), Ok(list(&["other-file"])), "replaced whole: other is untouched by unit's empty save");
}

fn none(store: &impl BuildWrites) {
    assert_eq!(store.build_writes("never-saved"), Ok(Vec::new()), "none: a never-saved unit reads empty");
}
