// codechi:test zut
use super::shown::shown;
use crate::store_call::StoreCall;
use crate::with_store::run_with;
use cjin_store::{Deadline, History, Observations, OpenError, SavedRun};
use std::sync::mpsc;
use std::time::Duration;
use store_memory::Memory;

#[test]
fn shown_answers_a_result_id_with_its_stored_output() {
    let db = Memory::default();
    let test = "rs:a/doc/lib::src/governor.rs - governor::Governor (line 13)";
    let output = "---- src/governor.rs - governor::Governor (line 13) stdout ----\nassertion `left == right` failed\n  left: 1\n right: 2\n";
    let saved = |outcome: &str, output: &str| db.save_run(&SavedRun {
        test, key: outcome, rows: &[], duration_ms: 1, platform: "p", outcome, output, caller: "test", group: None,
    }).unwrap();
    let failed = saved("fail", output);
    let unended = saved("error", "doctest ended without a newline");
    for (asked, expected) in [
        (Some(failed.as_str()), Ok(output.to_string())),
        (Some(unended.as_str()), Ok("doctest ended without a newline\n".to_string())),
        (Some("18f2c3a0b1c2d3e4-f04a-0"), Err("4:show knows no result 18f2c3a0b1c2d3e4-f04a-0.\ntool fault: usage; slower path: cjin show --help".to_string())),
        (None, Ok(String::new())),
    ] {
        assert_eq!(shown(&db, asked, None), expected, "{asked:?}");
    }

    let found = Memory::default();
    found.save_finding("slow", "p:a", &[], "p:a took 40 s").unwrap();
    found.save_finding("listing", "", &[], "crates/x\tk\tcargo metadata failed").unwrap();
    found.save_finding("listing", "", &[], "crates/y\tk\t").unwrap();
    assert_eq!(
        shown(&found, None, None),
        Ok("slow: p:a took 40 s\nlisting: the tests of crates/x could not be listed: cargo metadata failed\n".to_string())
    );
}

#[test]
fn shown_names_the_stores_reason_when_the_store_cannot_be_used() {
    let id = "18f2c3a0b1c2d3e4-f04a-0";
    let newer = || OpenError::Newer { path: "proof.db".into(), found: 8, ours: 7 };
    let absent = || OpenError::Missing("proof.db".into());
    let late = || Memory::default().with_deadline(Deadline::new(Duration::ZERO));
    for (opened, asked, expected, notices) in [
        (Err(newer()), Some(id), Err("the stored output of result 18f2c3a0b1c2d3e4-f04a-0 cannot be read: Jin cannot use its store (the database proof.db has schema 8, newer than this program's 7; install the newer program).".to_string()), 1),
        (Err(newer()), None, Ok(String::new()), 1),
        (Err(absent()), Some(id), Err("4:show knows no result 18f2c3a0b1c2d3e4-f04a-0.\ntool fault: usage; slower path: cjin show --help".to_string()), 0),
        (Ok(late()), Some(id), Err("the stored output of result 18f2c3a0b1c2d3e4-f04a-0 cannot be read: Jin cannot use its store (output_for: the store's reads passed their 0 s budget; the tests it would have answered run fresh).".to_string()), 1),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(crate::store_call::CallKind::Show, move |line| send.send(line.to_owned()).unwrap());
        let result = run_with(opened, &call, &mut |db| shown(db, asked, call.unusable_reason()));
        assert_eq!(result, expected, "{asked:?}");
        assert_eq!(lines.try_iter().count(), notices, "{asked:?}");
    }

    let found = Memory::default();
    found.save_finding("slow", "p:a", &[], "p:a took 40 s").unwrap();
    found.save_finding("listing", "", &[], "crates/x\tk\tcargo metadata failed").unwrap();
    assert_eq!(
        shown(&found, None, Some("locked")),
        Ok("slow: p:a took 40 s\nlisting: the tests of crates/x could not be listed: cargo metadata failed\n".to_string())
    );
}
