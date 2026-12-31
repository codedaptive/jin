// codechi:test zut
use super::shown::shown;
use crate::store_call::StoreCall;
use crate::with_store::run_with;
use cjin_store::{Deadline, History, Observations, OpenError, SavedRun};
use serde_json::json;
use std::sync::mpsc;
use std::time::Duration;
use store_memory::Memory;

#[test]
fn shown_answers_stored_skips_unknown_ids_and_findings() {
    let db = Memory::default();
    db.save_run(&SavedRun {
        test: "test", key: "error", rows: &[], duration_ms: 1, platform: "p", outcome: "error",
        output: "the runner did not run exactly one test: 1 skipped in 0.01s", caller: "test", group: None,
    }).unwrap();
    db.save_finding("slow", "p:a", &[], "p:a took 40 s").unwrap();
    db.save_finding("listing", "", &[], "crates/x\tk\tcargo metadata failed").unwrap();
    db.save_finding("listing", "", &[], "crates/y\tk\t").unwrap();
    for (name, asked, unusable, expected) in [
        ("old skip text", Some("1"), None, Ok(("1 is a skip of test: the test did not run, so it has no result.\n".to_string(), None))),
        ("unknown text", Some("id"), None, Err("4:show knows no result id.\ntool fault: usage; slower path: cjin show --help".to_string())),
        ("findings", None, None, Ok(("slow: p:a took 40 s\nlisting: the tests of crates/x could not be listed: cargo metadata failed\n".to_string(), None))),
        ("findings with unusable store", None, Some("locked"), Ok(("slow: p:a took 40 s\nlisting: the tests of crates/x could not be listed: cargo metadata failed\n".to_string(), None))),
    ] {
        assert_eq!(shown(&db, asked, false, unusable), expected, "{name}");
    }
    let (text, fault) = shown(&db, Some("id"), true, None).unwrap();
    assert!(text.ends_with('\n') && !text.strip_suffix('\n').unwrap().ends_with('\n'), "unknown json");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&text).unwrap(), json!({"kind":"not-found", "id":"id"}), "unknown json");
    assert_eq!(fault.as_deref(), Some("4:show knows no result id.\ntool fault: usage; slower path: cjin show --help"), "unknown json");
}

#[test]
fn shown_names_the_stores_reason_when_the_store_cannot_be_used() {
    let id = "18f2c3a0b1c2d3e4-f04a-0";
    let newer = || OpenError::Newer { path: "proof.db".into(), found: 8, ours: 7 };
    let absent = || OpenError::Missing("proof.db".into());
    let late = || Memory::default().with_deadline(Deadline::new(Duration::ZERO));
    for (name, opened, asked, json_mode, expected, object, notices) in [
        ("newer text", Err(newer()), Some(id), false, Err("the stored output of result 18f2c3a0b1c2d3e4-f04a-0 cannot be read: Jin cannot use its store (the database proof.db has schema 8, newer than this program's 7; install the newer program).".to_string()), None, 1),
        ("newer json", Err(newer()), Some(id), true, Ok((String::new(), Some("the stored output of result 18f2c3a0b1c2d3e4-f04a-0 cannot be read: Jin cannot use its store (the database proof.db has schema 8, newer than this program's 7; install the newer program).".to_string()))), Some(json!({"kind":"store-unusable", "reason":"the database proof.db has schema 8, newer than this program's 7; install the newer program"})), 1),
        ("newer findings", Err(newer()), None, false, Ok((String::new(), None)), None, 1),
        ("absent", Err(absent()), Some(id), false, Err("4:show knows no result 18f2c3a0b1c2d3e4-f04a-0.\ntool fault: usage; slower path: cjin show --help".to_string()), None, 0),
        ("deadline", Ok(late()), Some(id), false, Err("the stored output of result 18f2c3a0b1c2d3e4-f04a-0 cannot be read: Jin cannot use its store (observation_of: the store's reads passed their 0 s budget).".to_string()), None, 1),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(crate::store_call::CallKind::Show, move |line| send.send(line.to_owned()).unwrap());
        let result = run_with(opened, &call, crate::on_unusable::OnUnusable::Empty, &mut |db| shown(db, asked, json_mode, call.unusable_reason()));
        if let Some(object) = object {
            let (text, fault) = result.unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(text.ends_with('\n') && !text.strip_suffix('\n').unwrap().ends_with('\n'), "{name}");
            assert_eq!(serde_json::from_str::<serde_json::Value>(&text).unwrap(), object, "{name}");
            assert_eq!(fault, expected.unwrap().1, "{name}");
        } else {
            assert_eq!(result, expected, "{name}");
        }
        assert_eq!(lines.try_iter().count(), notices, "{name}");
    }
}
