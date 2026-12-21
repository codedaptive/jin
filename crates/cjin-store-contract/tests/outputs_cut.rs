// codechi:test zit
mod support;
use ccsrv_db::OpenMode;
use cjin_store::{cut_output, output_cut, Observations, SavedRun, SKIPPED};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use support::{both, prune, run};

#[test]
fn output_cut_and_cut_output_follow_the_character_contract() {
    let head = "é".repeat(32768);
    let tail = "界".repeat(32768);
    for (input, expected, removed) in [
        ("x".repeat(65535), "x".repeat(65535), None),
        ("x".repeat(65536), "x".repeat(65536), None),
        (format!("{head}abc{tail}"), format!("{head}\n[jin: 3 characters cut]\n{tail}"), Some(3)),
    ] {
        assert_eq!(cut_output(&input), expected);
        assert_eq!(output_cut(&expected), removed);
    }
    assert_eq!(output_cut(&format!("{head}\n[jin: 3 characters cut]\n{}", "界".repeat(32767))), None);
}

#[test]
fn output_saved_for_every_outcome_is_cut_at_character_boundaries() {
    let head = "é".repeat(32768);
    let tail = "界".repeat(32768);
    let cases = [
        ("short", "x".repeat(65535), "x".repeat(65535)),
        ("boundary", "x".repeat(65536), "x".repeat(65536)),
        ("long", format!("{head}abc{tail}"), format!("{head}\n[jin: 3 characters cut]\n{tail}")),
        ("long-skip", format!("{head}\nthe test was skipped when run\n{tail}"),
            format!("{head}\n[jin: 31 characters cut]\n{tail}")),
    ];
    for outcome in ["pass", "fail", "error", "skipped"] {
        for (name, input, expected) in &cases {
            both(|store| {
                let id = store.save_run(&SavedRun { output: input, ..run(name, outcome, &[]) }).unwrap();
                assert_eq!(store.output_for(&id).unwrap().as_deref(), Some(expected.as_str()), "{outcome} {name}");
            });
        }
    }
}

#[test]
fn output_skip_text_is_classified_when_saved() {
    let long_skip = format!("{}\nthe test was skipped when run\n{}", "h".repeat(32768), "t".repeat(32768));
    both(|store| {
        for (test, output, outcome) in [
            ("skip", "the test was skipped when run", SKIPPED),
            ("long-skip", long_skip.as_str(), SKIPPED),
            ("error", "real error", "error"),
        ] {
            store.save_run(&SavedRun { test, output, ..run("key", "error", &[]) }).unwrap();
            let observations = store.observations_of(&[test.into()]).unwrap();
            assert_eq!(observations[&(test.into(), "key".into())][0].outcome, outcome, "{test}");
        }
        assert_eq!(store.unsettled_among(&["".into()]).unwrap(), ["error".into()].into());
    });
}

#[test]
fn cut_error_output_keeps_middle_cargo_result_for_unsettled() {
    let middle = "test result: ok. 1 passed; 0 failed; 1 ignored";
    let ignored = "test result: ok. 0 passed; 0 failed; 1 ignored";
    let head = "h".repeat(32768);
    let tail = "t".repeat(32768);
    let output = format!("{head}\n{middle}\n{}\n{ignored}\n{tail}", "m".repeat(200));
    let expected = format!("{head}\n[jin: 296 characters cut]\n{tail}");
    both(|store| {
        let id = store.save_run(&SavedRun { output: &output, ..run("key", "error", &[]) }).unwrap();
        let observations = store.observations_of(&["a".into()]).unwrap();
        assert_eq!(observations[&("a".into(), "key".into())][0].outcome, "error");
        assert_eq!(store.output_for(&id).unwrap().as_deref(), Some(expected.as_str()));
        assert_eq!(output_cut(&expected), Some(296));
        assert_eq!(store.unsettled_among(&["".into()]).unwrap(), ["a".into()].into());
    });
}

#[test]
fn prune_keeps_an_already_cut_error_output() {
    let head = "h".repeat(32768);
    let tail = "t".repeat(32768);
    let text = format!("{head}{}{tail}", "m".repeat(134495));
    let expected = format!("{head}\n[jin: 134495 characters cut]\n{tail}");
    both(|store| {
        let id = store.save_run(&SavedRun { output: &text, ..run("key", "error", &[]) }).unwrap();
        store.prune(&prune()).unwrap();
        assert_eq!(store.output_for(&id).unwrap().as_deref(), Some(expected.as_str()));
        assert_eq!(output_cut(&store.output_for(&id).unwrap().unwrap()), Some(134495));
        store.prune_all(&prune()).unwrap();
        assert_eq!(store.output_for(&id).unwrap().as_deref(), Some(expected.as_str()));
        assert_eq!(output_cut(&store.output_for(&id).unwrap().unwrap()), Some(134495));
    });
}

#[test]
fn pruning_does_not_reclassify_a_cut_real_error_from_its_head() {
    let skip = "=== 1 skipped in 1s ===";
    let passed = "=== 3 passed in 2s ===";
    let head = format!("{skip}\n{}", "h".repeat(32768 - skip.len() - 1));
    let tail = "t".repeat(32768);
    let middle = format!("\n{passed}\n{}", "m".repeat(134495 - passed.len() - 2));
    let text = format!("{head}{middle}{tail}");
    let expected = format!("{head}\n[jin: 134495 characters cut]\n{tail}");
    for all in [false, true] {
        both(|store| {
            let id = store.save_run(&SavedRun { output: &text, ..run("key", "error", &[]) }).unwrap();
            let key = ("a".into(), "key".into());
            assert_eq!(store.observations_of(&["a".into()]).unwrap()[&key][0].outcome, "error");
            assert_eq!(store.output_for(&id).unwrap().as_deref(), Some(expected.as_str()));
            if all { store.prune_all(&prune()).unwrap(); } else { store.prune(&prune()).unwrap(); }
            assert_eq!(store.observations_of(&["a".into()]).unwrap()[&key][0].outcome, "error");
            assert_eq!(store.output_for(&id).unwrap().as_deref(), Some(expected.as_str()));
        });
    }
}

#[test]
fn unsettled_among_does_not_need_output_rows() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    for (test, outcome, output) in [
        ("pass", "pass", "log"),
        ("fail", "fail", "failure"),
        ("error", "error", "real error"),
        ("skip", "error", "the test was skipped when run"),
    ] {
        store.save_run(&SavedRun { test, output, ..run("key", outcome, &[]) }).unwrap();
    }
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("DELETE FROM outputs", []).unwrap(), 4);
    assert_eq!(store.unsettled_among(&["".into()]).unwrap(), ["error".into(), "fail".into()].into());
}
