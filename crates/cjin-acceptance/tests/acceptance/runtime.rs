// codechi:test rit
use super::report::test;
use super::*;
use std::fs;

both!(changed_data_reruns_only_its_reader, |lang| {
    let repo = lang.repo();
    lang.add(&repo, "other", "", "pass");
    repo.write("data.txt", "before");
    lang.add(
        &repo,
        "data",
        r#"assert!(!std::fs::read_to_string("../data.txt").unwrap().is_empty());"#,
        "assert open('data.txt').read()",
    );
    repo.record(2);
    repo.write("data.txt", "after");
    repo.prove(&[&lang.id("data")]);
});

both!(editing_an_input_during_the_run_refuses_the_result, |lang| {
    let repo = lang.repo();
    repo.write("data.txt", "before");
    lang.add(
        &repo,
        "edit",
        r#"let path = "../data.txt"; let old = std::fs::read_to_string(path).unwrap();
        std::fs::write(path, old + "!").unwrap();"#,
        "old = open('data.txt').read()\n    open('data.txt', 'w').write(old + '!')",
    );
    repo.commit();
    let report = repo.full(3);
    let why = report["refusal"].as_str().unwrap();
    assert!(why.contains("data.txt") && why.contains("changed while"), "{report}");
    assert_eq!(fs::read_to_string(repo.root.join("data.txt")).unwrap(), "before!");
    let result = repo.json(&["tests-for", "data.txt"], 0);
    assert_eq!(result["tests"], serde_json::json!([]), "{result}");
});

#[test]
fn a_skip_is_counted_and_is_no_result() {
    let repo = Python.repo();
    Python.add(&repo, "skip", "", "import pytest; pytest.skip('fixture')");
    repo.commit();
    let id = Python.id("skip");
    let report = repo.full(0);
    assert_eq!(test(&report, &id)["outcome"], "skipped", "{report}");
    assert!(report["skipped"].to_string().contains(id.as_str()), "{report}");
    let again = repo.full(0);
    assert_eq!(test(&again, &id)["outcome"], "skipped", "{again}");
    assert_eq!(again["answered"], 0, "{again}");
}

both!(a_tracer_that_cannot_start_runs_the_test_untraced_and_names_the_fault, |lang| {
    tracer_cannot_start(lang, false);
});

both!(a_tracer_that_cannot_start_and_a_failing_test_exits_1_by_its_outcome, |lang| {
    tracer_cannot_start(lang, true);
});

fn tracer_cannot_start(lang: Language, fails: bool) {
    let (rust_tail, python_tail) = if fails {
        (r#" panic!("fails after the marker");"#, "; assert False")
    } else {
        ("", "")
    };
    let repo = lang.repo();
    let scratch = tempfile::tempdir().unwrap();
    let marker = scratch.path().join("ran");
    lang.add(
        &repo,
        "marker",
        &format!(r#"if std::fs::read_to_string("../input").unwrap() == "trigger" {{
            std::fs::File::create_new({marker:?}).unwrap();{rust_tail}
        }}"#),
        &format!("if open('input').read() == 'trigger': open({marker:?}, 'x').close(){python_tail}"),
    );
    repo.write("not_a_directory", "no temporary trace files here");
    repo.write("input", "baseline");
    repo.record(1);
    repo.write("input", "trigger");
    let mut cmd = repo.cjin(&["prove"]);
    cmd.env("TMPDIR", repo.root.join("not_a_directory"));
    let output = cmd.output().unwrap();
    let (exit, outcome) = if fails { (1, "fail") } else { (0, "pass") };
    let text = fixture::checked(output, exit);
    assert!(marker.exists(), "the test did not run untraced: {text}");
    let id = lang.id("marker");
    let runner = match lang { Rust => "rs", Python => "py" };
    let said: Vec<&str> = text.lines().filter(|line| line.contains("tracer could not start")).collect();
    assert_eq!(said.len(), 1, "{text}");
    let (reason, tests) = said[0]
        .split_once(&format!("{runner}: tracer could not start: "))
        .and_then(|(_, rest)| rest.split_once("; ran untraced, results cover every tracked file: "))
        .unwrap_or_else(|| panic!("not the 11.5 line: {text}"));
    assert!(!reason.trim().is_empty(), "{text}");
    assert!(tests.contains(&id), "{text}");
    let again = if fails {
        let again = repo.json(&["prove"], 1);
        super::report::counts(&again, 0);
        again
    } else {
        repo.prove(&[])
    };
    assert_eq!(test(&again, &id)["answered"], true, "{again}");
    assert_eq!(test(&again, &id)["outcome"], outcome, "{again}");
    let faults: Vec<_> = repo.fault_log().into_iter().filter(|line| line["reason"] == "untraced").collect();
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert_eq!(faults[0]["tool"], "ccjin", "{faults:?}");
}

#[test]
fn new_conftest_changes_an_existing_test() {
    let repo = Python.sample();
    repo.record(1);
    repo.write(
        "suite/conftest.py",
        "import pytest\n@pytest.fixture(autouse=True)\ndef fail(): assert False\n",
    );
    repo.git(&["add", "suite"]);
    let report = repo.json(&["prove"], 1);
    let row = test(&report, &Python.id("one"));
    assert_eq!(row["answered"], false, "{report}");
    assert_eq!(row["outcome"], "error", "{report}");
}

#[test]
fn a_new_module_shadows_the_original_import() {
    let repo = Python.sample();
    repo.record(1);
    repo.write("suite/value.py", "VALUE = -1\n");
    repo.git(&["add", "suite"]);
    let report = repo.json(&["prove"], 1);
    let row = test(&report, &Python.id("one"));
    assert_eq!(row["answered"], false, "{report}");
    assert_eq!(row["outcome"], "fail", "{report}");
}

#[test]
fn reading_over_two_hundred_worktree_files_gets_wide_feedback() {
    let repo = Python.repo();
    for i in 0..201 {
        repo.write(&format!("data/{i}"), "input");
    }
    Python.add(
        &repo,
        "wide",
        "",
        "assert all(open(f'data/{i}').read() for i in range(201))",
    );
    let report = repo.record(1);
    assert!(
        report["feedback"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["kind"] == "wide" && f["tests"][0] == Python.id("wide")),
        "{report}"
    );
}

#[test]
fn a_user_listing_in_the_collection_directory_still_counts() {
    let repo = Python.repo();
    Python.add(&repo, "names", "", "import os; assert 'new' not in os.listdir('suite')");
    repo.record(1);
    repo.write("suite/new", "");
    repo.git(&["add", "suite/new"]);
    let report = repo.json(&["prove"], 1);
    assert_eq!(test(&report, &Python.id("names"))["outcome"], "fail", "{report}");
    assert_eq!(report["ran"], 1);
}
