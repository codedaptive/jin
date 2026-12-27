// codechi:test validation
use super::report::{stopped, test};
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

both!(editing_an_input_during_the_run_keeps_no_result, |lang| {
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
    let report = repo.full(5);
    assert!(report["refusal"].is_null(), "{report}");
    assert!(stopped(&report, "data.txt changed while", &lang.id("edit")), "{report}");
    assert_eq!(report["ran"], 0);
    assert_eq!(report["remaining"], 1);
    assert_eq!(test(&report, &lang.id("edit"))["outcome"], "unproven");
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

both!(a_temporary_folder_jin_cannot_write_is_no_temp_folder_before_any_run, |lang| {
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
    let not_a_directory = repo.root.join("not_a_directory");
    let mut cmd = repo.cjin(&["prove"]);
    cmd.env("TMPDIR", &not_a_directory).env("TMP", &not_a_directory).env("TEMP", &not_a_directory);
    let output = cmd.output().unwrap();
    assert!(!marker.exists(), "a test ran with no scratch home: {output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let text = fixture::checked(output, 4);
    let lines: Vec<_> = stderr.lines().filter(|line| !line.trim().is_empty()).collect();
    let [before @ .., fault] = &lines[..] else { panic!("no fault line: {text}") };
    assert!(fault.starts_with("cjin: tool fault: no-temp-folder;")
        && fault.split_once("; slower path: ").is_some_and(|(_, path)| !path.trim().is_empty()), "{text}");
    assert_eq!(stderr.matches("tool fault: no-temp-folder;").count(), 1, "no-temp-folder is met once: {text}");
    assert_eq!(lines.iter().filter(|line| line.starts_with("cjin: tool fault:")).count(), 1, "only the last line carries the program's name: {text}");
    let error = std::fs::create_dir(not_a_directory.join("probe")).unwrap_err().to_string();
    assert!(before.iter().any(|cause| cause.contains(&error)
        && [not_a_directory.clone(), not_a_directory.canonicalize().unwrap()].iter().any(|folder| cause.contains(folder.to_str().unwrap()))),
        "the no-temp-folder cause does not name the temporary folder and the system's error: {text}");
    if cfg!(target_os = "macos") {
        assert!(stderr.find("could not prepare the trace folder").is_some_and(|at| at < stderr.rfind("tool fault: no-temp-folder;").unwrap_or(0)),
            "the tracer fault met first is not named before no-temp-folder: {text}");
    } else if cfg!(target_os = "linux") {
        assert_eq!(stderr.matches("tool fault:").count(), 1, "only no-temp-folder is met: {text}");
        assert!(!stderr.contains("could not prepare the trace folder"), "the tracer is met on linux: {text}");
    }
    assert!(!text.lines().any(|line| line.starts_with("ran ") || line.starts_with("Listing ")), "a launch is named: {text}");
    repo.prove(&[&lang.id("marker")]);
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
