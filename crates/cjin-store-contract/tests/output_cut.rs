// codechi:test zit
use ccsrv_db::OpenMode;
use cjin_rows::cut_count;
use cjin_store::{History, Observations, SavedRun, StoredOutcome, SKIPPED};
use cjin_store_db::{open_store, store_path};
use rusqlite::{params, Connection};
mod support;
use support::{both, both_kinds, prune, read, run};

#[test]
fn saved_output_is_cut_on_character_boundaries_after_classifying_the_whole() {
    let rows = [
        ("long pass", "pass", format!("{}{}", "h".repeat(40_000), "t".repeat(40_000)),
            format!("{}\n[jin: 14464 characters cut]\n{}", "h".repeat(32_768), "t".repeat(32_768))),
        ("two-byte fail", "fail", format!("a{}", "é".repeat(70_000)),
            format!("a{}\n[jin: 4465 characters cut]\n{}", "é".repeat(32_767), "é".repeat(32_768))),
        ("four-byte fail", "fail", format!("ab{}", "🦀".repeat(70_000)),
            format!("ab{}\n[jin: 4466 characters cut]\n{}", "🦀".repeat(32_766), "🦀".repeat(32_768))),
        ("boundary pass", "pass", "y".repeat(65_536), "y".repeat(65_536)),
        ("boundary fail", "fail", "y".repeat(65_536), "y".repeat(65_536)),
        ("skip in middle", "error", format!("{}the test was skipped when run, so it proves nothing{}", "e".repeat(40_000), "e".repeat(40_000)),
            format!("{}\n[jin: 14515 characters cut]\n{}", "e".repeat(32_768), "e".repeat(32_768))),
    ];
    let failures = std::cell::RefCell::new(Vec::new());
    for (name, outcome, text, expected) in &rows {
        let store = std::cell::Cell::new(0);
        both_kinds(|_, db| {
            let store_name = if store.replace(1) == 0 { "memory" } else { "database" };
            let saved = SavedRun { test: "sw:a", output: text, ..run(name, outcome, &[]) };
            let id = db.save_runs_made_with(&[saved], "swift-run", "", &[("tool".into(), "1".into())], &[]).unwrap().remove(0);
            if db.output_for(&id).unwrap().as_deref() != Some(expected.as_str()) {
                failures.borrow_mut().push((name, store_name, "output"));
            }
            if *name == "skip in middle" {
                let seen = db.observations_of(&["sw:a".into()]).unwrap();
                if read(&seen[&("sw:a".into(), (*name).into())])[0].outcome != SKIPPED {
                    failures.borrow_mut().push((name, store_name, "stored outcome"));
                }
                if db.observation_of(&id).unwrap().unwrap().outcome != StoredOutcome::Skip {
                    failures.borrow_mut().push((name, store_name, "observation outcome"));
                }
            }
        });
    }
    assert_eq!(failures.into_inner(), vec![], "output-cut rows");
    let head = "é".repeat(32_768);
    let tail = "界".repeat(32_768);
    for outcome in ["pass", "fail", "error", "skipped"] {
        for (name, input, expected, count) in [
            ("short", "x".repeat(65_535), "x".repeat(65_535), None),
            ("boundary", "x".repeat(65_536), "x".repeat(65_536), None),
            ("multibyte", format!("{head}abc{tail}"), format!("{head}\n[jin: 3 characters cut]\n{tail}"), Some(3)),
        ] {
            both(|db| {
                let id = db.save_run(&SavedRun { output: &input, ..run(name, outcome, &[]) }, &[]).unwrap();
                let saved = db.output_for(&id).unwrap().unwrap();
                assert_eq!(saved, expected, "{outcome} {name}");
                assert_eq!(cut_count(&saved), count, "{outcome} {name}");
            });
        }
    }
}

#[test]
fn cut_error_with_skip_head_remains_a_result() {
    let failures = std::cell::RefCell::new(Vec::new());
    let store = std::cell::Cell::new(0);
    both_kinds(|_, db| {
        let store_name = if store.replace(1) == 0 { "memory" } else { "database" };
        for (test, output, unsettled) in [
            ("rs:plain", "log", true),
            ("rs:a/test/target::skip", "the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored\n", false),
        ] {
            let mut saved = run("control", "error", &[]);
            saved.test = test;
            saved.output = output;
            db.save_runs_made_with(&[saved], "cargo-run", "", &[("tool".into(), "1".into())], &[]).unwrap();
            if db.unsettled_among(&[test.into()]).unwrap().contains(test) != unsettled {
                failures.borrow_mut().push((store_name, test));
            }
        }
        for (test, output, expected) in [
            ("sw:short skip", "the test was skipped when run, so it proves nothing", SKIPPED),
            ("sw:real error", "real error", "error"),
        ] {
            db.save_runs_made_with(&[SavedRun { test, output, ..run("key", "error", &[]) }],
                "swift-run", "", &[("tool".into(), "1".into())], &[]).unwrap();
            let seen = db.observations_of(&[test.into()]).unwrap();
            assert_eq!(read(&seen[&(test.into(), "key".into())])[0].outcome, expected, "{store_name} {test}");
        }
        let text = format!(
            "test result: ok. 0 passed; 0 failed; 1 ignored\n{}\ntest result: ok. 3 passed; 0 failed; 0 ignored\n{}",
            "x".repeat(40_000), "x".repeat(40_000),
        );
        let saved = SavedRun { test: "rs:a", output: &text, ..run("cut error", "error", &[]) };
        let id = db.save_run(&saved, &[]).unwrap();
        let seen = db.observations_of(&["rs:a".into()]).unwrap();
        if read(&seen[&("rs:a".into(), "cut error".into())])[0].outcome != "error" {
            failures.borrow_mut().push((store_name, "stored outcome"));
        }
        if db.observation_of(&id).unwrap().unwrap().outcome != StoredOutcome::Result("error".into()) {
            failures.borrow_mut().push((store_name, "observation outcome"));
        }
        if !db.output_for(&id).unwrap().unwrap().contains("\n[jin: ") {
            failures.borrow_mut().push((store_name, "cut marker"));
        }
        if !db.unsettled_among(&["rs:a".into()]).unwrap().contains("rs:a") {
            failures.borrow_mut().push((store_name, "unsettled"));
        }
    });
    assert_eq!(failures.into_inner(), vec![], "cut error rows");
}

