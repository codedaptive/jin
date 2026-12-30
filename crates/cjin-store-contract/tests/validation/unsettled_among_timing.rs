// codechi:test validation
use ccsrv_db::OpenMode;
use cjin_store::{Observations, SavedRun};
use cjin_store_db::open_store;
use std::time::{Duration, Instant};

#[test]
fn unsettled_among_reads_a_large_store_within_the_60_s_call_read_budget() {
    for ids in [2_000, 20_000] {
        let dir = tempfile::tempdir().unwrap();
        let prefixes: Vec<_> = (0..101).map(|p| format!("rs:crates/p{p:03}/")).collect();
        let keys: Vec<_> = (0..10).map(|j| format!("k{j}")).collect();
        let seed_start = Instant::now();
        for first in (0..ids).step_by(50) {
            let names: Vec<_> = (first..(first + 50).min(ids))
                .map(|i| format!("rs:crates/p{:03}/t{i}", i % 101))
                .collect();
            let mut runs = Vec::with_capacity(names.len() * 10);
            for (offset, name) in names.iter().enumerate() {
                let i = first + offset;
                for (j, key) in keys.iter().enumerate() {
                    let outcome = if (i + j) % 10 != 0 { "pass" } else if i % 2 == 0 { "error" } else { "fail" };
                    runs.push(SavedRun {
                        test: name, key, rows: &[], duration_ms: Some(1), platform: "p", outcome, reason: None,
                        output: if outcome == "pass" { "" } else { "boom" }, caller: "test", group: None,
                    });
                }
            }
            let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            let start = Instant::now();
            let saved = db.save_runs(&runs, &[]);
            let took = start.elapsed();
            assert!(took < Duration::from_secs(60),
                "seed write exceeded the 60 s store write deadline (SPEC 10.13): ids={ids}, elapsed={took:?}");
            assert!(saved.is_ok(),
                "seed write failed under the 60 s store write deadline (SPEC 10.13): ids={ids}, elapsed={took:?}, result={saved:?}");
        }
        let seed_took = seed_start.elapsed();
        let db = open_store(dir.path(), "proof", "proof", OpenMode::ReadOnly).unwrap();
        let start = Instant::now();
        let found = db.unsettled_among(&prefixes);
        let took = start.elapsed();
        eprintln!(
            "unsettled_among wall time: ids={ids}, runs={}, seed seconds={:.3}, read seconds={:.3}, threshold=60 s call read budget (SPEC 10.13), outer bound=300 s (SPEC 7.8)",
            ids * 10, seed_took.as_secs_f64(), took.as_secs_f64(),
        );
        assert!(found.is_ok(),
            "unsettled_among read failed with 60 s call read budget (SPEC 10.13): ids={ids}, elapsed={took:?}, result={found:?}");
        assert!(took < Duration::from_secs(60),
            "unsettled_among wall time exceeded 60 s call read budget (SPEC 10.13): ids={ids}, elapsed={took:?}");
    }
}
