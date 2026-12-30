use crate::stored_listings::stored_listings;
use crate::MissingStore;
use cjin_cases::RunnerConfig;
use cjin_rows::{Row, WT};
use cjin_store::Inventories;
use store_memory::Memory;

#[test]
fn only_a_cargo_source_with_no_matching_inventory_needs_a_build() {
    let memory = Memory::default();
    let rows = vec![Row::new(WT, "kept/input", "v1")];
    memory.save_failed_inventory("rs:kept", "stored", &rows, "1:collection failed").unwrap();
    let configs = [
        RunnerConfig { name: "rs".into(), kind: "cargo".into(), roots: vec!["kept".into(), "new".into()], program: None },
        RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["other".into()], program: None },
    ];
    let (stored, to_build) = stored_listings(&configs, &|_| "v1".into(), &MissingStore::new(&memory)).unwrap();
    assert_eq!(to_build, ["new"]);
    assert_eq!(stored.len(), 3);
    assert_eq!(stored["rs:kept"].as_ref().map(|inventory| inventory.key.as_str()), Some("stored"));
    assert!(stored["rs:new"].is_none());
    assert!(stored["py:other"].is_none());
}
