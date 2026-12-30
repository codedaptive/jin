// codechi:test zit
use super::*;
use cjin_rows::{RowSource, WatchedChanges, LIST};
use cjin_runner::{Discovery, ListingError};
use std::collections::BTreeSet;
use std::fs;
use std::time::{Instant, SystemTime};

#[test]
fn kept_listing_distinguishes_content_writes_from_name_changes() {
    let mut failed = Vec::new();
    for (label, expected) in [
        ("edit", None), ("create-remove", Some("a")), ("new-package", Some("a")), ("new-package-removed", Some("a")),
    ] {
        let result = std::panic::catch_unwind(|| {
            let tmp = tempfile::tempdir().unwrap();
            let top = tmp.path();
            fs::create_dir(top.join("a")).unwrap();
            fs::write(top.join("a/x"), "before").unwrap();
            let evaluator = Evaluator::new(top).set_up().unwrap();
            let discovery = Discovery { rows: vec![evaluator.now(LIST, "a")], tests: vec![], ignored: vec![], uncollected: vec![], roles: Default::default(), evidence: Default::default() };
            tracer_fake::settle(top, None);
            let since = Instant::now();
            let started = SystemTime::now();
            let events = |_: SystemTime| {
                let (written, named): (&[&str], &[&str]) = match label {
                    "edit" => {
                        fs::write(top.join("a/x"), "after").unwrap();
                        (&["a/x"], &[])
                    }
                    "create-remove" => {
                        fs::write(top.join("a/tmp"), "temporary").unwrap();
                        fs::remove_file(top.join("a/tmp")).unwrap();
                        (&["a/tmp"], &["a/tmp"])
                    }
                    "new-package" => {
                        fs::create_dir_all(top.join("a/newpkg/__pycache__")).unwrap();
                        fs::write(top.join("a/newpkg/__pycache__/m.pyc"), "bytecode").unwrap();
                        (&["a/newpkg", "a/newpkg/__pycache__", "a/newpkg/__pycache__/m.pyc"],
                         &["a/newpkg", "a/newpkg/__pycache__", "a/newpkg/__pycache__/m.pyc"])
                    }
                    "new-package-removed" => {
                        fs::create_dir_all(top.join("a/newpkg/__pycache__")).unwrap();
                        fs::write(top.join("a/newpkg/__pycache__/m.pyc"), "bytecode").unwrap();
                        fs::remove_dir_all(top.join("a/newpkg")).unwrap();
                        (&["a/newpkg", "a/newpkg/__pycache__", "a/newpkg/__pycache__/m.pyc"],
                         &["a/newpkg", "a/newpkg/__pycache__", "a/newpkg/__pycache__/m.pyc"])
                    }
                    _ => unreachable!(),
                };
                WatchedChanges { written: written.iter().map(|s| (*s).to_owned()).collect(),
                    named: named.iter().map(|s| (*s).to_owned()).collect(), lost: false, late: false, mark_error: None }
            };
            let watcher = crate::legacy_watcher::LegacyWatcher(&events);
            let tracer = tracer_fake::Fake::new([]);
            let ctx = Execution { config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &evaluator,
                state: top, tracer: &tracer, tools: None, events: Some(&watcher),
                permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
            let found = ctx.kept_listing(started, since, "a", discovery, None);
            match expected {
                None => assert!(found.is_ok(), "{label}: {:?}", found.err()),
                Some(name) => assert!(matches!(&found, Err(ListingError::Pending { unkept: Some(cjin_runner::Unkept::Changed(changed)), .. }) if changed == name), "{label}: {:?}", found.err()),
            }
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
