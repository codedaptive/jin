// codechi:test zit
use crate::Refused;
use cjin_cases::RunnerConfig;
use cjin_rows::{Row, ABSENT, WT};
use cjin_runner::ListingError;
use cjin_store::{Inventories, Observations, SavedRun};
use runner_fake::Fake;
use store_memory::Memory;

#[test]
fn refuse_listing_rows() {
    let config = RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None };
    let diagnosis = (1..=60).map(|n| format!("l{n}")).collect::<Vec<_>>().join("\n");
    let bounded = "10 earlier lines (31 bytes) not shown\n\
        l11\nl12\nl13\nl14\nl15\nl16\nl17\nl18\nl19\nl20\n\
        l21\nl22\nl23\nl24\nl25\nl26\nl27\nl28\nl29\nl30\n\
        l31\nl32\nl33\nl34\nl35\nl36\nl37\nl38\nl39\nl40\n\
        l41\nl42\nl43\nl44\nl45\nl46\nl47\nl48\nl49\nl50\n\
        l51\nl52\nl53\nl54\nl55\nl56\nl57\nl58\nl59\nl60";
    let tail = "11 earlier lines (35 bytes) not shown\n\
        l12\nl13\nl14\nl15\nl16\nl17\nl18\nl19\nl20\n\
        l21\nl22\nl23\nl24\nl25\nl26\nl27\nl28\nl29\nl30\n\
        l31\nl32\nl33\nl34\nl35\nl36\nl37\nl38\nl39\nl40\n\
        l41\nl42\nl43\nl44\nl45\nl46\nl47\nl48\nl49\nl50\n\
        l51\nl52\nl53\nl54\nl55\nl56\nl57\nl58\nl59\nl60";
    let stop = "x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let rows = [
        ("pending finding", ListingError::Pending {
            message: format!("1:{diagnosis}"), tracer_fault: false, tests: vec!["py:a/test_one.py::test_one".into()],
        }),
        ("pending message", ListingError::Pending {
            message: diagnosis.clone(), tracer_fault: false, tests: vec!["py:a/test_one.py::test_one".into()],
        }),
        ("tracer fault", ListingError::Pending { message: diagnosis.clone(), tracer_fault: true, tests: vec![] }),
        ("stopped", ListingError::Pending {
            message: format!("{diagnosis}\n{}", cjin_runner::told_to_stop("x")), tracer_fault: false, tests: vec![],
        }),
        ("picked gone", ListingError::Pending { message: diagnosis.clone(), tracer_fault: false, tests: vec![] }),
    ];
    let mut failures = Vec::new();
    for (name, error) in rows {
        let db = Memory::default();
        let gone = name == "picked gone";
        if gone {
            let rows = [Row::new(WT, "a/a.py", "old")];
            db.save_inventory_needing("py:a", "k", &rows, &["py:t".into()], &[], None).unwrap();
            db.save_run(&SavedRun {
                test: "py:t", key: "k", rows: &rows, duration_ms: 1, platform: "p", outcome: "pass",
                output: "", caller: "test", group: None,
            }).unwrap();
        }
        let runner = Fake { listing_error: None, ..Default::default() };
        let mut refused = Refused::default();
        let result = refused.refuse_listing(
            error, &config, "a", &runner, &db,
            &|_| if gone { ABSENT.into() } else { "1".into() }, &|test| gone && test == "py:t",
        );
        let returned = match result {
            Ok(tests) => tests,
            Err(error) => {
                failures.push(format!("{name}: returned error {error}"));
                continue;
            }
        };
        let message = format!("py:a: {bounded}");
        let whole = format!("py:a: {diagnosis}");
        let checks = match name {
            "pending finding" => vec![
                ("findings", refused.findings == [bounded]),
                ("pending", refused.pending.first().is_some_and(|(_, reasons)| reasons == &[bounded])),
            ],
            "pending message" => vec![
                ("messages", refused.messages == [message.clone()]),
                ("whole", refused.whole == [whole]),
                ("pending", refused.pending.first().is_some_and(|(_, reasons)| reasons == &[message])),
            ],
            "tracer fault" => vec![
                ("messages", refused.messages == [message]),
                ("whole", refused.whole == [whole]),
                ("tracer_faulted", refused.tracer_faulted == ["py:a"]),
            ],
            "stopped" => vec![
                ("stopped return", returned.is_none()),
                ("stopped", refused.stopped == Some(("py:a".into(), format!("{tail}\n{stop}")))),
                ("ended by stop", refused.stopped.as_ref().is_some_and(|(_, text)| cjin_runner::ended_by_stop(text))),
                ("messages", refused.messages == [format!("py:a: {tail}\n{stop}")]),
                ("whole", refused.whole == [format!("py:a: {diagnosis}\n{stop}")]),
            ],
            "picked gone" => vec![("fatal", refused.fatal == Some(format!(
                "1:11 earlier lines (119 bytes) not shown\n{}",
                bounded.strip_prefix("10 earlier lines (31 bytes) not shown\n").unwrap()
            )))],
            _ => unreachable!(),
        };
        if name != "stopped" && returned.is_none() {
            failures.push(format!("{name}: walk stopped unexpectedly"));
        }
        for (field, passed) in checks {
            if !passed {
                failures.push(format!("{name}: {field} did not match; refused={refused:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
