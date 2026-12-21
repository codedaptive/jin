// codechi:test zit
mod support;
use ccsrv_db::OpenMode;
use cjin_store::{cut_output, output_cut, Observations, SavedRun};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use support::{both, run};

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
}

#[test]
fn output_saved_for_every_outcome_is_cut_at_character_boundaries() {
    let head = "é".repeat(32768);
    let tail = "界".repeat(32768);
    let cases = [
        ("short", "x".repeat(65535), "x".repeat(65535)),
        ("boundary", "x".repeat(65536), "x".repeat(65536)),
        ("long", format!("{head}abc{tail}"), format!("{head}\n[jin: 3 characters cut]\n{tail}")),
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
    both(|store| {
        for (test, output, expected) in [
            ("skip", "the test was skipped when run", "skipped"),
            ("error", "real error", "error"),
        ] {
            store.save_run(&SavedRun { test, output, ..run("key", "error", &[]) }).unwrap();
            let observations = store.observations_of(&[test.into()]).unwrap();
            assert_eq!(observations[&(test.into(), "key".into())][0].outcome, expected, "{test}");
        }
        assert_eq!(store.unsettled_among(&["".into()]).unwrap(), ["error".into()].into());
    });
}

#[test]
fn output_rows_are_not_needed_to_find_unsettled_tests() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    for (test, outcome) in [("failed", "error"), ("passing", "pass"), ("skipped", "skipped")] {
        store.save_run(&SavedRun { test, ..run("key", outcome, &[]) }).unwrap();
    }
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute("DELETE FROM outputs", []).unwrap();
    assert_eq!(store.unsettled_among(&["".into()]).unwrap(), ["failed".into()].into());
}
