use super::report::test;
use super::*;

both!(one_file_selects_only_its_reader, |lang| {
    let repo = lang.sample();
    lang.add(&repo, "other", "", "pass");
    repo.record(2);
    lang.value(&repo, 2);
    repo.prove(2, &[&lang.id("one")]);
});

both!(unchanged_proof_runs_nothing, |lang| {
    let repo = lang.sample();
    repo.record(1);
    repo.prove(1, &[]);
});

both!(returning_to_either_branch_reuses_its_result, |lang| {
    let repo = lang.sample();
    let main = repo.record(1);
    repo.git(&["switch", "-c", "other"]);
    lang.value(&repo, 2);
    repo.commit();
    let id = lang.id("one");
    let other = repo.prove(1, &[&id]);
    for (branch, previous) in [("main", main), ("other", other)] {
        repo.git(&["switch", branch]);
        let now = repo.prove(1, &[]);
        assert_eq!(test(&now, &id)["result_id"], test(&previous, &id)["result_id"]);
    }
});

both!(failure_stays_failed_without_rerunning, |lang| {
    let repo = lang.sample();
    lang.value(&repo, -1);
    repo.commit();
    let first = repo.json(&["prove", "--record"], 1);
    let next = repo.json(&["prove"], 1);
    let id = lang.id("one");
    for (report, answered) in [(&first, false), (&next, true)] {
        let row = test(report, &id);
        assert_eq!(row["outcome"], "fail", "{report}");
        assert_eq!(row["answered"], answered, "{report}");
        let message = row["message"].as_str().unwrap();
        let (location, failure) = match lang {
            Rust => ("one.rs:2:", "assertion failed: VALUE > 0"),
            Python => ("test_one.py:2", "AssertionError"),
        };
        assert!(message.contains(location) && message.contains(failure), "{message}");
    }
    assert_eq!(first["ran"], 1);
    assert_eq!(next["ran"], 0);
    lang.value(&repo, 1);
    repo.prove(1, &[&id]);
});

both!(new_test_runs_once_and_registers, |lang| {
    let repo = lang.sample();
    repo.record(1);
    lang.add(&repo, "new", "", "pass");
    repo.git(&["add", "suite"]);
    repo.prove(2, &[&lang.id("new")]);
    repo.prove(2, &[]);
});

both!(deleted_source_names_the_stranded_test, |lang| {
    let repo = lang.sample();
    repo.record(1);
    repo.git(&["rm", lang.source()]);
    let out = repo.text(&["prove"], 1);
    let expected = format!("{} tests {}, which no longer exists", lang.id("one"), lang.source());
    assert!(out.contains(&expected), "{out}");
    let report = repo.json(&["prove"], 1);
    assert_eq!(report.get("refusal"), Some(&serde_json::Value::Null), "{report}");
    assert!(report["findings"][0].as_str().unwrap().contains(&expected), "{report}");
    assert!(report["tests"].is_array() && report["feedback"].is_array(), "{report}");
});

both!(removed_test_leaves_the_inventory, |lang| {
    let repo = lang.sample();
    lang.add(&repo, "other", "", "pass");
    repo.record(2);
    let path = match lang {
        Rust => "suite/tests/other.rs",
        Python => "suite/test_other.py",
    };
    repo.git(&["rm", path]);
    let report = repo.prove(1, &[]);
    test(&report, &lang.id("one"));
    assert!(!report.to_string().contains(&lang.id("other")), "{report}");
});

both!(tests_for_returns_only_the_matching_reader, |lang| {
    let repo = lang.sample();
    lang.add(&repo, "other", "", "pass");
    let first = repo.record(2);
    let result = repo.json(&["tests-for", lang.source()], 0);
    let id = lang.id("one");
    assert_eq!(result["tests"].as_array().unwrap().len(), 1, "{result}");
    let row = test(&result, &id);
    assert_eq!(row["file"], lang.source());
    assert_eq!(row["outcome"], "pass");
    assert_eq!(row["result_id"], test(&first, &id)["result_id"]);
});

// A child writes the exception to stderr. The parent's assertion alone cannot identify the fault.
both!(child_exception_survives_recording, |lang| {
    let repo = lang.repo();
    repo.write("child.py", "raise RuntimeError('child failed 36190')\n");
    lang.add(
        &repo, "child",
        r#"let status = std::process::Command::new("/opt/homebrew/bin/python3")
            .arg("../child.py").status().unwrap();
        assert!(status.success(), "child exit");"#,
        "import subprocess, sys\n    assert subprocess.call([sys.executable, 'child.py']) == 0, 'child exit'",
    );
    repo.commit();
    let first = repo.json(&["prove", "--record"], 1);
    let cached = repo.json(&["prove"], 1);
    let id = lang.id("child");
    let failure = test(&first, &id);
    let answer = test(&cached, &id);
    assert_eq!(failure["outcome"], "fail", "{first}");
    assert_eq!(answer["answered"], true, "{cached}");
    assert_eq!(failure["result_id"], answer["result_id"]);
    assert_eq!(failure["message"], answer["message"]);
    let location = match lang {
        Rust => "child.rs:",
        Python => "test_child.py:",
    };
    for text in [failure["message"].as_str().unwrap().to_string(), repo.text(&["prove"], 1), repo.text(&["show"], 0)] {
        for expected in ["RuntimeError: child failed 36190", "child.py\", line 1", "child exit", location] {
            assert!(text.contains(expected), "missing {expected}: {text}");
        }
    }
});
