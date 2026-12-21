// codechi:test zit
use cjin_cases::RunnerConfig;
use cjin_discovery::{discover_all, matching_inventory};
use cjin_rows::{Row, WT};
use cjin_store::Inventories;
use runner_fake::Fake;
use store_memory::Memory;

#[test]
fn matching_inventory_matches_with_or_without_a_recorded_map() {
    for (source, map) in [("missing", None), ("recorded", Some(Default::default()))] {
        let db = Memory::default();
        db.save_inventory_needing(source, "k", &[Row::new(WT, "a", "1")], &[], &[], map.as_ref()).unwrap();
        assert!(matching_inventory(&db, source, &|r| r.hash.clone()).unwrap().is_some(), "matching rows, {source} map");
    }
}

#[test]
fn fresh_listing_records_features() {
    let db = Memory::default();
    let features: std::collections::BTreeMap<String, String> = [("kit::seams".to_string(), "a/feat".to_string())].into();
    let configs = [RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }];
    let runner = Fake { rows: vec![Row::new(WT, "a", "1")], needs_features_folders: features.clone(), ..Default::default() };
    let (_, _, _, refused) = discover_all(&configs, &Default::default(), &|_| &runner, &|_, _| {}, &|r| r.hash.clone(), &|r| r.hash.clone(), &db, std::time::Duration::from_secs(360)).unwrap();
    assert_eq!(refused.needs_features_folders, features);
    assert_eq!(db.inventories_of("r:a").unwrap()[0].needs_features, Some(features));
}

#[test]
fn cached_listing_restores_features() {
    let db = Memory::default();
    let features: std::collections::BTreeMap<String, String> = [("kit::seams".to_string(), "a/feat".to_string())].into();
    let configs = [RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }];
    db.save_inventory_needing("r:a", "k", &[Row::new(WT, "a", "1")], &[], &[], Some(&features)).unwrap();
    let (_, listed, _, refused) = discover_all(&configs, &Default::default(), &|_| panic!("cached listing was run"), &|_, _| {}, &|r| r.hash.clone(), &|r| r.hash.clone(), &db, std::time::Duration::from_secs(360)).unwrap();
    assert!(listed.is_empty());
    assert_eq!(refused.needs_features_folders, features);
}

#[test]
fn listing_without_recorded_features_is_relisted() {
    let db = Memory::default();
    let features: std::collections::BTreeMap<String, String> = [("kit::seams".to_string(), "a/feat".to_string())].into();
    let configs = [RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }];
    db.save_inventory("r:a", "k", &[Row::new(WT, "a", "1")], &[], &[]).unwrap();
    let runner = Fake { rows: vec![Row::new(WT, "a", "1")], needs_features_folders: features.clone(), ..Default::default() };
    let (_, listed, _, _) = discover_all(&configs, &Default::default(), &|_| &runner, &|_, _| {}, &|r| r.hash.clone(), &|r| r.hash.clone(), &db, std::time::Duration::from_secs(360)).unwrap();
    assert_eq!(listed, ["r:a"]);
    assert!(db.inventories_of("r:a").unwrap().iter().any(|inv| inv.needs_features.as_ref() == Some(&features)));
}
