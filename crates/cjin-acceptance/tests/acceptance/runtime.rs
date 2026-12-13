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
    repo.prove(2, &[&lang.id("data")]);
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
    let report = repo.json(&["prove", "--record"], 3);
    let why = report["refusal"].as_str().unwrap();
    assert!(why.contains("data.txt") && why.contains("changed while"), "{report}");
    assert_eq!(fs::read_to_string(repo.root.join("data.txt")).unwrap(), "before!");
    let result = repo.json(&["tests-for", "data.txt"], 0);
    assert_eq!(result["tests"], serde_json::json!([]), "{result}");
});

both!(skipping_is_an_error_and_never_proves, |lang| {
    let repo = lang.repo();
    let id = match lang {
        Rust => {
            repo.write("suite/src/lib.rs", "//! ```ignore\n//! panic!();\n//! ```\n");
            "rs:suite/doc/lib::suite/src/lib.rs - (line 1)".to_string()
        }
        Python => {
            lang.add(&repo, "skip", "", "import pytest; pytest.skip('fixture')");
            lang.id("skip")
        }
    };
    repo.commit();
    let report = repo.json(&["prove", "--record"], 1);
    assert_eq!(test(&report, &id)["outcome"], "error", "{report}");
    repo.json(&["proven"], 1);
});

both!(tracer_start_failure_refuses_before_test_execution, |lang| {
    let repo = lang.repo();
    let scratch = tempfile::tempdir().unwrap();
    let marker = scratch.path().join("ran");
    lang.add(
        &repo,
        "marker",
        &format!(r#"if std::fs::read_to_string("../input").unwrap() == "trigger" {{
            std::fs::File::create_new({marker:?}).unwrap();
        }}"#),
        &format!("if open('input').read() == 'trigger': open({marker:?}, 'x').close()"),
    );
    repo.write("not_a_directory", "no temporary trace files here");
    repo.write("input", "baseline");
    repo.record(1);
    repo.write("input", "trigger");
    let mut cmd = repo.cjin(&["prove"]);
    cmd.env("TMPDIR", repo.root.join("not_a_directory"));
    let output = cmd.output().unwrap();
    let ran = marker.exists();
    assert!(!ran, "test ran despite tracer failure: {output:?}");
    let text = fixture::checked(output, 4);
    assert!(text.to_lowercase().contains("trac"), "{text}");
    repo.prove(1, &[&lang.id("marker")]);
    assert!(marker.exists());
});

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
