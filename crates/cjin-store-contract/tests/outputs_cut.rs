// codechi:test zit
mod support;
use cjin_store::{cut_output, output_cut, SavedRun};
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
        for (test, output) in [
            ("skip", "the test was skipped when run"),
            ("error", "real error"),
        ] {
            store.save_run(&SavedRun { test, output, ..run("key", "error", &[]) }).unwrap();
            let observations = store.observations_of(&[test.into()]).unwrap();
            assert_eq!(observations[&(test.into(), "key".into())][0].outcome, "error", "{test}");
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
    let uncut = format!("{head}{ignored}\n{}{tail}", "m".repeat(200));
    for (output, expected, kept_line, cut) in [
        (
            format!("{head}\n{middle}\n{}\n{ignored}\n{tail}", "m".repeat(200)),
            format!("{head}\n[jin: 202 characters cut]\n{middle}\n{ignored}\n{tail}"),
            Some(middle),
            Some(202),
        ),
        (uncut.clone(), uncut, None, None),
    ] {
        both(|store| {
            let id = store.save_run(&SavedRun { output: &output, ..run("key", "error", &[]) }).unwrap();
            assert_eq!(store.unsettled_among(&["".into()]).unwrap(), ["a".into()].into());
            let saved = store.output_for(&id).unwrap().unwrap();
            assert_eq!(saved, expected);
            assert_eq!(output_cut(&saved), cut);
            if let Some(line) = kept_line { assert!(saved.lines().any(|saved_line| saved_line == line)); }
        });
    }
}
