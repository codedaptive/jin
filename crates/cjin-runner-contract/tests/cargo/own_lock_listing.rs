// codechi:test zit
use super::review_k12::{isolated, write};
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

#[test]
fn cargo_listing_keeps_root_when_metadata_creates_its_lock() {
    if !isolated("cargo::own_lock_listing::cargo_listing_keeps_root_when_metadata_creates_its_lock") {
        return;
    }
    fixture("cargo", &["Cargo.toml", "src/lib.rs"], |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "Cargo.toml", "[package]\nname = 'root'\nversion = '0.1.0'\nedition = '2021'\n");
        write(top, "src/lib.rs", "#[test] fn root_test() {}\n");
        assert!(!top.join("Cargo.lock").exists());
        let mut config = ctx.config.clone();
        config.runners[0].roots = vec![".".into()];
        tracer_fake::settle(top, Some(ctx.state));
        let observed = AtomicBool::new(false);
        let events = |_| {
            if top.join("Cargo.lock").exists() {
                observed.store(true, Ordering::SeqCst);
                cjin_rows::WatchedChanges {
                    written: ["Cargo.lock".into()].into(), named: ["Cargo.lock".into()].into(), lost: false, late: false, mark_error: None,
                }
            } else {
                cjin_rows::WatchedChanges::default()
            }
        };
        let watcher = crate::legacy_watcher::LegacyWatcher(&events);
        let ctx = Execution { config: &config, events: Some(&watcher), ..ctx };
        let store = store_memory::Memory::default();
        let found = Cargo::new(ctx).listing_only().with_build_reads(&store)
            .list(&config.runners[0], &config.runners[0].roots[0].path).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(top.join("Cargo.lock").is_file());
        assert!(observed.load(Ordering::SeqCst));
        assert!(found.rows.iter().any(|row| row.kind == cjin_rows::LIST && row.name == "."), "{:?}", found.rows);
        assert!(found.tests.iter().any(|id| id.ends_with("::root_test")), "{:?}", found.tests);
    });
}
