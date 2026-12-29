use super::MissingStore;
use cjin_store::{BuildReads, Deadline, Store};
use cjin_store_contract::build_reads_suite;
use std::time::Duration;
use store_memory::Memory;

#[test]
fn missing_store_build_reads_contract() {
    let memory = Memory::default();
    build_reads_suite(|| MissingStore::new(&memory));
}

macro_rules! build_writes_cases {
    ($($name:ident: $recorded:expr, $unusable:expr, $expected:expr;)+) => {
        $(#[test]
        fn $name() {
            let memory = Memory::default();
            if let Some(files) = $recorded {
                memory.save_build_writes("unit", files).unwrap();
            }
            let memory = if $unusable { memory.with_deadline(Deadline::new(Duration::ZERO)) } else { memory };
            let store = MissingStore::new(&memory);
            if $unusable { assert!(store.first_commit().is_err()); }
            assert_eq!(store.build_writes("unit"), $expected);
        })+
    };
}

build_writes_cases! {
    build_writes_absent: None::<&[String]>, false, Ok(None);
    build_writes_unusable: Some(&["target/output".to_string()][..]), true, Ok(None);
    build_writes_recorded_empty: Some(&[][..]), false, Ok(Some(vec![]));
}
