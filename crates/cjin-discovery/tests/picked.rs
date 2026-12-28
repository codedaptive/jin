// codechi:test zut
use cjin_cases::RunnerConfig;
use cjin_rows::{Row, WT};
use cjin_store::Inventories;
use runner_fake::Fake;
use store_memory::Memory;

#[test]
fn pending_listing_of_a_gone_file_stops_only_when_picked() {
    use cjin_store::{Observations, SavedRun};
    let db = Memory::default();
    let configs = [RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["p".into()], program: None }];
    let rows = [Row::new(WT, "p/a.py", "old")];
    db.save_inventory_needing("r:p", "k", &rows, &["r:t".into()], &[], None).unwrap();
    db.save_run(&SavedRun {
        test: "r:t", key: "k", rows: &rows, duration_ms: 1, platform: "p", outcome: "pass", reason: None,
        output: "", caller: "test", group: None,
    }).unwrap();
    let runner = Fake {
        listing_error: Some(cjin_runner::ListingError::Pending { fault: None, message: "boom".into(), tracer_fault: false, tests: vec![], stop: None, changed: None }),
        ..Default::default()
    };
    let line = "r:t tests p/a.py, which no longer exists. Delete the test or point it at the new file.\nboom";
    for picked in [false, true] {
        if picked {
            let other_rows = [Row::new(WT, "p/b.py", "old")];
            db.save_inventory_needing("r:p", "k", &[rows[0].clone(), other_rows[0].clone()], &["r:t".into(), "r:u".into()], &[], None).unwrap();
            db.save_run(&SavedRun {
                test: "r:u", key: "k", rows: &other_rows, duration_ms: 1, platform: "p", outcome: "pass",
                output: "", caller: "test", group: None, reason: None,
            }).unwrap();
        }
        let (_, _, _, refused) = cjin_discovery::discover_picked(
            &configs, &|_| &runner, &|_| {}, &|_| cjin_rows::ABSENT.into(), &db, &|test| picked && test == "r:t",
        ).unwrap();
        assert_eq!(refused.failed, ["r:p"], "picked={picked}");
        if picked {
            assert_eq!(refused.fatal, Some(format!("1:{line}")));
            assert_eq!(refused.findings, ["r:u tests p/b.py, which no longer exists. Delete the test or point it at the new file.\nboom"]);
            assert_eq!(refused.messages, [format!("r:p: {line}")]);
        } else {
            assert_eq!(refused.fatal, None);
            assert!(refused.findings.is_empty(), "{:?}", refused.findings);
            assert_eq!(refused.messages, [format!("r:p: {line}")]);
            assert_eq!(refused.listing_why("r:p"), format!("r:p: {line}"));
        }
    }
}
