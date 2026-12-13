//! Exercise concurrent writers only through independent cjin processes.

use super::*;
use std::process::{Output, Stdio};

fn simultaneous(repo: &Repo, count: usize) -> Vec<Output> {
    let children: Vec<_> = (0..count)
        .map(|_| {
            repo.cjin(&["prove"])
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    children
        .into_iter()
        .map(|child| child.wait_with_output().unwrap())
        .collect()
}

both!(simultaneous_first_opens_agree_recording_is_needed, |lang| {
    let repo = lang.sample();
    repo.commit();
    for result in simultaneous(&repo, 4) {
        let out = fixture::checked(result, 3);
        assert!(out.contains("--record"), "{out}");
    }
    let recorded = repo.json(&["prove", "--record"], 0);
    report::counts(&recorded, 1, 1);
    repo.prove(1, &[]);
});

both!(conflicting_writers_leave_a_dispute, |lang| {
    let repo = lang.sample();
    repo.record(1);
    // A temporary rendezvous ensures both processes select this new test before either finishes.
    let tmp = tempfile::tempdir().unwrap();
    let first = tmp.path().join("first");
    let second = tmp.path().join("second");
    let rust = format!(
        r#"
        if std::fs::create_dir({first:?}).is_err() {{
            std::fs::create_dir({second:?}).unwrap();
            panic!("second");
        }}
        for _ in 0..500 {{
            if std::path::Path::new({second:?}).exists() {{ return; }}
            std::thread::sleep(std::time::Duration::from_millis(10));
        }}
        panic!("no second invocation");"#
    );
    let python = format!(
        r#"import os, time
    try:
        os.mkdir({first:?})
    except FileExistsError:
        os.mkdir({second:?})
        assert False, 'second'
    for _ in range(500):
        if os.path.exists({second:?}): return
        time.sleep(.01)
    assert False, 'no second invocation'"#
    );
    lang.add(&repo, "race", &rust, &python);
    repo.git(&["add", "suite"]);
    let mut outcomes = Vec::new();
    for output in simultaneous(&repo, 2) {
        let code = output.status.code().unwrap();
        let text = fixture::checked(output, code);
        assert!(matches!(code, 0 | 1) && text.contains(&lang.id("race")), "{text}");
        outcomes.push(text);
    }
    for outcome in ["ran pass", "ran fail"] {
        assert!(outcomes.iter().any(|s| s.contains(outcome)), "{outcomes:?}");
    }
    let report = repo.json(&["prove"], 1);
    let row = report::test(&report, &lang.id("race"));
    assert_eq!(row["outcome"], "disputed", "{report}");
    assert_eq!(row["answered"], true, "{report}");
    repo.json(&["proven"], 1);
});