#[test]
fn database_old_style_skip_survives_prune_whole_memory_has_no_old_rows() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let id = db.save_run(&run("old", "error", &[]), &[]).unwrap();
    let text = format!("the runner did not run exactly one test: 1 skipped\n{}", "z".repeat(70_000));
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE outputs SET text=?1 WHERE id=?2", params![text, id]).unwrap(), 1);
    db.prune(&prune()).unwrap();
    assert_eq!(db.output_for(&id).unwrap().as_deref(), Some(text.as_str()));
    assert_eq!(db.observation_of(&id).unwrap().unwrap().outcome, StoredOutcome::Skip);
    let seen = db.observations_of(&["a".into()]).unwrap();
    assert_eq!(read(&seen[&("a".into(), "old".into())])[0].outcome, "skipped");
}

#[test]
fn prune_keeps_an_already_cut_error_output() {
    let head = "h".repeat(32768);
    let tail = "t".repeat(32768);
    let text = format!("{head}{}{tail}", "m".repeat(134495));
    let expected = format!("{head}\n[jin: 134495 characters cut]\n{tail}");
    both(|store| {
        let id = store.save_run(&SavedRun { output: &text, ..run("key", "error", &[]) }, &[]).unwrap();
        store.prune(&prune()).unwrap();
        assert_eq!(store.output_for(&id).unwrap().as_deref(), Some(expected.as_str()));
        assert_eq!(cut_count(&store.output_for(&id).unwrap().unwrap()), Some(134495));
        store.prune_all(&prune()).unwrap();
        assert_eq!(store.output_for(&id).unwrap().as_deref(), Some(expected.as_str()));
        assert_eq!(cut_count(&store.output_for(&id).unwrap().unwrap()), Some(134495));
    });
}

#[test]
fn pruning_does_not_reclassify_a_cut_real_error_from_its_head() {
    let skip = "the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored";
    let passed = "the runner did not run exactly one test: test result: ok. 3 passed; 0 failed; 0 ignored";
    let head = format!("{skip}\n{}", "h".repeat(32768 - skip.len() - 1));
    let tail = "t".repeat(32768);
    let middle = format!("\n{passed}\n{}", "m".repeat(134495 - passed.len() - 2));
    let text = format!("{head}{middle}{tail}");
    let expected = format!("{head}\n[jin: 134495 characters cut]\n{tail}");
    for all in [false, true] {
        both_kinds(|_, store| {
            let saved = SavedRun { test: "rs:a", output: &text, ..run("key", "error", &[]) };
            let id = store.save_runs_made_with(&[saved], "cargo-run", "", &[("tool".into(), "1".into())], &[]).unwrap().remove(0);
            let key = ("rs:a".into(), "key".into());
            assert_eq!(read(&store.observations_of(&["rs:a".into()]).unwrap()[&key])[0].outcome, "error");
            assert_eq!(store.output_for(&id).unwrap().as_deref(), Some(expected.as_str()));
            if all { store.prune_all(&prune()).unwrap(); } else { store.prune(&prune()).unwrap(); }
            assert_eq!(read(&store.observations_of(&["rs:a".into()]).unwrap()[&key])[0].outcome, "error");
            assert_eq!(store.output_for(&id).unwrap().as_deref(), Some(expected.as_str()));
            let lone = SavedRun { test: "rs:a", output: &head, ..run("head only", "error", &[]) };
            store.save_runs_made_with(&[lone], "cargo-run", "", &[("tool".into(), "1".into())], &[]).unwrap();
            let seen = store.observations_of(&["rs:a".into()]).unwrap();
            assert_eq!(read(&seen[&("rs:a".into(), "head only".into())])[0].outcome, SKIPPED);
        });
    }
}

#[test]
fn database_unsettled_among_includes_tests_with_missing_output_rows() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    for (test, outcome, output) in [
        ("pass", "pass", "log"),
        ("fail", "fail", "failure"),
        ("error", "error", "real error"),
        ("skip", "error", "the test was skipped when run, so it proves nothing"),
    ] {
        store.save_run(&SavedRun { test, output, ..run("key", outcome, &[]) }, &[]).unwrap();
    }
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("DELETE FROM outputs", []).unwrap(), 4);
    assert_eq!(store.unsettled_among(&["".into()]).unwrap(), ["error".into(), "fail".into(), "pass".into(), "skip".into()].into());
}
