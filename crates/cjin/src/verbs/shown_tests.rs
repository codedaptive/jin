// codechi:test zut
use super::shown;
use cjin_cases::RunnerConfig;
use cjin_procedure::ListingWhy;
use cjin_store::{CallKind, CallStart, History, Observations, SavedRun};
use store_memory::Memory;

#[test]
fn shown_selects_findings_or_one_result() {
    let db = Memory::default();
    let run = |test, output| SavedRun {
        test, key: "k", rows: &[], duration_ms: Some(1), platform: "p", outcome: "fail", reason: None,
        output, caller: "test", group: None,
    };
    let id = db.save_run(&run("p:t", "boom\n"), &[]).unwrap();
    let cleared = db.save_run(&SavedRun { outcome: "error", ..run("p:cleared", "cleared\n") }, &[]).unwrap();
    db.forget_test("p:cleared", &["k".into()], None).unwrap();
    let replaced = db.save_run(&run("p:replaced", "old\n"), &[]).unwrap();
    let replacement = db.save_runs_replacing(
        &[run("p:replaced", "new\n")], "", "", &[], &[("p:replaced".into(), vec!["k".into()])], &[], &[],
    ).unwrap().remove(0);
    db.save_finding("kind", "p:t", &[], "message").unwrap();
    let unknown = |id: &str| Err(format!("4:show knows no result {id}.\ntool fault: usage; slower path: cjin show --help"));
    for (result, expected) in [
        (Some(id.as_str()), Ok("boom\n".into())),
        (Some(cleared.as_str()), unknown(&cleared)),
        (Some(replaced.as_str()), unknown(&replaced)),
        (Some(replacement.as_str()), Ok("new\n".into())),
        (None, Ok("kind: message\n".into())),
    ] {
        assert_eq!(shown(&db, result, &[], &|_| panic!("no configured roots")), expected, "{result:?}");
    }
}

#[test]
fn shown_reports_an_open_call_without_changing_result_output() {
    let db = Memory::default();
    db.start_call(&CallStart {
        pid: 7319, started_ms: 1700123456789, folder: "/work".into(), commit: None, kind: CallKind::Prove,
    }).unwrap();
    let id = db.save_run(&SavedRun {
        test: "p:t", key: "k", rows: &[], duration_ms: Some(1), platform: "p", outcome: "fail", reason: None,
        output: "boom\n", caller: "test", group: None,
    }, &[]).unwrap();
    let reader = db.reopen();
    assert_eq!(shown(&reader, Some(&id), &[], &|_| panic!("no configured roots")), Ok("boom\n".into()));
    let text = shown(&reader, None, &[], &|_| panic!("no configured roots")).unwrap();
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines.len(), 1, "{text:?}");
    assert!(lines[0].contains("no recorded end"), "{text:?}");
    let tokens: Vec<_> = lines[0].split(|c: char| !c.is_ascii_alphanumeric()).filter(|s| !s.is_empty()).collect();
    assert!(tokens.windows(2).any(|pair| pair == ["PID", "7319"]), "{text:?}");
    assert!(tokens.windows(2).any(|pair| pair == ["1700123456789", "ms"]), "{text:?}");
}

#[test]
fn shown_uses_current_listing_answers_for_configured_roots() {
    let mut failed = Vec::new();
    for (label, note) in [
        ("clean without roles", "py:clean\tcode\t"),
        ("clean with roles", "py:clean\tcode\t\t{\"clean/test_a.py\":\"TestFile\"}\tfree"),
    ] {
        let row = std::panic::catch_unwind(|| {
            let db = Memory::default();
            db.save_feedback("listing", &["clean".into()], note).unwrap();
            db.save_feedback("listing", &["removed".into()], "py:removed\tcode\tremoved failure").unwrap();
            let runners = [RunnerConfig {
                name: "py".into(), kind: "pytest".into(), roots: vec!["clean".into(), "failed".into()], program: None,
            }];
            let reader = |source: &str| Ok(match source {
                "py:clean" => Some(ListingWhy::Clean),
                "py:failed" => Some(ListingWhy::Failed("failed marker".into())),
                _ => None,
            });
            let text = shown(&db, None, &runners, &reader).unwrap();
            assert!(text.contains("failed marker"), "{label}: {text}");
            assert!(!text.contains("removed failure"), "{label}: {text}");
            assert!(!text.contains("TestFile"), "{label}: {text}");
            assert!(!text.lines().any(|line| line.contains("clean") && line.contains("could not be listed")), "{label}: {text}");
            assert!(text.find("failed marker").unwrap() < text.find("clean").unwrap(), "{label}: {text}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
