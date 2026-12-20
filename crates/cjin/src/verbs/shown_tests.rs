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
    let skipped = saved("skipped", "");
    let old_skip = saved("error", "the runner did not run exactly one test: 1 skipped in 0.01s");
    for (name, asked, json, expected) in [
        ("fail text", Some(failed.as_str()), false, Ok(output.to_string())),
        ("unended text", Some(unended.as_str()), false, Ok("doctest ended without a newline\n".to_string())),
        ("skip text", Some(skipped.as_str()), false, Ok("3 is a skip of rs:a/doc/lib::src/governor.rs - governor::Governor (line 13): the test did not run, so it has no result.\n".to_string())),
        ("old skip text", Some(old_skip.as_str()), false, Ok("4 is a skip of rs:a/doc/lib::src/governor.rs - governor::Governor (line 13): the test did not run, so it has no result.\n".to_string())),
        ("unknown text", Some("18f2c3a0b1c2d3e4-f04a-0"), false, Err("4:show knows no result 18f2c3a0b1c2d3e4-f04a-0.\ntool fault: usage; slower path: cjin show --help".to_string())),
        ("unknown json", Some("18f2c3a0b1c2d3e4-f04a-0"), true, Err("4:show knows no result 18f2c3a0b1c2d3e4-f04a-0.\ntool fault: usage; slower path: cjin show --help".to_string())),
        ("findings", None, false, Ok(String::new())),
    ] {
        assert_eq!(shown(&db, asked, json, None), expected, "{name}");
    }
    for (name, id, expected) in [
        ("fail json", failed.as_str(), serde_json::json!({"kind": "result", "id": "1", "test": "rs:a/doc/lib::src/governor.rs - governor::Governor (line 13)", "key": "fail", "when": "1970-01-01T00:00:00.001Z", "outcome": "fail"})),
        ("skip json", skipped.as_str(), serde_json::json!({"kind": "skip", "id": "3", "test": "rs:a/doc/lib::src/governor.rs - governor::Governor (line 13)", "key": "skipped", "when": "1970-01-01T00:00:00.003Z"})),
    ] {
        let text = shown(&db, Some(id), true, None).unwrap();
        assert!(text.ends_with('\n') && !text.strip_suffix('\n').unwrap().ends_with('\n'), "{name}");
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value, expected, "{name}");
        if name == "skip json" {
            assert!(value.get("outcome").is_none(), "{name}");
        }
    }

    let found = Memory::default();
    found.save_finding("slow", "p:a", &[], "p:a took 40 s").unwrap();
    found.save_finding("listing", "", &[], "crates/x\tk\tcargo metadata failed").unwrap();
    found.save_finding("listing", "", &[], "crates/y\tk\t").unwrap();
    assert_eq!(
        shown(&found, None, false, None),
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
        (Ok(late()), Some(id), Err("the stored output of result 18f2c3a0b1c2d3e4-f04a-0 cannot be read: Jin cannot use its store (observation_of: the store's reads passed their 0 s budget).".to_string()), 1),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(crate::store_call::CallKind::Show, move |line| send.send(line.to_owned()).unwrap());
        let result = run_with(opened, &call, crate::on_unusable::OnUnusable::Empty, &mut |db| shown(db, asked, false, call.unusable_reason()));
        assert_eq!(result, expected, "{asked:?}");
        assert_eq!(lines.try_iter().count(), notices, "{asked:?}");
    }

    let found = Memory::default();
    found.save_finding("slow", "p:a", &[], "p:a took 40 s").unwrap();
    found.save_finding("listing", "", &[], "crates/x\tk\tcargo metadata failed").unwrap();
    assert_eq!(
        shown(&found, None, false, Some("locked")),
        Ok("slow: p:a took 40 s\nlisting: the tests of crates/x could not be listed: cargo metadata failed\n".to_string())
    );
}
