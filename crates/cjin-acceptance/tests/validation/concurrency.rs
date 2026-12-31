// codechi:test validation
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

both!(conflicting_writers_leave_a_dispute, |lang| {
    let repo = lang.sample();
    repo.test_limit("150s");
    repo.record(1);
    let tmp = tempfile::tempdir().unwrap();
    let first = tmp.path().join("first");
    let second = tmp.path().join("second");
    let rust = format!(
        r#"
        if std::fs::create_dir({first:?}).is_err() {{
            std::fs::create_dir({second:?}).unwrap();
            panic!("second");
        }}
        let end = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while std::time::Instant::now() < end {{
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
    end = time.monotonic() + 120
    while time.monotonic() < end:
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
    let proven = repo.json(&["proven"], 1);
    assert!(proven["stop_line"].as_str().is_some_and(|line| line.contains("not proven")), "{proven}");
    let forget = repo.cjin(&["forget", &lang.id("race"), "--because", "a dispute between two writers"]).output().unwrap();
    assert_eq!(forget.status.code(), Some(0), "the store holds the dispute: {forget:?}");
});
